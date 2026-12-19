use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use shared::{Id, Timestamp};

use crate::domain::model::document_path::DocumentPath;
use crate::domain::model::language_server_spec::LanguageServerSpec;
use crate::domain::model::server_key::ServerKey;
use crate::domain::model::server_root::ServerRoot;

pub type LanguageServerId = Id<LanguageServer>;

/// A live language server process for one (root, server). It exists from the moment it is
/// started until it is stopped or exits; then it is forgotten (a later request starts a new one).
///
/// Its lifetime follows the documents the editor has open on it: with at least one open it
/// never stops for inactivity; once the last one is closed it stops after a grace period,
/// unless a document is opened again meanwhile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageServer {
    id: LanguageServerId,
    key: ServerKey,
    spec: LanguageServerSpec,
    binary: PathBuf,
    /// Open documents. `Some(deadline)`: open until then unless opened again (the editor
    /// reloaded and has not registered it yet).
    documents: BTreeMap<DocumentPath, Option<Timestamp>>,
    /// Since when it has had no open document (`None` while it has some).
    emptied_at: Option<Timestamp>,
    /// Last document open/close, connection or message: decides which server makes room.
    last_used: Timestamp,
}

impl LanguageServer {
    /// A server being started now from `binary` (the located `spec.program()`), with no
    /// document open yet.
    pub fn started(
        id: LanguageServerId,
        root: ServerRoot,
        spec: LanguageServerSpec,
        binary: PathBuf,
        now: Timestamp,
    ) -> Self {
        Self {
            id,
            key: ServerKey::new(root, &spec),
            spec,
            binary,
            documents: BTreeMap::new(),
            emptied_at: Some(now),
            last_used: now,
        }
    }

    pub fn id(&self) -> LanguageServerId {
        self.id
    }

    pub fn key(&self) -> &ServerKey {
        &self.key
    }

    pub fn root(&self) -> &ServerRoot {
        self.key.root()
    }

    pub fn spec(&self) -> &LanguageServerSpec {
        &self.spec
    }

    pub fn binary(&self) -> &Path {
        &self.binary
    }

    pub fn last_used(&self) -> Timestamp {
        self.last_used
    }

    /// The open documents, sorted.
    pub fn documents(&self) -> impl Iterator<Item = &DocumentPath> {
        self.documents.keys()
    }

    /// The editor opened `path` (again): it stays open until closed. Cancels a pending stop.
    pub fn open_document(&mut self, path: DocumentPath, now: Timestamp) {
        self.documents.insert(path, None);
        self.emptied_at = None;
        self.touch(now);
    }

    /// The editor closed `path`; closing the last document starts the grace period.
    pub fn close_document(&mut self, path: &DocumentPath, now: Timestamp) {
        if self.documents.remove(path).is_some() && self.documents.is_empty() {
            self.emptied_at = Some(now);
        }
        self.touch(now);
    }

    /// The editor reloaded: every open document stays open only until `deadline` unless the
    /// editor opens it again.
    pub fn expire_documents_at(&mut self, deadline: Timestamp) {
        for expiry in self.documents.values_mut() {
            expiry.get_or_insert(deadline);
        }
    }

    /// Drops the documents whose deadline passed at `now`, as if closed at their deadline.
    pub fn release_expired_documents(&mut self, now: Timestamp) {
        let expired: Vec<(DocumentPath, Timestamp)> = self
            .documents
            .iter()
            .filter_map(|(path, expiry)| {
                expiry
                    .filter(|deadline| *deadline <= now)
                    .map(|deadline| (path.clone(), deadline))
            })
            .collect();
        let Some(last) = expired.iter().map(|(_, deadline)| *deadline).max() else {
            return;
        };
        for (path, _) in &expired {
            self.documents.remove(path);
        }
        if self.documents.is_empty() {
            self.emptied_at = Some(self.emptied_at.map_or(last, |at| at.max(last)));
        }
    }

    pub fn has_open_documents(&self) -> bool {
        !self.documents.is_empty()
    }

    /// Without open documents for at least `grace` at `now` (after releasing the expired ones).
    pub fn is_unused_for(&self, now: Timestamp, grace: Duration) -> bool {
        if self.has_open_documents() {
            return false;
        }
        let grace = i64::try_from(grace.as_millis()).unwrap_or(i64::MAX);
        self.emptied_at
            .is_some_and(|at| now.as_millis().saturating_sub(at.as_millis()) >= grace)
    }

