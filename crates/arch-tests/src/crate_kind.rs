/// How the gate treats a crate under `crates/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CrateKind {
    /// `shared`: no layers; held to domain purity.
    Kernel,
    /// `storage`: the infrastructure kernel (the SQLite file, migrations, backups). No layers
    /// and, being infrastructure itself, free to use `sqlx` and the filesystem. Domains may not
    /// depend on it (`domain-is-pure`).
    StorageKernel,
    /// `process`: the infrastructure kernel of child processes (PATH resolution, bounded runs,
    /// process groups). No layers and free to use `std::process` and `nix`. Domains may not
    /// depend on it (`domain-is-pure`), nor may `application` or `presentation`
    /// (`process-only-in-infrastructure`).
    ProcessKernel,
    /// `arch-tests`: not scanned.
    Tool,
    /// `test-support`: dev-only helpers for tests; not scanned.
    TestSupport,
    /// A layered module crate: every rule applies.
    Module,
    /// The Tauri composition root (`apps/desktop/src-tauri`, not under `crates/`): no layers;
    /// it builds and wires the modules and may hold their handlers. Only
    /// `composition-root-only-wires` applies.
    CompositionRoot,
}

impl CrateKind {
    /// The kind of the crate in `crates/<crate_dir_name>`.
    pub(crate) fn of(crate_dir_name: &str) -> Self {
        match crate_dir_name {
            "shared" => Self::Kernel,
            "storage" => Self::StorageKernel,
            "process" => Self::ProcessKernel,
            "arch-tests" => Self::Tool,
            "test-support" => Self::TestSupport,
            _ => Self::Module,
        }
    }
}
