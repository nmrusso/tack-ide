/// The bundled "Spec Kit" workflow profile (github/spec-kit): one folder per feature under
/// `specs/`, named like the feature's branch (`001-photo-albums`), with `spec.md`, `plan.md` and
/// `tasks.md` (`- [ ]` pending, `- [X]` done; markers are matched in any letter case).
pub(crate) const SPEC_KIT_PROFILE_TEMPLATE: &str = r#"# Workflow profile for Tack IDE: Spec Kit (github/spec-kit).
version = 2

[workflow]
name = "Spec Kit"

[feature]
dir = "specs"
from = "branch"                                 # the branch's folder, else the most recent one

[[artifacts]]
id = "spec"
label = "Spec"
path = "specs/{feature}/spec.md"
kind = "doc"

[[artifacts]]
id = "plan"
label = "Plan"
path = "specs/{feature}/plan.md"
kind = "doc"

[[artifacts]]
id = "tasks"
label = "Tasks"
path = "specs/{feature}/tasks.md"
kind = "tasks"
tasks = { pending = "[ ]", in_progress = "[>]", done = "[x]", blocked = "[!]" }

[[artifacts]]
id = "other"
label = "Other"
glob = "specs/{feature}/**/*.md"
kind = "doc"
"#;
