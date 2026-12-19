use std::path::PathBuf;

use workflows::{
    ArtifactsChanged, UnwatchAllArtifactsCommand, UnwatchArtifactsCommand, WatchArtifactsCommand,
};

use test_support::drain;

use crate::fakes::{PROFILE, ROOT, fixture, with_profile};

fn watch(branch: &str) -> WatchArtifactsCommand {
    WatchArtifactsCommand {
        root: ROOT.to_owned(),
        branch: Some(branch.to_owned()),
        session_name: None,
        feature: None,
        ticket: None,
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn watches_the_profile_and_the_artifact_folders() {
    let fixture = with_profile();
    fixture
        .handlers
        .watch_artifacts
        .handle(watch("ABC-1"))
        .expect("watching");
    let scope = fixture.watcher.scope(ROOT).expect("watched");
    assert_eq!(
        scope.entries().collect::<Vec<_>>(),
        vec![".CHANGELOG", ".aiside", ".tack"]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_legacy_profile_alone_is_followed_like_a_new_one() {
    let fixture = fixture();
    fixture.source.set_legacy(ROOT, PROFILE);
    fixture
        .handlers
        .watch_artifacts
        .handle(watch("ABC-1"))
        .expect("watching");
    let scope = fixture.watcher.scope(ROOT).expect("watched");
    assert_eq!(
        scope.entries().collect::<Vec<_>>(),
        vec![".CHANGELOG", ".aiside", ".tack"]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn without_a_profile_it_watches_for_one_or_a_convention_to_appear() {
    let fixture = fixture();
    fixture
        .handlers
        .watch_artifacts
        .handle(watch("ABC-1"))
        .expect("watching");
    let scope = fixture.watcher.scope(ROOT).expect("watched");
    assert_eq!(
        scope.entries().collect::<Vec<_>>(),
        vec![".CHANGELOG", ".aiside", ".kiro", ".tack", "specs"]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_invalid_profile_is_watched_so_its_fix_is_seen() {
    let fixture = fixture();
    fixture.source.set(ROOT, "version = 1\n");
    fixture
        .handlers
        .watch_artifacts
        .handle(watch("ABC-1"))
        .expect("watching");
    let scope = fixture.watcher.scope(ROOT).expect("watched");
    assert_eq!(
        scope.entries().collect::<Vec<_>>(),
        vec![".CHANGELOG", ".aiside", ".kiro", ".tack", "specs"]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reported_changes_are_published_as_artifacts_changed() {
    let mut fixture = with_profile();
    fixture
        .handlers
        .watch_artifacts
        .handle(watch("ABC-1"))
        .expect("watching");
    fixture.watcher.report(
        ROOT,
        &[
            ".CHANGELOG/ABC-1/PLAN.md",
            ".tack/workflow.toml",
            ".CHANGELOG/ABC-1/PLAN.md",
        ],
    );
    fixture.watcher.report(ROOT, &[]);
    assert_eq!(
        drain(&mut fixture.changes),
        vec![ArtifactsChanged {
            root: PathBuf::from(ROOT),
            paths: vec![
                ".CHANGELOG/ABC-1/PLAN.md".to_owned(),
                ".tack/workflow.toml".to_owned()
            ],
        }]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unwatch_stops_watching() {
    let fixture = with_profile();
    fixture
        .handlers
        .watch_artifacts
        .handle(watch("ABC-1"))
        .expect("watching");
    fixture
        .handlers
        .unwatch_artifacts
        .handle(UnwatchArtifactsCommand {
            root: ROOT.to_owned(),
        })
        .expect("unwatched");
    assert_eq!(fixture.watcher.scope(ROOT), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unwatching_all_stops_every_watched_tree() {
    let fixture = with_profile();
    fixture
        .handlers
        .watch_artifacts
        .handle(watch("ABC-1"))
        .expect("watching");

    let stopped = fixture
        .handlers
        .unwatch_all_artifacts
        .handle(UnwatchAllArtifactsCommand);

    assert_eq!(stopped, 1);
    assert!(fixture.watcher.scope(ROOT).is_none());
}
