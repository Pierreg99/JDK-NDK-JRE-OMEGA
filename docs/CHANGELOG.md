# Changelog
## 0.1.0 — proposed Wave 01
- Original Rust bootstrap: restricted frontend, versioned bytecode verifier and interpreter, raw x86-64 emitter, CLI.
- Six integration tests authored; CI matrix configured. Actual execution evidence pending.
- No Java SE certification, object format, Android build, native execution or complete standard library.

## Wave 02 — authored
- Genuine restricted JVM classfile reader/writer and constant pool; C subset frontend and ELF64 relocatable writer.
- Five additional Rust tests; nine external differential cases wired to existing Linux CI.
- Wave 01 Linux and Windows success observed; macOS pending. Wave 02 execution unverified at authoring.
