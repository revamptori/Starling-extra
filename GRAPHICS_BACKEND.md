# Graphics backend decision: GL4ES on Android

**Decision:** Use GL4ES as the OpenGL compatibility layer for the 1.8.9 renderer on Android ARM64. Create/manage the Android EGL surface and GLES context through the Android platform layer; initialize GL4ES while that context is current; have the Rust renderer call the GL4ES OpenGL entry points via a narrow FFI boundary. This is a backend choice, not an implemented renderer.

## Why this fits the target

- The source archive is a legacy Java client whose renderer was built around desktop OpenGL/LWJGL-era APIs. GL4ES translates a useful subset of OpenGL 1.x/2.x functionality onto OpenGL ES hardware and explicitly lists Minecraft among tested applications in its README.
- Android GL4ES documentation says the app must create the GL context (typically through SDL/SDL2); GL4ES does not create the Android window/context. The Android integration must therefore own EGL lifecycle and call `initialize_gl4es()` after a compatible context becomes current, before GL calls.
- GL4ES documents an Android.mk NDK build and an option to select the GLES2 backend by default. We should select GLES2 explicitly, target Android ARM64, and keep EGL context creation outside GL4ES.
- Upstream asks projects linking GL4ES to mention it and includes a permissive MIT-style license; retain the upstream copyright/license notice if vendored or redistributed.

## Important compatibility caveat

GL4ES is not a drop-in execution of LWJGL and does not convert Java code to Rust. This project will implement its own Rust renderer and call supported GL APIs through FFI. It must not claim whole-client compatibility merely because Minecraft is listed in GL4ES's test history. Shader translation and legacy API support have limitations; determine the exact 1.8.9 API usage from bytecode/runtime traces, implement only the renderer's needed calls, and add device tests for shaders, FBOs, texture formats, blending, depth, and framebuffer reads. GL4ES README documents limitations including depth/stencil readback and incomplete GLSL conversion. Avoid unsupported behavior or provide tested engine-side alternatives.

## Integration outline

1. Android platform crate owns NativeActivity/JNI lifecycle, Android surface, EGL display/config/context/surface, and context-thread affinity. Handle surface loss/recreation and pause/resume explicitly.
2. Build GL4ES for `arm64-v8a` from a pinned upstream revision. Use its Android NDK build, enable GLES2-default configuration, and disable constructor initialization if robust explicit startup is preferred; call `initialize_gl4es()` only after EGL context activation.
3. Establish a small Rust graphics FFI wrapper for the GL calls actually required. Keep all GL calls on the thread where the context is current. Do not assume arbitrary desktop GL extensions exist.
4. Start with a capability probe and renderer conformance tests on at least Adreno and Mali devices (plus emulator if it has useful GLES support). Gate features by queried capabilities.
5. Keep GL4ES licensing notices in distribution and expose graphics diagnostics (vendor, renderer, GL version, extensions, selected workaround).

## Provenance

- Upstream repository: [ptitSeb/gl4es](https://github.com/ptitSeb/gl4es)
- Revision inspected: `8b1a3da5d2331d0f88b70be25963182d46eed857` (HEAD at inspection)
- Evidence read: upstream `README.md`, `COMPILE.md`, `Android.mk`, and `LICENSE`.
- This repository does not yet vendor or link GL4ES; there is no application/build system here to integrate it into. Pin and add the source as a submodule or reproducible source fetch when the Android crate/build is created. Do not silently pull an unpinned moving branch in release builds.
