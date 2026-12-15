/// Port: a running transcript watch. Stops on `stop` or drop.
pub trait TranscriptWatch: Send {
    fn stop(&self);
}
