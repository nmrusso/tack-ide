use resources::{ResourceDetailView, ResourceRowKindView, ResourceUsageQuery, ResourceUsageView};

use crate::fakes::{Fixture, fixture};

fn usage(fixture: &Fixture) -> ResourceUsageView {
    fixture
        .handlers
        .resource_usage
        .handle(ResourceUsageQuery {})
        .expect("sampled")
}

#[test]
fn one_row_per_session_then_the_app_with_totals() {
    let fixture = fixture();
    fixture.stats.set_pss(20, 250);

    let usage = usage(&fixture);

    assert_eq!(usage.detail, ResourceDetailView::Full);
    assert_eq!(usage.cpu_count, 8);
    assert_eq!(usage.sampled_at, 1_000.0);
    let rows: Vec<(ResourceRowKindView, &str, Option<&str>, u64, u32)> = usage
        .rows
        .iter()
        .map(|row| {
            (
                row.kind,
                row.name.as_str(),
                row.project_name.as_deref(),
                row.memory_bytes,
                row.process_count,
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            (ResourceRowKindView::Session, "api", Some("acme"), 350, 2),
            (ResourceRowKindView::Session, "web", Some("acme"), 50, 1),
            (ResourceRowKindView::App, "", None, 500, 2),
        ]
    );
    assert_eq!(usage.rows[0].session_id.as_deref(), Some("a"));
    assert_eq!(usage.rows[0].provider.as_deref(), Some("claude"));
    assert_eq!(usage.totals.memory_bytes, 900);
    assert_eq!(usage.totals.process_count, 5);
    // Nothing to compare with yet.
    assert_eq!(usage.totals.cpu_percent, None);
    assert_eq!(usage.rows[0].cpu_percent, None);
}

#[test]
fn each_row_names_its_busiest_processes() {
    let fixture = fixture();

    let usage = usage(&fixture);

    let top: Vec<(u32, &str)> = usage.rows[0]
        .top
        .iter()
        .map(|process| (process.pid, process.name.as_str()))
        .collect();
    assert_eq!(top, vec![(20, "claude"), (21, "node")]);
}

#[test]
fn a_terminal_no_session_runs_in_is_its_own_row_named_after_its_session() {
    let fixture = fixture();
    fixture.stats.run(40, crate::fakes::APP, 40, "bash", 0, 70);
    fixture.stats.run(41, 40, 40, "cargo", 0, 30);
    fixture.owners.terminal("t-old", "a", 40);

    let usage = usage(&fixture);

    let terminal = usage
        .rows
        .iter()
        .find(|row| row.kind == ResourceRowKindView::Terminal)
        .expect("a terminal row");
    assert_eq!(terminal.terminal_id.as_deref(), Some("t-old"));
    assert_eq!(terminal.session_id.as_deref(), Some("a"));
    assert_eq!(terminal.name, "api");
    assert_eq!(terminal.memory_bytes, 100);
    assert_eq!(terminal.process_count, 2);
    assert_eq!(
        usage.rows.last().map(|row| row.kind),
        Some(ResourceRowKindView::App),
        "the app comes last"
    );
    assert_eq!(
        usage.rows.len(),
        4,
        "sessions' own terminals are not repeated"
    );
}

#[test]
fn a_session_whose_cli_does_not_run_has_an_empty_row() {
    let fixture = fixture();
    fixture.owners.session("c", "idle", None, None);

    let usage = usage(&fixture);

    let idle = &usage.rows[2];
    assert_eq!(idle.name, "idle");
    assert_eq!(idle.process_count, 0);
    assert_eq!(idle.memory_bytes, 0);
}

#[test]
fn a_one_off_read_compares_with_the_watchers_sample_without_moving_it() {
    let mut fixture = fixture();
    fixture
        .handlers
        .watch_resource_usage
        .handle(resources::WatchResourceUsageCommand {
            detail: ResourceDetailView::Full,
            interval_ms: 2_000,
        })
        .expect("watched");
    fixture
        .handlers
        .sample_resource_usage
        .handle(resources::SampleResourceUsageCommand {});
    fixture.published();
    fixture.pass(std::time::Duration::from_secs(2));
    fixture.stats.burn(20, 100);

    let first = usage(&fixture);
    let second = usage(&fixture);

    // 1 s of CPU in 2 s on 8 cores.
    assert_eq!(first.rows[0].cpu_percent, Some(6.25));
    assert_eq!(second.rows[0].cpu_percent, Some(6.25));
}

#[test]
fn no_proc_is_an_error() {
    let fixture = fixture();
    fixture.stats.make_unavailable();

    let result = fixture
        .handlers
        .resource_usage
        .handle(ResourceUsageQuery {});

    assert!(matches!(
        result,
        Err(resources::ResourceError::Unavailable(_))
    ));
}
