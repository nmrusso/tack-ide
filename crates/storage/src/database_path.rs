use std::path::{Path, PathBuf};

const APP_DIR: &str = "tack-ide";
const FILE_NAME: &str = "state.db";

/// The app's data folder: `<data_dir>/tack-ide`.
pub fn app_data_dir_in(data_dir: &Path) -> PathBuf {
    data_dir.join(APP_DIR)
}

/// `<data_dir>/tack-ide/state.db`.
pub fn database_path_in(data_dir: &Path) -> PathBuf {
    app_data_dir_in(data_dir).join(FILE_NAME)
}

/// The database under the OS data dir (`~/.local/share` on Linux); `None` when there is none.
pub fn default_database_path() -> Option<PathBuf> {
    dirs::data_dir().map(|data_dir| database_path_in(&data_dir))
}
