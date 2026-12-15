/// The bundled "SDD" workflow profile (TECHNICAL.md §3.5 Workflows): what a project gets when it
/// asks to create a profile. The ticket is the branch name when it looks like `ABC-123`.
pub(crate) const SDD_PROFILE_TEMPLATE: &str = r#"# Workflow profile for Tack IDE (TECHNICAL.md §3.5 Workflows).
# It says where the artifacts of your workflow skills live and how to read them.
version = 1

[workflow]
name = "SDD"

[ticket]
from_branch = '^(?P<id>[A-Z]+-\d+)$'          # the ticket comes from the session's branch
# url = "https://tracker.example.com/issue/{id}" # optional link

[[artifacts]]
id = "plan"
label = "Plan"
path = ".CHANGELOG/{ticket}/PLAN.md"
kind = "tasks"
tasks = { pending = "[ ]", in_progress = "[>]", done = "[x]", blocked = "[!]" }

[[artifacts]]
id = "feature"
label = "Feature"
path = ".CHANGELOG/{ticket}/feature.md"
kind = "doc"

[[artifacts]]
id = "tests"
label = "Tests"
path = ".CHANGELOG/{ticket}/tests.md"
kind = "doc"

[[artifacts]]
id = "other"
label = "Other"
glob = ".CHANGELOG/{ticket}/*.md"
kind = "doc"
"#;
