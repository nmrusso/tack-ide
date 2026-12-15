use serde::Deserialize;

/// The GraphQL query for the review threads of a pull request, by its URL.
pub(crate) const QUERY: &str = "query($url: URI!) { resource(url: $url) { \
... on PullRequest { reviewThreads(first: 100) { nodes { isResolved } } } } }";

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Answer {
    data: Option<Data>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Data {
    resource: Option<Resource>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Resource {
    review_threads: Option<Threads>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Threads {
    nodes: Vec<Thread>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Thread {
    is_resolved: bool,
}

/// How many review threads nobody resolved (of the first 100), from what `gh api graphql
/// -f query=QUERY` printed; `None` when it does not say.
pub(crate) fn unresolved_threads(stdout: &[u8]) -> Option<u32> {
    let answer: Answer = serde_json::from_slice(stdout).ok()?;
    let threads = answer.data?.resource?.review_threads?;
    let unresolved = threads
        .nodes
        .iter()
        .filter(|thread| !thread.is_resolved)
        .count();
    u32::try_from(unresolved).ok()
}
