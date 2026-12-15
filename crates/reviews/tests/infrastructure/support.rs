//! Rows the Reviews tables refer to, seeded as their own modules would save them, and a review
//! sent as it was previewed.

use reviews::wiring::ReviewHandlers;
use reviews::{PreviewReviewQuery, SendReviewCommand};
use storage::{Database, block_on_storage};

/// Saves a project `project_id` and its session `session_id`, as their modules would.
pub fn seed_session(database: &Database, project_id: &str, session_id: &str) {
    let pool = database.pool().clone();
    let (project_id, session_id) = (project_id.to_owned(), session_id.to_owned());
    block_on_storage(async move {
        sqlx::query(
            "INSERT INTO projects (id, path, name, is_open, created_at, last_opened_at)
             VALUES (?, '/work/app', 'app', 1, 1, 1)",
        )
        .bind(&project_id)
        .execute(&pool)
        .await
        .expect("project");
        sqlx::query(
            "INSERT INTO sessions (id, project_id, provider, cwd, status, tab_order, created_at,
                                   last_active_at)
             VALUES (?, ?, 'claude', '/work/app', 'running', 0, 1, 1)",
        )
        .bind(session_id)
        .bind(project_id)
        .execute(&pool)
        .await
        .expect("session");
    });
}

/// The command that sends the review `query` previews, as it reads now.
pub fn previewed(handlers: &ReviewHandlers, query: PreviewReviewQuery) -> SendReviewCommand {
    let preview = handlers
        .preview_review
        .handle(query.clone())
        .expect("previewed");
    SendReviewCommand {
        session_id: query.session_id,
        worktree_path: query.worktree_path,
        subagent_id: query.subagent_id,
        note: query.note,
        previewed_message: preview.message,
    }
}
