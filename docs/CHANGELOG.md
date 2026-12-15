# Changelog
## 0.1.0 — proposed Wave 01
- Original Rust bootstrap: restricted frontend, versioned bytecode verifier and interpreter, raw x86-64 emitter, CLI.
- Six integration tests authored; CI matrix configured. Actual execution evidence pending.
- No Java SE certification, object format, Android build, native execution or complete standard library.

## Wave 02 — authored
- Genuine restricted JVM classfile reader/writer and constant pool; C subset frontend and ELF64 relocatable writer.
- Five additional Rust tests; nine external differential cases wired to existing Linux CI.
- Wave 01 Linux and Windows success observed; macOS pending. Wave 02 execution unverified at authoring.

## Wave 03 — authored
- Wave 02 verified: 11 Rust tests on Linux/Windows/macOS and nine Linux differential cases.
- Direct bounded JVM interpreter with locals, branches, static calls and restricted Object handles; C local constants; PC32 relocation and independent canonical ELF linker.
- Three new Rust tests and six Linux differential checks authored; execution pending.

## Wave 04 — authored
- Wave 03 verified on all three platforms (14 Rust tests each; 15 Linux differential checks).
- Integer instance fields, bounded heap and root sweep, structural StackMapTable validation, runtime C locals, multi-object ELF linker and raw AArch64 emitter.
- Four Rust tests and three Linux differential groups added; pending execution.

## Wave 05 — authored
- Wave 04 verified on three hosts, 18 Rust tests per host and 18 Linux differential groups.
- JVM dataflow foundation, reference fields, tracing GC, x86-64 C native locals, ELF rodata and absolute relocations, Android ABI policy and existing macOS ARM64 native execution gate.
- Four Rust tests, three Linux differential groups, six ARM64 native cases added; verification pending.

## Wave 06 — authored
- Wave 05 verified including actual ARM64 execution.
- Reachable category-one stackmap consistency, nested caller roots, writable ELF, Android relocatable objects, fixed JNI export and offline sysroot hash replay.
- Two Rust tests and five Linux differential groups authored, pending CI.

## Wave 07 — authored
- Wave 06 regression verified on all three hosts.
- Restricted JVM reference calls and arithmetic catches, BSS, AArch64 C native locals, preinstalled Android NDK cross-link and JNI contract gate. New tests pending.
