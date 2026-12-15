use serde::Deserialize;
use shared::OutputFlows;
use tauri::State;

/// How much of a channel the page has taken.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OutputTaken {
    /// The channel's id, as the page made it (`Channel.id`).
    pub channel_id: u32,
    /// How many of its messages the page is done with since the channel started (modulo 2^32).
    pub taken: u32,
}

/// The page has shown (or dropped) the messages of an output channel up to here: a terminal's,
/// session's or run's output, or a language server's messages. Until it says so, whatever
/// prints there waits once too much is unread. A channel that is gone is not an error.
// Synchronous on purpose: it only counts, and a process may be waiting for it.
#[tauri::command]
pub fn acknowledge_output(flows: State<'_, OutputFlows>, command: OutputTaken) {
    flows.take(command.channel_id, command.taken);
}
