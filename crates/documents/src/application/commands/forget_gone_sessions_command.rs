/// Drop the documents of the sessions that can never come back: closed, and in no saved set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForgetGoneSessionsCommand;
