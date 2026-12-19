use std::fs;
use std::io::{self, ErrorKind, Read};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use nix::sys::socket::getsockopt;
#[cfg(target_vendor = "apple")]
use nix::sys::socket::sockopt::LocalPeerCred;
#[cfg(target_os = "linux")]
use nix::sys::socket::sockopt::PeerCredentials;
use nix::unistd::getuid;
use shared::{Clock, EventBus, MutexExt};

use crate::domain::events::activity_reported::ActivityReported;
use crate::domain::types::claude_hook::ClaudeHook;
use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::hook_wait_end::HookWaitEnd;
use crate::domain::types::provider_activity::ProviderActivity;
use crate::infrastructure::mappers::{hook_envelope_mapper, hook_farewell_mapper};
use crate::infrastructure::services::hook_frame_reader;
use crate::infrastructure::services::hook_reply_registry::{HookReplyRegistry, NotRegistered};
use crate::infrastructure::services::hook_socket_path;
use shared::SessionId;

/// The app's end of the hook pipeline: a Unix socket that `tack-hook` connects to, one frame
/// per connection (see `hook_frame_reader`), each published as `ActivityReported`.
///
/// - The socket's directory is private (0700, ours) and the socket is 0600.
/// - A socket left by a dead app is replaced; one another live app answers on is not.
/// - Only the user's own processes are read (the peer's uid: `SO_PEERCRED` on Linux,
///   `LOCAL_PEERCRED` on macOS).
/// - Connections are served one at a time on a dedicated thread, so activity is published in
///   the order it arrived; a client gets `FRAME_BUDGET` to send its frame.
/// - A Claude `PermissionRequest` whose hook waits for the app's decision
///   (`ClaudePermissionRequest::awaiting`) keeps its connection open in the `HookReplyRegistry`
///   (before it is published, so an answer can never miss it); a thread per waiting hook
///   watches the connection: if the hook goes away first, `HookRequestClosed` is published, with
///   whether its wait ran out (it said so) or was cut.
/// - A request that is not kept (its id already waits, whatever session it names; too many hooks
///   wait) is published as one that does not wait: nobody can answer it from the app, and the
///   one that waits under that id is left as it was.
/// - `stop` (or drop) releases the waiting hooks, ends the thread and removes the socket if it is
///   still ours.
pub(crate) struct HookSocketListener {
    path: PathBuf,
    inode: u64,
    stopping: Arc<AtomicBool>,
    thread: Mutex<Option<JoinHandle<()>>>,
    waiting: Arc<HookReplyRegistry>,
}

/// Whose hooks are read and how many may wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListenerRules {
    /// The uid of the processes that are read.
    pub user: u32,
    /// How many hooks may wait for the app's decision at once: each keeps a thread and two file
    /// descriptors. Over it, a hook falls back to the CLI's own prompt.
    pub max_waiting: usize,
}

impl Default for ListenerRules {
    /// The app's: its own user, and far more hooks than anyone answers at once.
    fn default() -> Self {
        Self {
            user: getuid().as_raw(),
            max_waiting: 128,
        }
    }
}

impl HookSocketListener {
    /// How long one client may take to send its frame.
    const FRAME_BUDGET: Duration = Duration::from_secs(2);

