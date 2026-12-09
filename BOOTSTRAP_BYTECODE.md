# Bootstrap bytecode notes (1.8.9 client archive)

Evidence source: `net/minecraft/client/main/Main.class` from the user-provided archive. Inspected using Python `jawa` class-file parser/disassembler (installed outside the repository for analysis); instructions and constant-pool references were checked directly. This is a limited method-level analysis, not a decompilation.

## `net.minecraft.client.main.Main.main(String[])`

Bytecode/constants show the following sequence:

1. Sets system property `java.net.preferIPv4Stack` to `true`.
2. Creates a `joptsimple.OptionParser` and calls `allowsUnrecognizedOptions()`.
3. Declares launch options `demo`, `fullscreen`, `checkGlErrors`, `server`, `port` (default `25565`), `gameDir` (default `.`), `assetsDir`, `resourcePackDir`, `proxyHost`, `proxyPort` (default `8080`), `proxyUser`, `proxyPass`, `username` (default `Player`), `uuid`, `accessToken`, `version`, `width`, `height`, `userProperties` (default `{}`), `profileProperties`, `assetIndex`, and `userType` (default `legacy`). The constant pool includes `Completely ignored arguments: `, `assets/`, and `resourcepacks/`; user/profile and asset option semantics should be traced through constructor `bao` before interpreting them.
4. Constructs an obfuscated configuration object `bao` and a `ave` object with a `bao` constructor argument.
5. Registers a JVM shutdown hook named `Client Shutdown Thread`; its runnable is `Main$2`.
6. Names the current thread `Client thread`.
7. Invokes `ave.a()V`, the launch/run method. This establishes the immediate dispatch from the named launcher wrapper to obfuscated client class `ave`, but does not alone establish that class's full tick/render loop.

The shutdown hook's `Main$2.run()` invokes `ave.H()V`. `Main$1` extends `java.net.Authenticator`, stores two string values, and builds a `PasswordAuthentication` from them; the exact call site and intended proxy-auth scope need further tracing.

Additional `Main` declarations: `main([Ljava/lang/String;)V`, private static `a(Ljava/lang/String;)Z`, and a default constructor. Class-file major version 50.

## Limits

- Most arguments/configuration objects are obfuscated; mapping and method body analysis is needed before documenting their semantics.
- Shutdown hook behavior in `Main$2.run()` and option parsing/error paths have not yet been traced.
- This finding is static bytecode evidence only. No client launch or runtime observation was performed.
- Keep all extracted class files and any decompiler outputs out of Git.
