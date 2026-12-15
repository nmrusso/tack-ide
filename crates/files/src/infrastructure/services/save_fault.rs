/// A failure a test makes a save meet, at the step it names, so the failures an unprivileged
/// user meets are exercised however the tests run (the app's file system meets none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFault {
    /// Opening the file for writing is refused (a read-only file).
    OpenTarget,
    /// Creating the replacement next to the file is refused (a read-only folder).
    CreateTemp,
    /// The file is another user's (its replacement could not be given to them).
    ForeignOwner,
}