    pub(crate) fn start(
        path: PathBuf,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<ActivityReported>>,
        rules: ListenerRules,
    ) -> io::Result<Self> {
        let dir = path.parent().ok_or_else(|| {
            io::Error::new(ErrorKind::InvalidInput, "the socket path has no directory")
        })?;
        hook_socket_path::prepare_dir(dir)?;
        clear_stale_socket(&path)?;
        let listener = UnixListener::bind(&path)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        let inode = fs::symlink_metadata(&path)?.ino();
        let stopping = Arc::new(AtomicBool::new(false));
        let waiting = Arc::new(HookReplyRegistry::default());
        let thread = {
            let stopping = stopping.clone();
            let served = Served {
                clock,
                events,
                waiting: waiting.clone(),
                rules,
            };
            thread::Builder::new()
                .name("hook-listener".to_owned())
                .spawn(move || serve(&listener, &stopping, &served))?
        };
        tracing::info!(socket = %path.display(), "hook listener started");
        Ok(Self {
            path,
            inode,
            stopping,
            thread: Mutex::new(Some(thread)),
            waiting,
        })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// The hooks waiting for the app's decision.
    pub(crate) fn waiting(&self) -> Arc<HookReplyRegistry> {
        self.waiting.clone()
    }

    /// Ends the listener and removes its socket. Idempotent.
    pub(crate) fn stop(&self) {
        self.waiting.close_all();
        let Some(thread) = self.thread.lock_unpoisoned().take() else {
            return;
        };
        self.stopping.store(true, Ordering::SeqCst);
        // Wakes the blocked `accept`. If the socket is gone, the thread stays blocked; the app
        // is exiting, so it is left behind rather than waited for.
        match UnixStream::connect(&self.path) {
            Ok(_) => {
                if thread.join().is_err() {
                    tracing::warn!("hook listener thread panicked");
                }
            }
            Err(error) => tracing::warn!(%error, "cannot wake the hook listener"),
        }
        let still_ours = fs::symlink_metadata(&self.path)
            .is_ok_and(|metadata| metadata.file_type().is_socket() && metadata.ino() == self.inode);
        if still_ours && let Err(error) = fs::remove_file(&self.path) {
            tracing::warn!(%error, socket = %self.path.display(), "cannot remove the hook socket");
        }
        tracing::info!("hook listener stopped");
    }
}

impl Drop for HookSocketListener {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Removes a socket file nobody answers on; refuses a live one and anything that is not a
/// socket.
fn clear_stale_socket(path: &Path) -> io::Result<()> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_socket() {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!("{} exists and is not a socket", path.display()),
        ));
    }
    match UnixStream::connect(path) {
        Ok(_) => Err(io::Error::new(
            ErrorKind::AddrInUse,
            format!("another app is listening on {}", path.display()),
        )),
        Err(_) => {
            tracing::info!(socket = %path.display(), "removing a stale hook socket");
            fs::remove_file(path)
        }
    }
}

/// What the listener's thread serves with.
struct Served {
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventBus<ActivityReported>>,
    waiting: Arc<HookReplyRegistry>,
    rules: ListenerRules,
}

