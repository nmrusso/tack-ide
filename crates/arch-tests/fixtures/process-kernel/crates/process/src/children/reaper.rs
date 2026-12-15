pub(crate) fn reap(child: &mut tokio::process::Child) -> bool {
    child.id().is_some()
}
