//! A server that answers faster than the editor reads: it waits on its own output, and every
//! way out of that wait, with a real process.

use std::sync::{Arc, Mutex, Weak};

use language::{
    ConnectLanguageServerCommand, LanguageClient, StopAllLanguageServersCommand,
    StopLanguageServerCommand,
};
use serde_json::{Value, json};
use shared::OutputFlow;
use test_support::{TIMEOUT, eventually};

use crate::support::{Bridge, is_alive, wait_until};

/// How much may be unread in these tests, and how much each message holds.
const LIMIT: usize = 512 * 1024;
const MESSAGE: usize = 16 * 1024;

/// An editor that reads only when the test says so.
struct SlowClient {
    flow: OutputFlow,
    got: Mutex<Vec<Value>>,
    exited: Mutex<bool>,
}

impl SlowClient {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            flow: OutputFlow::new(LIMIT),
            got: Mutex::default(),
            exited: Mutex::default(),
        })
    }

    fn connect(bridge: &Bridge, server_id: &str) -> Arc<Self> {
        let client = Self::new();
        bridge
            .handlers
            .connect_language_server
            .handle(
                ConnectLanguageServerCommand {
                    server_id: server_id.to_owned(),
                },
                client.clone(),
            )
            .expect("connected");
        client
    }

    fn got(&self) -> usize {
        self.got.lock().expect("lock").len()
    }

    fn take_all(&self) {
        self.flow.take(u32::try_from(self.got()).expect("few"));
    }

    fn keep(&self, admitted: bool, message: &str) {
        if admitted {
            let message = serde_json::from_str(message).expect("json");
            self.got.lock().expect("lock").push(message);
        }
    }

    fn has_exited(&self) -> bool {
        *self.exited.lock().expect("lock")
    }

    /// The numbers of the flood's messages, as they came.
    fn numbers(&self) -> Vec<u64> {
        self.got
            .lock()
            .expect("lock")
            .iter()
            .filter_map(|message| message["params"]["n"].as_u64())
            .collect()
    }
}

impl LanguageClient for SlowClient {
    fn message(&self, message: String) {
        self.keep(self.flow.admit(message.len()), &message);
    }

    fn reply(&self, message: String) {
        self.keep(self.flow.admit_now(message.len()), &message);
    }

    fn server_ending(&self) {
        self.flow.finish();
    }

    fn exited(&self, _exit_code: Option<i32>) {
        *self.exited.lock().expect("lock") = true;
    }

    fn release(&self) {
        self.flow.close();
    }
}

/// The fake server (its id and pid) flooding a client that reads nothing, until it waits.
fn waiting_server(bridge: &Bridge, count: usize) -> (String, u32, Arc<SlowClient>) {
    let (id, first) = bridge.start();
    let pid = bridge.server_pid(&id, &first);
    let client = SlowClient::connect(bridge, &id);
    bridge.send(
        &id,
        &json!({ "jsonrpc": "2.0", "method": "test/flood",
                 "params": { "count": count, "size": MESSAGE } }),
    );
    wait_until("the flood to fill the limit", || {
        (client.got() * (MESSAGE + 1024) >= LIMIT).then_some(())
    });
    (id, pid, client)
}

fn assert_reader_ended(client: Arc<SlowClient>) {
    let held: Weak<SlowClient> = Arc::downgrade(&client);
    drop(client);
    assert!(
        eventually(TIMEOUT, || held.strong_count() == 0),
        "something still holds the client"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_server_nobody_reads_waits_and_nothing_is_lost_once_it_is_read() {
    let bridge = Bridge::new(&[]);
    let (_, pid, client) = waiting_server(&bridge, 1_000);
    assert!(
        client.got() <= LIMIT / MESSAGE + 1,
        "{} unread",
        client.got()
    );
    assert!(is_alive(pid), "it waits, it is not stopped");

    assert!(eventually(TIMEOUT, || {
        client.take_all();
        client.got() == 1_000
    }));

    assert!(client.numbers().into_iter().eq(0..1_000));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn stopping_a_server_that_waits_ends_it_and_its_reader() {
    let bridge = Bridge::new(&[]);
    let (id, pid, client) = waiting_server(&bridge, 100_000);

    bridge
        .handlers
        .stop_language_server
        .handle(StopLanguageServerCommand { server_id: id })
        .expect("stopped");

    assert!(eventually(TIMEOUT, || client.has_exited()));
    assert!(!is_alive(pid));
    assert_reader_ended(client);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn quitting_the_app_ends_a_server_that_waits() {
    let bridge = Bridge::new(&[]);
    let (_, pid, client) = waiting_server(&bridge, 100_000);

    bridge
        .handlers
        .stop_all_language_servers
        .handle(StopAllLanguageServersCommand);

    assert!(!is_alive(pid));
    assert_reader_ended(client);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn another_client_takes_over_from_one_that_reads_nothing() {
    let bridge = Bridge::new(&[]);
    let (id, _, stalled) = waiting_server(&bridge, 200);

    let next = SlowClient::connect(&bridge, &id);

    assert!(eventually(TIMEOUT, || {
        next.take_all();
        next.numbers().last() == Some(&199)
    }));
    let numbers = next.numbers();
    assert!(numbers.windows(2).all(|pair| pair[0] + 1 == pair[1]));
    assert_reader_ended(stalled);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn an_answer_of_the_bridge_never_waits_for_the_editor() {
    let bridge = Bridge::new(&[]);
    let (id, client) = bridge.start();
    let initialize = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} });
    bridge.send(&id, &initialize);
    client.response(json!(1));
    let full = SlowClient::connect(&bridge, &id);
    assert!(full.flow.admit(LIMIT));

    // On this thread, as the app's on its main one: waiting here would never end.
    bridge.send(&id, &initialize);

    assert_eq!(full.got(), 1, "the repeated handshake was answered");
}