fn serve(listener: &UnixListener, stopping: &AtomicBool, served: &Served) {
    for connection in listener.incoming() {
        if stopping.load(Ordering::SeqCst) {
            break;
        }
        match connection {
            Ok(stream) if served.is_of_the_user(&stream) => serve_frame(stream, served),
            Ok(_) => tracing::warn!("hook connection of another user dropped"),
            Err(error) => {
                tracing::warn!(%error, "hook listener cannot accept");
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

impl Served {
    /// Whether the process that connected runs as the user whose hooks are read. One that cannot
    /// be told is not.
    fn is_of_the_user(&self, stream: &UnixStream) -> bool {
        peer_uid(stream)
            .inspect_err(|error| tracing::warn!(%error, "cannot tell who a hook connection is of"))
            .is_ok_and(|uid| uid == self.rules.user)
    }
}

/// The uid of the process at the other end of `stream`, as the kernel tells it.
#[cfg(target_os = "linux")]
fn peer_uid(stream: &UnixStream) -> nix::Result<u32> {
    getsockopt(stream, PeerCredentials).map(|peer| peer.uid())
}

/// The uid of the process at the other end of `stream`, as the kernel tells it.
#[cfg(target_vendor = "apple")]
fn peer_uid(stream: &UnixStream) -> nix::Result<u32> {
    getsockopt(stream, LocalPeerCred).map(|peer| peer.uid())
}

/// Reads the connection's frame and publishes it.
fn serve_frame(mut stream: UnixStream, served: &Served) {
    let body = match hook_frame_reader::read(&mut stream, HookSocketListener::FRAME_BUDGET) {
        Ok(body) => body,
        Err(error) => {
            tracing::debug!(%error, "hook connection without a frame");
            return;
        }
    };
    let mut activity = match hook_envelope_mapper::to_activity(&body, served.clock.now()) {
        Ok(activity) => activity,
        Err(reason) => {
            tracing::debug!(reason = %shared::error_chain(&reason), "hook frame dropped");
            return;
        }
    };
    let session_id = activity.session_id;
    if let Some(awaiting) = awaited_request(&mut activity)
        && let Some(request) = awaiting.clone()
        && let Err(reason) = keep_waiting(served, session_id, &request, stream)
    {
        tracing::warn!(%request, %reason, "a hook is not kept waiting: the CLI's prompt answers");
        // Published as not waiting: the id, if it waits, is another hook's.
        *awaiting = None;
    }
    served.events.publish(activity);
}

/// The request id the activity's hook waits on, when it is a permission request.
fn awaited_request(activity: &mut ActivityReported) -> Option<&mut Option<HookRequestId>> {
    match &mut activity.activity {
        ProviderActivity::Claude(event) => match &mut event.hook {
            ClaudeHook::PermissionRequest(request) => Some(&mut request.awaiting),
            _ => None,
        },
        _ => None,
    }
}

/// Keeps the hook's connection for the reply, and watches it: the hook going away first (EOF or
/// an error) is published as `HookRequestClosed`. One that cannot be kept or watched is let go,
/// with the reason.
fn keep_waiting(
    served: &Served,
    session_id: SessionId,
    request: &HookRequestId,
    stream: UnixStream,
) -> Result<(), NotKept> {
    let watched = stream.try_clone().map_err(NotKept::Unwatched)?;
    served
        .waiting
        .register(request.clone(), stream, served.rules.max_waiting)?;
    let waiting = served.waiting.clone();
    let clock = served.clock.clone();
    let events = served.events.clone();
    let watched_request = request.clone();
    let watch = move || {
        let end = watch_until_closed(&watched, &watched_request);
        if waiting.take(&watched_request).is_some() {
            events.publish(ActivityReported {
                session_id,
                at: clock.now(),
                fired: None,
                activity: ProviderActivity::HookRequestClosed {
                    request: watched_request,
                    end,
                },
            });
        }
    };
    thread::Builder::new()
        .name("hook-request-watch".to_owned())
        .spawn(watch)
        .map(|_| ())
        .map_err(|error| {
            served.waiting.take(request);
            NotKept::Unwatched(error)
        })
}

/// Why a hook that asked for a decision is let go without one.
#[derive(Debug, thiserror::Error)]
enum NotKept {
    #[error(transparent)]
    NotRegistered(#[from] NotRegistered),
    #[error("its connection cannot be watched: {0}")]
    Unwatched(io::Error),
}

/// Blocks until the hook waiting on `request` closes its end (or the connection fails), and says
/// how its wait ended: only its own word tells one that waited in full.
fn watch_until_closed(stream: &UnixStream, request: &HookRequestId) -> HookWaitEnd {
    if hook_frame_reader::set_read_timeout(stream, None).is_err() {
        return HookWaitEnd::Cut;
    }
    let mut said = Vec::new();
    let mut reader = stream;
    let read = reader
        .by_ref()
        .take(hook_farewell_mapper::MAX_BYTES)
        .read_to_end(&mut said)
        // Whatever else it sends is ignored; its end is what is waited for.
        .and_then(|_| io::copy(&mut reader, &mut io::sink()));
    if let Err(error) = read {
        tracing::debug!(%request, %error, "a waiting hook's connection failed");
    }
    hook_farewell_mapper::to_wait_end(&said, request)
}
