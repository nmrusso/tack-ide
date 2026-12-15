/// The bundled "Kiro" workflow profile: one folder per feature under `.kiro/specs/`, with
/// `requirements.md`, `design.md` and `tasks.md` (`- [ ]` pending, `- [-]` in progress, `- [x]`
/// done; an optional task is written `- [ ]*`).
pub(crate) const KIRO_PROFILE_TEMPLATE: &str = r#"# Workflow profile for Tack IDE: Kiro specs.
version = 2

[workflow]
name = "Kiro"

[feature]
dir = ".kiro/specs"
from = "branch"                                 # the branch's folder, else the most recent one

[[artifacts]]
id = "requirements"
label = "Requirements"
path = ".kiro/specs/{feature}/requirements.md"
kind = "doc"

[[artifacts]]
id = "design"
label = "Design"
path = ".kiro/specs/{feature}/design.md"
kind = "doc"

[[artifacts]]
id = "tasks"
label = "Tasks"
path = ".kiro/specs/{feature}/tasks.md"
kind = "tasks"
tasks = { pending = "[ ]", in_progress = "[-]", done = "[x]", blocked = "[!]" }

[[artifacts]]
id = "other"
label = "Other"
glob = ".kiro/specs/{feature}/*.md"
kind = "doc"
"#;
