use std::fs::{self, Metadata, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

use crate::domain::model::provider_model::ProviderModel;
use crate::domain::services::model_catalog::ModelCatalog;
use crate::domain::types::provider_kind::ProviderKind;
use crate::infrastructure::mappers::codex_models_mapper;

/// A larger file is not the cache (Codex 0.169 writes about 600 KB).
const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// `ModelCatalog` on the file where Codex keeps the models it last got from its service
/// (`$CODEX_HOME/models_cache.json`): Codex refreshes it itself, so the list follows the user's
/// account and the installed version without the app knowing any name. Read at each call, never
/// written. Claude records nothing the app reads.
///
/// Without a file (`disabled`, not there yet, too large, not a regular file, malformed) no model is
/// known.
pub(crate) struct CodexModelCache {
    file: Option<PathBuf>,
}

impl CodexModelCache {
    pub(crate) fn new(file: PathBuf) -> Self {
        Self { file: Some(file) }
    }

    pub(crate) fn disabled() -> Self {
        Self { file: None }
    }
}

impl ModelCatalog for CodexModelCache {
    fn recorded_models(&self, kind: ProviderKind) -> Vec<ProviderModel> {
        let Some(file) = self.file.as_deref().filter(|_| kind == ProviderKind::Codex) else {
            return Vec::new();
        };
        match read(file) {
            Ok(content) => codex_models_mapper::listed_models(&content),
            Err(error) => {
                tracing::debug!(%error, "codex's models cache cannot be read");
                Vec::new()
            }
        }
    }
}

/// The content of the regular file at `path` (a link is followed: users keep their dotfiles
/// elsewhere), `MAX_BYTES` at most. Never waits: a FIFO or a device is refused.
fn read(path: &Path) -> io::Result<Vec<u8>> {
    // Looked at before opening (opening a device may do something by itself), and again on what
    // was opened, in case it was replaced meanwhile.
    ensure_small_regular_file(&fs::metadata(path)?)?;
    let mut options = OpenOptions::new();
    options.read(true);
    // Not waiting for a FIFO put there meanwhile (Windows has none).
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(nix::libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    ensure_small_regular_file(&file.metadata()?)?;
    let mut content = Vec::new();
    file.take(MAX_BYTES).read_to_end(&mut content)?;
    Ok(content)
}

fn ensure_small_regular_file(metadata: &Metadata) -> io::Result<()> {
    if !metadata.is_file() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    if metadata.len() > MAX_BYTES {
        return Err(io::Error::new(ErrorKind::FileTooLarge, "too large"));
    }
    Ok(())
}
