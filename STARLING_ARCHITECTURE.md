# Starling Android architecture (source-inspected)

## Provenance and revision

- Upstream: [starling-client/starling](https://github.com/starling-client/starling), default branch `starling`.
- Repository description: Android port of Horizon, with Vulkan and editable touch controls.
- License reported by GitHub repository metadata: MIT (verify notice for each reused component before reuse).
- Inspected checkout: current `starling` HEAD `0e5bb58a44efa8e38ee067172a11e3c573829976` (2026-11-22), immediately after tag `v0.9.0` (`0e5bb58a44` is one commit after tag `v0.9.0`).
- The repository README identifies its game as Minecraft Java Edition **26.3**, not 1.8.9. This is useful Android integration reference material, not an implementation of 1.8.9.
- No v26.3 release/tag was found among the Starling tags; 26.3 is the Minecraft edition version supported by this modern Horizon engine. Do not conflate it with Starling release version v26.3.

## Source-supported architecture observations

The top-level workspace is Cargo/Rust. README describes Starling as an Android port/fork of Horizon, with no JVM and no OpenGL translation layer. The Android app packages the Rust game and native Android integration. Workspace crates include `horizon-android`, `horizon-client-render`, `horizon-assets`, plus many game, client, and platform crates. Android packaging and manifest are under `packaging/android`; build instructions are in the upstream README. The app's README describes native rendering using Vulkan, on-device preparation of assets from the owner's Minecraft installation, touch control customization, account/offline flow, and the Starling data folder.

This structure indicates a mature reference for Android application lifecycle, packaging, Rust game integration, touch UX, file/resource preparation, and mobile rendering. It cannot be transplanted wholesale to a 1.8.9 engine: Horizon is a separately implemented engine targeting 26.3 with different game rules, protocol, assets, and world formats. The correct reuse boundary is architectural study and, only where license and API allow, isolated Android integration components.

## Important items requiring deeper source trace

These are not yet established by this first inspection and should not be guessed: exact lifecycle callback-to-game call graph, surface creation/recreation sequence, thread ownership and shutdown ordering, Vulkan device/swapchain ownership, resource reload details, audio backend, input event flow, and error propagation. Trace them in the pinned revision before adopting interfaces. Relevant source locations include `crates/horizon-android`, `crates/horizon-client-render`, `crates/horizon-assets`, `packaging/android`, and Android build workflows.

## Reproduction

```sh
git clone -b starling https://github.com/starling-client/starling.git
# inspected commit: 0e5bb58a44efa8e38ee067172a11e3c573829976
git checkout 0e5bb58a44efa8e38ee067172a11e3c573829976
```

Upstream README and source are the evidence for the observations above. No Starling source has been copied into this repository.
