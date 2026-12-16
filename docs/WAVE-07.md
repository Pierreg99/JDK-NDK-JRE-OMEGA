# Wave 07 — reference calls, exceptions, BSS and Android cross-link
## Verified Wave 06
Run https://github.com/Pierreg99/JDK-NDK-JRE-OMEGA/actions/runs/49445246296 at 37b4c868f0c0af1a0b29e356b6396724b517d96f. Job logs 152204595938 Windows, 152204596192 macOS ARM64, 152204596280 Linux: 24 Rust tests per host, 26 Linux differential checks/groups, six actual ARM64 cases. All jobs passed. No observed failure. JNI was invoked on Linux only; Android object headers and synthetic provenance replay verified.
## New implementation (CI pending)
- Restricted static reference arguments (Object and current owner), integer result, runtime owner assignability, reference roots in nested calls. Abstract verifier still collapses reference classes. No full class hierarchy, general assignability, or reference returns.
- Same-frame idiv and ArithmeticException catch handling, bounded exception table and abstract exceptional edge. Opaque exception handle, no cross-frame unwinding, general throw/catch or external exception classes.
- ELF x86-64 bounded BSS (SHT_NOBITS), named global targets and zero-file-size RW load segment; relocations into BSS rejected. No TLS or dynamic linker.
- AAPCS64 native C locals/parameter lowering, raw code and ELF relocatable object, defined signed arithmetic inputs only. Three native ARM64 cases on existing macOS runner.
- Android cross-link script uses preinstalled runner NDK only; real headers, selected-file hashes, clang revision, ABI shared object and dynamic JNI export checks for ARM64 and x86-64. Optional independently supplied selected-file manifests via OMEGA_NDK_PIN_DIR; absent pins explicitly NOT_RUN. No NDK download, no vendor authenticity claim, no Android device load. If NDK absent, explicit BLOCKED; if present and build fails, CI fails. The external NDK linker is a compatibility gate, not OMEGA's own shared linker.
- Two Rust tests, three Linux differential groups, three ARM64 execution cases; optional NDK cross-link gate separate from counts.
## Acceptance and future
New head CI not yet verified. Verify genuine runner inventory and pin status, Android ELF outputs, BSS actual execution, and reference/exception regressions. Independent vendor pins and Android device testing remain open. No new runner or paid service, no auto merge.
