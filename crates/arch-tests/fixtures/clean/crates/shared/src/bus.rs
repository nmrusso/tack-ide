use tokio::sync::broadcast::Sender;

pub struct Bus(pub Sender<u8>);
