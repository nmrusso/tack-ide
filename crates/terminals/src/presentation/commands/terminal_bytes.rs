use specta::Types;
use specta::datatype::DataType;
use tauri::ipc::{InvokeResponseBody, IpcResponse};

/// One chunk of a terminal's output as its channel carries it: raw bytes, an `ArrayBuffer` in the
/// page (a `Vec<u8>` would travel as a JSON array of numbers, about three times as large, and be
/// parsed there).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalBytes(Vec<u8>);

impl TerminalBytes {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }
}

impl IpcResponse for TerminalBytes {
    fn body(self) -> tauri::Result<InvokeResponseBody> {
        Ok(InvokeResponseBody::Raw(self.0))
    }
}

impl specta::Type for TerminalBytes {
    fn definition(_: &mut Types) -> DataType {
        specta_typescript::define("ArrayBuffer").into()
    }
}
