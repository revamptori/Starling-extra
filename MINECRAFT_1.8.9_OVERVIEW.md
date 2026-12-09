# Minecraft Java Edition 1.8.9 client artifact record

## Artifact obtained and unpacked

The user identified a client artifact in this repository's historical GitHub commit `49b8f7b1a6950ce097a515662bcc700c5500773b`, path `original/client.jar.zip`. It was fetched with Git from that commit and unpacked using `unzip` into `original/client-classes/` (5,597 files; approximately 27 MiB unpacked). The supplied archive contains the client JAR's archive entries directly (e.g. `META-INF/MANIFEST.MF`, `.class` files, and `assets/`), rather than a nested `client.jar` entry.

- Supplied path: `original/client.jar.zip` (intentionally Git-ignored)
- SHA-256 of supplied ZIP/JAR archive: `14f0d96d1a56fb4f5c3b2233d00699525893fe5ce3dcf181e7de59120595d298`
- Manifest main class: `net.minecraft.client.Main`
- Manifest contains Mojang signature files (`META-INF/MOJANGCS.SF`, `META-INF/MOJANGCS.RSA`) and per-entry SHA-256 digests.
- Extracted class count: 5,597 files total, including nested classes; this is file count, not unique top-level class count.
- The manifest by itself does not prove the exact release version. The user confirmed this supplied `client.jar.zip` is the original Minecraft Java Edition 1.8.9 client to analyze. Artifact identity is therefore recorded as user-confirmed; the independent checksum comparison against official launcher metadata has not yet been performed.

The artifact and all extracted proprietary code/assets are excluded from Git via `.gitignore`. Do not commit, publish, or redistribute them. The artifact remains available in the working directory for local analysis.

## Initial inspection

`unzip -l` shows obfuscated top-level classes such as `ava.class`, `avb.class`, and named package entries including `net/minecraft/client/ClientBrandRetriever.class`. This is consistent with a production obfuscated client archive, not a decompiled source tree. No Java decompiler or `javap` has run; Java/JDK tools are not installed in this environment. I added a small Python class-file parser at `tools/index_classfiles.py` and generated `CLASS_INDEX.md` and `METHOD_INDEX.md`. It parsed all 2,507 `.class` files with zero parse errors, recording class-file major versions, inheritance, interfaces, fields, method names, access flags, and JVM descriptors. The class-file major version observed is 50 (Java 6 bytecode format); that does not by itself establish the runtime requirement. These indexes do not include method bodies or call graphs, so behavioral conclusions still require bytecode inspection.

## Runtime and dependency facts pending

The archive manifest identifies the main class but does not contain a complete runtime/dependency manifest. In the original launcher environment, libraries and natives are described by version metadata, not necessarily embedded in the client JAR. Exact Java runtime requirements, library coordinates, native classifiers, asset-index ID, and full package/class layout still need to be obtained from corresponding official launcher metadata or verified from a lawfully installed copy.

## Safe next inspection sequence

1. Keep this user-provided artifact local and verify `sha256sum original/client.jar.zip` before each analysis run.
2. Use `jar tf`/`unzip -l`, `javap -p -s` and `javap -c -v` for bytecode facts; preserve tool versions and archive hash with generated indexes.
3. Run a pinned Vineflower/CFR release for navigation only; compare critical signatures/control flow with `javap` bytecode.
4. Generate class and method indexes as text-only analysis artifacts. Do not check in decompiled Java or extracted assets.
5. Confirm version against official metadata or an independently verified reference checksum before asserting exact binary provenance.
