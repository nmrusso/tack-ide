use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::application::ports::port_probe::PortProbe;
use crate::application::ports::run_terminals::RunTerminals;
use crate::application::services::run_outputs::RunOutputs;
use crate::application::services::run_registry::{RunRegistry, RunTransaction};
use crate::domain::model::run::{Run, RunId};
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::services::port_allocator;
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_placement::RunPlacement;
use crate::domain::types::terminal_ref::TerminalRef;

/// How often a port wait probes again when no terminal exits: a port can also be let go by a
/// process the terminal's exit does not report (a child still ending).
const PORT_RECHECK: Duration = Duration::from_millis(50);

/// Starts and stops a run's process: chooses its port, spawns its terminal with a fresh output
/// tap (the URL it announces is recorded on the run) and kills it. Shared by start, restart,
/// stop and stop-all.
#[derive(Clone)]
pub(crate) struct RunLauncher {
    terminals: Arc<dyn RunTerminals>,
    probe: Arc<dyn PortProbe>,
    outputs: RunOutputs,
    registry: RunRegistry,
    port_wait: Duration,
}

impl RunLauncher {
    pub(crate) fn new(
        terminals: Arc<dyn RunTerminals>,
        probe: Arc<dyn PortProbe>,
        outputs: RunOutputs,
        registry: RunRegistry,
        port_wait: Duration,
    ) -> Self {
        Self {
            terminals,
            probe,
            outputs,
            registry,
            port_wait,
        }
    }

    /// The port run `run_id` gets, when its configuration has a port variable: `previous`
    /// (its port before a restart) once it is free again (waiting up to the port wait for the
    /// old process to let it go), else its default when free, else the next free one, else any
    /// free one. Never a port another live run holds. Blocking (it may wait): call it outside a
    /// registry transaction, then `confirm_port` inside one.
    pub(crate) fn choose_port(
        &self,
        run_id: RunId,
        configuration: &RunConfiguration,
        previous: Option<u16>,
    ) -> Result<Option<u16>, RunError> {
        if configuration.port().is_none() {
            return Ok(None);
        }
        let held = self.registry.read(|tx| tx.held_ports(Some(run_id)));
        if let Some(previous) = previous.filter(|port| !held.contains(port))
            && self.wait_until_free(previous)
        {
            return Ok(Some(previous));
        }
        self.free_port(configuration, &held)
    }

    /// `chosen` (by `choose_port`, before the transaction `tx`) when no other live run took it
    /// meanwhile, else a free port chosen again without waiting.
    pub(crate) fn confirm_port(
        &self,
        tx: &RunTransaction<'_>,
        run_id: RunId,
        configuration: &RunConfiguration,
        chosen: Option<u16>,
    ) -> Result<Option<u16>, RunError> {
        let held = tx.held_ports(Some(run_id));
        match chosen {
            Some(port) if held.contains(&port) => self.free_port(configuration, &held),
            _ => Ok(chosen),
        }
    }

    /// Its default port when free, else the next free one, else any free one; never one in
    /// `held`.
    fn free_port(
        &self,
        configuration: &RunConfiguration,
        held: &[u16],
    ) -> Result<Option<u16>, RunError> {
        let Some(setting) = configuration.port() else {
            return Ok(None);
        };
        port_allocator::choose(setting.default_port(), held, |port| {
            self.probe.is_free(port)
        })
        .or_else(|| self.probe.any_free().filter(|port| !held.contains(port)))
        .map(Some)
        .ok_or_else(|| RunError::NoFreePort(configuration.name().to_owned()))
    }

    /// Run `run_id` of `configuration`, started at `placement` (`size` columns × rows): running
    /// in a new terminal, or `failed` when its process cannot start.
    pub(crate) fn start(
        &self,
        configuration: &RunConfiguration,
        run_id: RunId,
        placement: RunPlacement,
        size: (u16, u16),
    ) -> Run {
        match self.spawn(configuration, run_id, &placement, size) {
            Ok(terminal) => Run::started(run_id, configuration, placement, terminal),
            Err(error) => Run::failed_to_start(
                run_id,
                configuration,
                placement,
                shared::error_chain(&error),
            ),
        }
    }

    /// `run` runs `configuration` again at `placement` (`size` columns × rows): in a new
    /// terminal, or `failed` when its process cannot start.
    pub(crate) fn relaunch(
        &self,
        configuration: &RunConfiguration,
        run: &mut Run,
        placement: RunPlacement,
        size: (u16, u16),
    ) {
        match self.spawn(configuration, run.id(), &placement, size) {
            Ok(terminal) => run.relaunched(terminal, placement),
            Err(error) => run.relaunch_failed(placement, shared::error_chain(&error)),
        }
    }

    /// `run` ends its process: `end` (`Run::stop`, `Run::begin_restart`) changes it and names
    /// the terminal to end, whose process group gets the hang-up (a forced kill after a grace
    /// period). A kill that fails is only logged: the process is gone already, and its exit is
    /// (or will be) recorded.
    pub(crate) fn stop(
        &self,
        run: &mut Run,
        end: impl FnOnce(&mut Run) -> Result<Option<TerminalRef>, RunError>,
    ) -> Result<(), RunError> {
        if let Some(terminal) = end(run)?
            && let Err(error) = self.terminals.kill(&terminal)
        {
            tracing::warn!(run_id = %run.id(), error = %shared::error_chain(&error), "run's terminal not killed");
        }
        Ok(())
    }

    /// Spawns `configuration`'s process for run `run_id` at `placement` (a terminal of its
    /// owner's session); from now on only its output counts for the run.
    fn spawn(
        &self,
        configuration: &RunConfiguration,
        run_id: RunId,
        placement: &RunPlacement,
        size: (u16, u16),
    ) -> Result<TerminalRef, RunError> {
        let launch = configuration.launch(
            &placement.worktree,
            placement.owner.session_id,
            placement.port,
            size,
        );
        let registry = self.registry.clone();
        let output = self.outputs.tap(
            run_id,
            configuration.url_pattern().cloned(),
            Arc::new(move |url| {
                registry.update(run_id, |run| run.found_url(url));
            }),
        );
        self.terminals.spawn(&launch, output)
    }

    /// Whether `port` is free within the port wait: probed again as soon as a terminal exits
    /// (the old process letting it go), and at least every `PORT_RECHECK`.
    fn wait_until_free(&self, port: u16) -> bool {
        let deadline = Instant::now() + self.port_wait;
        loop {
            let seen = self.registry.exits_seen();
            if self.probe.is_free(port) {
                return true;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            self.registry.wait_for_exit(seen, left.min(PORT_RECHECK));
        }
    }
}
