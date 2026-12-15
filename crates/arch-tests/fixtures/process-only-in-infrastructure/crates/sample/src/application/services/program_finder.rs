// Offender: the process kernel named by a qualified path, not a `use`.
pub(crate) fn find(environment: &dyn shared::ProcessEnvironment) -> bool {
    process::resolve_on_path(std::path::Path::new("gh"), environment).is_ok()
}
