# Reverse-engineering report — evidence log

## Status

This is an incremental report, not a claim that all requested subsystems have been reverse-engineered. It covers artifact structure and verified Android reference source only. The original client is proprietary; this repo stores only the user's supplied binary in the local ignored `original/` directory and independently produced declaration metadata.

## Artifact and static inventory

- Input: user-supplied `original/client.jar.zip`; SHA-256 recorded in `MINECRAFT_1.8.9_OVERVIEW.md`.
- The archive is the client JAR directly, with manifest, class files, and assets. User confirms it is Minecraft Java Edition 1.8.9.
- Manifest `Main-Class`: `net.minecraft.client.Main`; the archive also has `net/minecraft/client/main/Main.class` (the launcher entry point in class inventory) and Mojang signature metadata.
- Python class-file parser found 2,507 `.class` files, no parse errors, class-file major version 50. Most implementation classes have obfuscated short names; readable names remain under `net/minecraft/realms`, `net/minecraft/server`, and selected client classes.
- Generated `CLASS_INDEX.md` and `METHOD_INDEX.md` preserve class names, hierarchy, interfaces, declarations, access bits, and descriptors. `DEPENDENCY_GRAPH.md` aggregates constant-pool class references by package. Constant-pool references are potential dependencies, not call edges or evidence of execution.
- No Java runtime/JDK, `javap`, CFR, Vineflower, Recaf, ASM, runtime client, test server, or packet capture has been run. No method bodies or runtime behavior have been analyzed yet.

## Findings by subsystem (current evidence)

| Subsystem | Current evidence | Not yet verified |
|---|---|---|
| Bootstrap | Direct `Main.main` disassembly: `java.net.preferIPv4Stack=true`; jopt-simple option parsing; default port 25565; constructs `bao`, then `ave`; registers `Client Shutdown Thread`; invokes `ave.a()`. Shutdown hook calls `ave.H()` | Remaining launch option semantics, complete argument/error paths, and meaning of obfuscated `ave` methods (see `BOOTSTRAP_BYTECODE.md`) |
| Tick/render loop | No method-body evidence | Scheduling, tick rate, frame loop, threading |
| Network | Archive includes obfuscated classes, but no protocol classes identified with mappings yet | packet IDs/fields, state transitions, Netty lifecycle, encryption/compression behavior |
| Rendering | Assets exist in archive | OpenGL setup/state, renderer, chunks, shader behavior |
| World/chunks | Asset/class archive only | data structures, decoding, lighting, update rules |
| Gameplay/physics | Class declarations only | movement/collision/interaction exact behavior |
| Entities/items/UI/audio | Class declarations and resources only | runtime behavior and subsystem relationships |
| Resources | Assets included in archive | loader semantics, asset index, pack precedence and reloads |
| Android reference | Starling source README and workspace examined | detailed lifecycle/frame/input trace still needed; Starling targets 26.3, not 1.8.9 |

## Renderer backend direction

The requested Android backend is GL4ES. Source check: `ptitSeb/gl4es` at `8b1a3da5d2331d0f88b70be25963182d46eed857`; upstream README says it provides OpenGL 2.x functionality over GLES2 and lists Minecraft among tested software. Upstream Android notes require the app to create the EGL/GLES context and initialize GL4ES after context activation; source also documents GLSL/API limitations. This is an implementation decision, not a measured guarantee that the 1.8.9 renderer's complete API usage is supported. See `GRAPHICS_BACKEND.md`.

## Method

Index generation: `python3 tools/index_classfiles.py original/client-classes --out .`. The script reads class-file constant pools and declarations; it intentionally does not emit bytecode or source. The parser uses the JVM class-file format and reports parse errors separately. Re-run after preserving the input hash. The output should be compared against a mature parser before it is treated as exhaustive.

## Next required reverse-engineering steps

1. Obtain a JDK and pin Vineflower/CFR, then decompile to an ignored local directory. Verify signatures and ambiguous control flow by `javap -c -v`.
2. Acquire/derive the exact 1.8.9 obfuscation mapping (mapping artifact must match this exact JAR), then identify protocol, world, rendering, and gameplay classes.
3. Produce method-level call graphs and subsystem documents from source plus bytecode—not names or guesses.
4. Run an authorized 1.8.9 client and controlled protocol-47 server, recording packet captures and input/output cases.
5. Expand the report only when evidence is available; keep unknowns explicit.
