# GL4ES compatibility and graphics failure containment

## Goal and non-claim

The renderer must fail closed (a clear diagnostic, not a crash or corrupted frame) when the device/backend cannot meet its requirements. This plan reduces graphics failures but does **not** yet establish that the Minecraft 1.8.9 renderer works: this checkout currently has no renderer, no Android EGL integration, no GL4ES build, and no persistent client artifact available for call-site scanning. Do not claim device compatibility until the gates and device tests below pass.

## Compatibility boundary

The planned stack is: Android surface → EGL context (GLES 2.0 baseline) → explicitly initialized GL4ES → Rust graphics wrapper → game renderer. One render thread owns the EGL context and all GL calls. Game/network/asset workers communicate with it through CPU-side queues; they never call GL.

The renderer is not a Java/LWJGL binary running through a compatibility trick. It is a native Rust renderer. GL4ES provides a GL-shaped compatibility API and translates supported calls to GLES. Consequently the renderer must use only a verified API subset, and Java source or general Minecraft/GL4ES compatibility claims are not enough.

## Required gates before gameplay

1. **Surface/context:** create EGL display/config/window surface/context for GLES 2.0, check every return value, make current, and verify context remains current. On `EGL_CONTEXT_LOST`, abandon stale handles and recreate all GPU resources from CPU-side canonical data.
2. **GL4ES initialization:** pin the source revision and build configuration; call `initialize_gl4es()` exactly once per loaded library after making the GLES context current and before any translated GL entry point. Avoid constructor-time GL4ES initialization for deterministic ordering. Never issue GL calls after context destruction.
3. **Capability snapshot:** query and persist GL vendor/renderer/version, GL4ES version/identity if exposed, extension set, limits (`GL_MAX_TEXTURE_SIZE`, texture units, vertex attributes, renderbuffer size), and EGL config properties. Check `glGetError` at initialization checkpoints in debug builds.
4. **Feature negotiation:** require only the baseline tested path; disable optional rendering features when their capability is absent. Do not infer support merely from extension-string substring matching; parse token boundaries and validate actual calls.
5. **Shader handling:** compile/link each program at resource load. Capture complete info logs. Reject the shader and use a tested fallback material/pass rather than continuing with an invalid program. Avoid desktop-only GLSL features unless the translator test suite proves them.
6. **Framebuffer:** check `glCheckFramebufferStatus` after every FBO construction/reconfiguration. Use a direct-to-default-framebuffer fallback for optional post-processing. Never assume multiple color attachments, depth readback, or stencil readback.
7. **Textures:** validate dimensions, power-of-two/NPOT behavior, formats, mip levels, filtering and wrap modes. For unsupported NPOT repeat, pad/resample in CPU resource preparation or use clamp with corrected UVs. Handle upload/allocation failure explicitly.
8. **Render state:** establish a complete known state at pass boundaries (program, buffers, textures, blend/depth/cull/scissor, viewport, masks); do not depend on implicit desktop GL defaults. Keep GL errors associated with pass labels in debug diagnostics.
9. **Resource lifetime:** make GPU resources generation-tagged to the EGL context. On recreation, discard names from the old generation and re-upload from retained CPU assets. Delete only on the owning current context.
10. **Operational fallback:** on repeated context/device failure, stop rendering and show a native diagnostic screen including backend identity and failure stage. Avoid endless retry loops, panic across JNI, or a blank screen.

## Planned rendering baseline and caution list

Build an explicit, measured API allowlist from the actual 1.8.9 call sites before choosing renderer APIs. GL4ES upstream reports broad GL 1.x/2.x compatibility, but also documents limitations such as crude shader conversion, no multiple color attachments, no depth/stencil readback, and restricted NPOT repeat without native NPOT support. These behaviors must be treated as unavailable by default until proven on target hardware.

Initial conservative choices for the Rust renderer (pending tests): GLES2-compatible shaders, single-color-attachment FBOs only, no GPU readback in frame-critical paths, no GL feedback/select, no 3D/rectangle texture dependence, no unsupported desktop extensions, and no reliance on fixed-function semantics unless required and tested. Any deviation needs a regression test and tested fallback.

## Required test stages

### Host-side unit tests (no GPU)

- Capability parser token boundaries and version parsing.
- Feature negotiation: mandatory baseline failure rejects startup; optional feature absence selects fallback.
- Resource/context generation invalidation and recreation state machine.
- Shader/FBO failure routing and diagnostics (mock GL boundary).

### GL4ES smoke suite

Build exact pinned GL4ES for Android `arm64-v8a`, GLES2 default, using reproducible NDK/CMake or upstream Android.mk. On an EGL surface test: context creation; GL4ES explicit init; clear/viewport/scissor; VBO draw; 2D texture upload/sampling; alpha blend; depth test; shader compile/link; single-attachment color/depth FBO; resize; pause/resume; surface/context loss and resource recreation. Check framebuffer completeness and `glGetError` after each labelled operation. Capture screenshots and compare expected pixel regions with tolerances appropriate to GPU variation.

### Device matrix

At minimum test one Adreno and one Mali ARM64 Android device on Android 11+, plus an emulator where its GL stack is representative. Record OS, GPU/driver, GL strings, GL4ES commit/build flags, test results, and screenshots. A failure on one GPU must disable or route around the unsupported feature; do not claim universal support based on one device.

### Full renderer test (later)

Render a small deterministic fixture through the actual game renderer: opaque blocks, cutout foliage, translucent water/glass, atlas animation, sky/fog, entity model, particles, HUD/text and resize. Then compare captures against approved references and inspect GL diagnostics. Only after these pass can GL4ES be called integrated.

## Current implementation status

- Backend decision and evidence: documented in `GRAPHICS_BACKEND.md`.
- Compatibility rules/fallback plan: documented here.
- Pure Rust capability policy and five unit tests: `crates/graphics-compat/` (parser, baseline GLES2/GL4ES gates, whole-token extension match, optional features default-off). This is not wired to live GL queries yet; `cargo test` could not run here because Rust tooling is unavailable.
- EGL creation, GL4ES ARM64 build, Rust GL FFI, live capability gates, render tests, and device validation: **not implemented**.
- Current turn validation: documentation/code state only; no Android hardware or GL runtime available.
