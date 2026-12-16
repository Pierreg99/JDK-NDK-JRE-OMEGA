# CRYO OMEGA — JDK · JRE · NDK
![OMEGA platform](assets/omega.svg)

**Original toolchain research | Eigenständige Toolchain-Forschung**

[Architecture](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) · [Masterclass DE/EN](docs/MASTERCLASS-DE-EN.md) · [Changelog](docs/CHANGELOG.md) · [Agent roles](docs/AGENTS.md)

| Track | Wave 02 implementation | Not yet supported |
|---|---|---|
| JDK | Restricted compiler and JVM classfile emission/import | Full Java, JAR |
| JRE | Verified OMBC interpreter and restricted JVM instruction lowering | General JVM, GC, libraries, JNI |
| NDK | C subset and ELF64 x86-64 relocatable objects | General C/C++, linker, Android sysroot |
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

**Status:** experimental, no Java SE or Android NDK compatibility or certification. Original implementation, not a fork. Wave 02 CI verification pending. No license selected; do not assume redistribution rights.

[Explore the roadmap](docs/ROADMAP.md) · [Open an issue](https://github.com/Pierreg99/JDK-NDK-JRE-OMEGA/issues)

## Wave 02 / Kompatibilitätsexperiment
```sh
cargo run --locked -- class-emit demo.obc Demo Demo.class
cargo run --locked -- class-import Demo.class imported.obc
cargo run --locked -- elf-x86_64 imported.obc demo.o
```
See [Wave 02 scope and evidence](docs/WAVE-02.md). Only Linux x86-64 ELF linking is targeted; no Android compatibility claim.

## Wave 03 / Erweiterte Laufzeit
```sh
cargo run --locked -- class-run Demo.class
cargo run --locked -- elf-entry entry.o
cargo run --locked -- elf-link entry.o demo.o demo.elf
```
The independent linker emits a restricted Linux x86-64 static ELF; only execute trusted outputs. See [Wave 03](docs/WAVE-03.md) for precise limitations and verified Wave 02 results.

## Wave 04 / Runtime and linker
See [Wave 04 scope and evidence](docs/WAVE-04.md). New commands: c-run, native-aarch64, elf-link-many. AArch64 output is raw machine code; no native execution claim. Only trusted generated ELF files should be executed.

## Wave 05 / Reference runtime and ABI
See [Wave 05 scope and actual baseline evidence](docs/WAVE-05.md). Commands: c-native-x86_64, android-target. ARM64 execution is gated on existing macOS ARM64 CI; Android compatibility is not established.

## Wave 06 / Android and verifier foundations
See [Wave 06 report](docs/WAVE-06.md). Commands: class-verify, android-object and jni-object. Android object generation is freestanding, no full NDK or Android execution claim. Offline NDK hash replay: tools/android_sysroot.py.

## Wave 07
[Scope and verification](docs/WAVE-07.md): reference arguments, arithmetic catches, BSS, c-native-aarch64 and c-raw-aarch64, optional preinstalled Android NDK link gate. Android device support unverified.
