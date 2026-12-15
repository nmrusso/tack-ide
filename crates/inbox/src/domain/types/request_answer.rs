use std::collections::BTreeMap;

/// The user's answer to a pending request, from the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestAnswer {
    /// Run it, this once.
    Allow,
    /// Run it and keep Claude's suggestion number `suggestion` ("always allow …").
    AllowAlways { suggestion: usize },
    /// Do not run it (a plan: keep planning); `message` tells the agent why or what to change.
    Deny { message: String },
    /// The answers to a question request, by question text (several options of a multi-select
    /// question joined by `, `; free text as typed).
    Answers(BTreeMap<String, String>),
}
