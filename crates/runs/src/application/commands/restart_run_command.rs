use serde::Deserialize;

/// Run a run again (stopping it first when it runs), with the same port when it is free, in a
/// new terminal of `cols`×`rows` (attach its output again: same run id).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RestartRunCommand {
    pub run_id: String,
    pub cols: u16,
    pub rows: u16,
}
