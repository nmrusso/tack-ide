//! Allowed: `ExitCode` is a value, not OS I/O.
fn main() -> std::process::ExitCode {
    app_lib::run()
}