    /// The editor used it at `now` (it never goes back in time).
    pub fn touch(&mut self, now: Timestamp) {
        self.last_used = self.last_used.max(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::language_id::LanguageId;

    const GRACE: Duration = Duration::from_secs(30);

    fn at(seconds: i64) -> Timestamp {
        Timestamp::from_millis(seconds * 1_000)
    }

    fn doc(name: &str) -> DocumentPath {
        DocumentPath::new(format!("/work/repo/{name}")).expect("absolute")
    }

    fn server(started: Timestamp) -> LanguageServer {
        LanguageServer::started(
            LanguageServerId::new(),
            ServerRoot::new("/work/repo").expect("root"),
            LanguageServerSpec::new(
                vec![LanguageId::new("rust").expect("id")],
                "rust-analyzer",
                Vec::new(),
                "rustup component add rust-analyzer",
            ),
            PathBuf::from("/usr/bin/rust-analyzer"),
            started,
        )
    }

    fn documents(server: &LanguageServer) -> Vec<String> {
        server.documents().map(ToString::to_string).collect()
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn is_keyed_by_root_and_server_name() {
        let server = server(at(0));
        assert_eq!(server.key().root().as_path(), Path::new("/work/repo"));
        assert_eq!(server.key().server(), "rust-analyzer");
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn never_stops_while_a_document_is_open() {
        let mut server = server(at(0));
        server.open_document(doc("main.rs"), at(0));

        assert!(server.has_open_documents());
        assert!(!server.is_unused_for(at(1_000_000), GRACE));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn stops_once_the_last_document_has_been_closed_for_the_grace() {
        let mut server = server(at(0));
        server.open_document(doc("a.rs"), at(0));
        server.open_document(doc("b.rs"), at(1));
        server.close_document(&doc("a.rs"), at(2));
        assert!(!server.is_unused_for(at(100), GRACE), "b.rs is still open");

        server.close_document(&doc("b.rs"), at(10));

        assert!(!server.is_unused_for(at(39), GRACE));
        assert!(server.is_unused_for(at(40), GRACE));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn opening_a_document_within_the_grace_cancels_the_stop() {
        let mut server = server(at(0));
        server.open_document(doc("a.rs"), at(0));
        server.close_document(&doc("a.rs"), at(10));

        server.open_document(doc("b.rs"), at(20));

        assert!(!server.is_unused_for(at(1_000), GRACE));
        assert_eq!(documents(&server), vec!["/work/repo/b.rs"]);
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn a_server_that_never_got_a_document_stops_after_the_grace() {
        let server = server(at(0));
        assert!(!server.is_unused_for(at(29), GRACE));
        assert!(server.is_unused_for(at(30), GRACE));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn closing_an_unknown_document_changes_nothing_but_counts_as_use() {
        let mut server = server(at(0));
        server.open_document(doc("a.rs"), at(0));

        server.close_document(&doc("other.rs"), at(5));

        assert_eq!(documents(&server), vec!["/work/repo/a.rs"]);
        assert_eq!(server.last_used(), at(5));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn after_a_reload_documents_not_opened_again_are_dropped_at_their_deadline() {
        let mut server = server(at(0));
        server.open_document(doc("a.rs"), at(0));
        server.open_document(doc("b.rs"), at(0));

        server.expire_documents_at(at(130));
        server.open_document(doc("a.rs"), at(110));
        server.release_expired_documents(at(129));
        assert_eq!(
            documents(&server).len(),
            2,
            "b.rs is kept until its deadline"
        );
        server.release_expired_documents(at(130));

        assert_eq!(documents(&server), vec!["/work/repo/a.rs"]);
        assert!(!server.is_unused_for(at(1_000), GRACE));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn documents_dropped_after_a_reload_count_as_closed_at_their_deadline() {
        let mut server = server(at(0));
        server.open_document(doc("a.rs"), at(0));
        server.expire_documents_at(at(130));

        server.release_expired_documents(at(135));

        assert!(!server.has_open_documents());
        assert!(!server.is_unused_for(at(159), GRACE));
        assert!(server.is_unused_for(at(160), GRACE));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn touching_renews_it_but_never_goes_back() {
        let mut server = server(at(1));
        server.touch(at(5));
        assert_eq!(server.last_used(), at(5));
        server.touch(at(2));
        assert_eq!(server.last_used(), at(5));
    }
}
