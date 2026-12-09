# Repository research (2026-11-24)

## Starling reference verified

The user provided the canonical URL: [starling-client/starling](https://github.com/starling-client/starling). GitHub repository metadata identifies the repository as “Starling, formerly Horizon Android,” an Android port of Horizon with Vulkan and editable touch controls; the repository metadata reports an MIT license. The repository was cloned for inspection. Its `starling` branch HEAD at inspection was `0e5bb58a44efa8e38ee067172a11e3c573829976`, dated 2026-11-22, one commit after tag `v0.9.0`.

The README says this project runs Minecraft Java Edition **26.3** through Horizon's Rust engine and requires the user's own game data. Thus the requested “v26.3” appears to refer to Minecraft 26.3, not an Android app release named v26.3. The available Starling tags include `v0.9.0`, `v0.8.0`, etc.; no Starling tag named v26.3 was found. This is not the Minecraft 1.8.9 engine and does not establish protocol-47 compatibility. See `STARLING_ARCHITECTURE.md`.

## Original client artifact provided

The user pointed to `revamptori/Starling-extra` commit `49b8f7b1a6950ce097a515662bcc700c5500773b`, path `original/client.jar.zip`. Git fetched that commit and the supplied archive was unpacked locally to `original/client-classes/`. The archive is 8.1 MiB and has SHA-256 `14f0d96d1a56fb4f5c3b2233d00699525893fe5ce3dcf181e7de59120595d298`; it contains manifest, obfuscated `.class` files, named package entries, and assets directly. Manifest main class: `net.minecraft.client.Main`. Extracted file count: 5,597. The archive and extracted files are excluded from Git (`/original/`). The user explicitly confirms the supplied file is the original Minecraft 1.8.9 client. This is recorded as user-confirmed provenance; independent official hash comparison remains pending.

No decompilation or class/method indexing has yet been performed. See `MINECRAFT_1.8.9_OVERVIEW.md`. Do not publish the supplied JAR, extracted assets, or decompiled source.

## Initial workspace state and next work

The project checkout initially had no code or build system. This turn adds research records only. Next: validate the client archive version; inspect bytecode with `javap`; create text-only class/method indexes and protocol subsystem notes; then produce a source-traced reference architecture and a clean-room implementation plan. Starling's architecture should inform Android integration only; it must not be treated as evidence of 1.8.9 gameplay/protocol implementation.
