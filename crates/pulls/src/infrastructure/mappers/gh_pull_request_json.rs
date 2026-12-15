use serde::Deserialize;

use crate::domain::model::pull_request_check::PullRequestCheck;
use crate::domain::model::pull_request_status::PullRequestStatus;
use crate::domain::types::check_state::CheckState;
use crate::domain::types::mergeable::Mergeable;
use crate::domain::types::pull_request_state::PullRequestState;
use crate::domain::types::review_decision::ReviewDecision;

/// The fields asked for with `gh pr list --json`.
pub(crate) const FIELDS: &str = "number,title,url,state,isDraft,headRefName,headRefOid,baseRefName,\
statusCheckRollup,reviewDecision,mergeable,updatedAt";

/// One pull request as `gh pr list --json FIELDS` prints it. Every field is optional and
/// unknown ones are ignored: an older or newer `gh` still reads.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct GhPullRequestJson {
    number: Option<u32>,
    title: Option<String>,
    url: Option<String>,
    state: Option<String>,
    is_draft: Option<bool>,
    head_ref_name: Option<String>,
    head_ref_oid: Option<String>,
    base_ref_name: Option<String>,
    status_check_rollup: Option<Vec<GhCheckJson>>,
    review_decision: Option<String>,
    mergeable: Option<String>,
    updated_at: Option<String>,
}

/// A check run (`__typename: CheckRun`: `name`, `status`, `conclusion`, `detailsUrl`) or a
/// commit status (`StatusContext`: `context`, `state`, `targetUrl`).
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct GhCheckJson {
    #[serde(rename = "__typename")]
    typename: Option<String>,
    name: Option<String>,
    context: Option<String>,
    workflow_name: Option<String>,
    status: Option<String>,
    conclusion: Option<String>,
    state: Option<String>,
    details_url: Option<String>,
    target_url: Option<String>,
    started_at: Option<String>,
    completed_at: Option<String>,
}

/// The pull request of a branch among what `gh pr list --head <branch> --state all` printed
/// (newest first): the open one, else the newest. `Ok(None)` when there is none; `Err` when
/// the output is not that JSON.
pub(crate) fn branch_pull_request(stdout: &[u8]) -> Result<Option<PullRequestStatus>, String> {
    let listed: Vec<GhPullRequestJson> = serde_json::from_slice(stdout)
        .map_err(|error| format!("unexpected `gh pr list` output: {error}"))?;
    let mut statuses: Vec<PullRequestStatus> = listed
        .into_iter()
        .filter_map(GhPullRequestJson::into_status)
        .collect();
    let open = statuses.iter().position(PullRequestStatus::is_open);
    Ok(match open {
        Some(index) => Some(statuses.swap_remove(index)),
        None => statuses.into_iter().next(),
    })
}

impl GhPullRequestJson {
    /// `None` without the fields a pull request cannot be shown without.
    fn into_status(self) -> Option<PullRequestStatus> {
        let state = match upper(self.state.as_deref())?.as_str() {
            "OPEN" => PullRequestState::Open,
            "CLOSED" => PullRequestState::Closed,
            "MERGED" => PullRequestState::Merged,
            _ => return None,
        };
        let head_branch = self.head_ref_name.unwrap_or_default();
        Some(PullRequestStatus {
            number: self.number?,
            title: self.title.unwrap_or_default(),
            url: self.url?,
            state,
            is_draft: self.is_draft.unwrap_or(false),
            head_branch,
            base_branch: self.base_ref_name.unwrap_or_default(),
            head_commit: self.head_ref_oid.filter(|oid| !oid.is_empty()),
            checks: self
                .status_check_rollup
                .unwrap_or_default()
                .into_iter()
                .map(GhCheckJson::into_check)
                .collect(),
            review_decision: match upper(self.review_decision.as_deref()).as_deref() {
                Some("APPROVED") => Some(ReviewDecision::Approved),
                Some("CHANGES_REQUESTED") => Some(ReviewDecision::ChangesRequested),
                Some("REVIEW_REQUIRED") => Some(ReviewDecision::ReviewRequired),
                _ => None,
            },
            unresolved_threads: None,
            mergeable: match upper(self.mergeable.as_deref()).as_deref() {
                Some("MERGEABLE") => Mergeable::Mergeable,
                Some("CONFLICTING") => Mergeable::Conflicting,
                _ => Mergeable::Unknown,
            },
            updated_at: moment(self.updated_at),
        })
    }
}

impl GhCheckJson {
    fn into_check(self) -> PullRequestCheck {
        let is_status = self.typename.as_deref() == Some("StatusContext")
            || (self.typename.is_none() && self.context.is_some() && self.name.is_none());
        let (state, conclusion) = if is_status {
            commit_status(self.state.as_deref())
        } else {
            check_run(self.status.as_deref(), self.conclusion.as_deref())
        };
        let name = self
            .name
            .or(self.context)
            .or(self.workflow_name)
            .unwrap_or_else(|| "check".to_owned());
        PullRequestCheck {
            name,
            state,
            conclusion,
            url: present(self.details_url).or_else(|| present(self.target_url)),
            started_at: moment(self.started_at),
            completed_at: moment(self.completed_at),
        }
    }
}

/// A check run: pending until `COMPLETED`, then by its conclusion.
fn check_run(status: Option<&str>, conclusion: Option<&str>) -> (CheckState, Option<String>) {
    let status = upper(status);
    if status
        .as_deref()
        .is_some_and(|status| status != "COMPLETED")
    {
        return (
            CheckState::Pending,
            status.map(|status| status.to_lowercase()),
        );
    }
    let Some(conclusion) = upper(conclusion) else {
        return (
            CheckState::Pending,
            status.map(|status| status.to_lowercase()),
        );
    };
    let state = match conclusion.as_str() {
        "SUCCESS" => CheckState::Passing,
        "NEUTRAL" | "SKIPPED" | "STALE" => CheckState::Skipped,
        "FAILURE" | "TIMED_OUT" | "CANCELLED" | "ACTION_REQUIRED" | "STARTUP_FAILURE" => {
            CheckState::Failing
        }
        _ => CheckState::Pending,
    };
    (state, Some(conclusion.to_lowercase()))
}

/// A commit status: `SUCCESS`, `PENDING`/`EXPECTED`, `FAILURE`/`ERROR`.
fn commit_status(state: Option<&str>) -> (CheckState, Option<String>) {
    let Some(state) = upper(state) else {
        return (CheckState::Pending, None);
    };
    let check_state = match state.as_str() {
        "SUCCESS" => CheckState::Passing,
        "FAILURE" | "ERROR" => CheckState::Failing,
        _ => CheckState::Pending,
    };
    (check_state, Some(state.to_lowercase()))
}

/// A non-empty word, uppercase.
fn upper(word: Option<&str>) -> Option<String> {
    word.map(str::trim)
        .filter(|word| !word.is_empty())
        .map(str::to_uppercase)
}

fn present(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty())
}

/// A time `gh` printed; its zero time (`0001-01-01T00:00:00Z`) means none.
fn moment(time: Option<String>) -> Option<String> {
    present(time).filter(|time| !time.starts_with("0001-01-01"))
}
