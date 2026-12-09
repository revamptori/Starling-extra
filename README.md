# Starling 1.8.9 (research in progress)

A proposed clean-room Rust client for Minecraft Java Edition 1.8.9 on Android. This checkout currently contains research-status documentation only; it is not a game client, does not connect to servers, and does not produce an APK. The selected Android graphics compatibility backend is GL4ES; the EGL/GLES2/FFI integration is not implemented yet. See [`GRAPHICS_BACKEND.md`](GRAPHICS_BACKEND.md) and the failure-containment/test plan in [`GL4ES_COMPATIBILITY.md`](GL4ES_COMPATIBILITY.md). A standalone capability-policy crate exists under `crates/graphics-compat`; it is not connected to a live GL backend.

## Research status

- Canonical Starling upstream and v26.3 revision: not yet verified.
- Original 1.8.9 client JAR: user-provided archive unpacked locally; SHA-256 and declaration indexes recorded. Proprietary files are Git-ignored; no method-body analysis yet.
- Rust implementation and protocol compatibility: not implemented or tested.

Research records: [`REPOSITORY_RESEARCH.md`](REPOSITORY_RESEARCH.md), [`STARLING_ARCHITECTURE.md`](STARLING_ARCHITECTURE.md), [`MINECRAFT_1.8.9_OVERVIEW.md`](MINECRAFT_1.8.9_OVERVIEW.md), and [`REVERSE_ENGINEERING_REPORT.md`](REVERSE_ENGINEERING_REPORT.md), plus [`BOOTSTRAP_BYTECODE.md`](BOOTSTRAP_BYTECODE.md). Declaration inventories are in [`CLASS_INDEX.md`](CLASS_INDEX.md) and [`METHOD_INDEX.md`](METHOD_INDEX.md); dependency summary: [`DEPENDENCY_GRAPH.md`](DEPENDENCY_GRAPH.md). The provided client artifact is kept only in the local ignored `original/` directory. Proprietary game files must not be committed.
