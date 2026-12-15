/// The app's window gained (`true`) or lost (`false`) the focus: while it is not focused, the
/// session the user last looked at is notified too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetWindowFocusCommand {
    pub focused: bool,
}
