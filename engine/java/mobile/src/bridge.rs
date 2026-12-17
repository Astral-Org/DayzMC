//! JNI bridge surface — how the JVM is created in-process on Android.
//!
//! Android apps cannot `exec()` downloaded binaries, so (like PojavLauncher)
//! the only viable hosting model is loading the runtime's `libjvm.so` and
//! creating the JVM through JNI inside our own native library. The trait
//! below is the contract; the P2 implementation will satisfy it through the
//! `jni` crate on `aarch64-linux-android`.

use crate::runtime::JvmSpec;

/// Opaque handle to the Android window surface (`ANativeWindow*`) the
/// renderer will draw into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceHandle(pub usize);

impl SurfaceHandle {
    pub const NONE: SurfaceHandle = SurfaceHandle(0);
}

/// Errors raised while hosting the JVM.
#[derive(Debug)]
pub enum BridgeError {
    /// `libjvm.so` missing or unloadable for the requested bundle.
    LoadRuntime(String),
    /// `JNI_CreateJavaVM` failed (bad args, OOM, unsupported ABI).
    CreateVm(String),
    /// The game process/JVM died; payload carries the last log tail.
    GameDied(String),
}

impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LoadRuntime(e) => write!(f, "failed to load JVM runtime: {e}"),
            Self::CreateVm(e) => write!(f, "failed to create JVM: {e}"),
            Self::GameDied(tail) => write!(f, "game exited: {tail}"),
        }
    }
}

impl std::error::Error for BridgeError {}

/// Host for one running JVM. Implemented in P2 over the real JNI surface;
/// the desktop launcher uses the same interface with a process-based
/// implementation for parity testing.
pub trait JniBridge {
    /// Create the JVM described by `spec` and attach `surface` for rendering.
    fn start(&mut self, spec: &JvmSpec, surface: SurfaceHandle) -> Result<(), BridgeError>;

    /// True while the game is alive.
    fn is_alive(&self) -> bool;

    /// Stop the JVM (used when the activity is destroyed or the user quits).
    fn stop(&mut self) -> Result<(), BridgeError>;

    /// Latest captured log tail (rendered by the launcher log view).
    fn log_tail(&self, max_lines: usize) -> Vec<String>;
}
