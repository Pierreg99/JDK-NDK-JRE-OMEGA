# CRYO OMEGA — JDK · JRE · NDK
![OMEGA platform](assets/omega.svg)

**Original toolchain research | Eigenständige Toolchain-Forschung**

[Architecture](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) · [Masterclass DE/EN](docs/MASTERCLASS-DE-EN.md) · [Changelog](docs/CHANGELOG.md) · [Agent roles](docs/AGENTS.md)

| Track | Wave 01 implementation | Not yet supported |
|---|---|---|
| JDK | Restricted Java-like source compiler | Full Java, classfiles, JAR |
| JRE | Verified OMBC stack interpreter | JVM, GC, libraries, JNI |
| NDK | Raw x86-64 code emitter | C/C++, linker, Android sysroot, object files |
| Studio | CLI | IDE/debugger/profiler |

## Quick start / Schnellstart
Requires Rust 1.85+ and Cargo. Output files must not already exist.

```sh
cargo test --locked
cargo run --locked -- compile examples/Demo.java demo.obc
cargo run --locked -- run demo.obc
cargo run --locked -- native-x86_64 demo.obc demo.bin
```

Expected result / Erwartetes Ergebnis: 42. The raw machine-code file is not an executable; do not run it directly.

**Status:** experimental, no Java SE or Android NDK compatibility or certification. Original implementation, not a fork. CI verification pending. No license selected; do not assume redistribution rights.

[Explore the roadmap](docs/ROADMAP.md) · [Open an issue](https://github.com/Pierreg99/JDK-NDK-JRE-OMEGA/issues)
