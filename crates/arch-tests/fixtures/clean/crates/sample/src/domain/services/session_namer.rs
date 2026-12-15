use tokio::sync::Mutex;

pub struct SessionNamer {
    pub last: Mutex<String>,
}
