# Wave 06 — stack maps, nested GC, writable ELF and Android object foundations
## Verified baseline
Run https://github.com/Pierreg99/JDK-NDK-JRE-OMEGA/actions/runs/49443259599 at 897a8a9b8152633c21f93603c6c1c4cd151c69eb: all jobs success. Actual logs 152197780497 Linux, 152197780864 macOS ARM64, 152197780870 Windows confirm 6+5+3+4+4 Rust tests (22 each), 21 Linux differential checks/groups and six actual ARM64 native outputs (42, -532768, -2147483648, 0, 4, 200000). No observed failure.
## Wave 06 scope / not yet accepted
- Compare reachable category-one StackMapTable types with abstract dataflow, constrain discarded locals at frame edges. Reference classes remain collapsed, no complete assignability or unreachable-code verification. Constructor stack maps only structurally checked. Negative mutations target malformed code, branch boundary and mismatched stackmap type.
- Trace roots from suspended caller frames and active frames at allocation safe points; existing reference field tracing preserved. Integer-only call signatures remain.
- Text, rodata and data sections mapped with RX/R/RW segments; existing relocations apply across sections. Nonempty BSS, dynamic linking and local/weak symbols still unsupported.
- Emit original ARM64/x86-64 freestanding ELF relocatable objects for Android target architectures. JNI fixed static omega.Probe.value()I exported symbol ignores JNIEnv/jclass; Linux host shared library JNI execution fixture, not Android device proof.
- Offline NDK provenance recorder/replay for three selected files (source.properties, jni.h, API libc.so); synthetic mutation fixture only. No official NDK trust pin, actual sysroot acquisition, Android shared linking or emulator/device verification. Use an independently verified NDK and compare against a trusted pinned manifest; self-recorded hashes are not vendor authenticity. No downloads.
- Two Rust integration tests and five Linux differential groups added. Existing 22 Rust, 21 Linux and 6 macOS ARM64 cases retained. No added runner. Local cargo/rustc unavailable; Wave 06 CI pending.
## Acceptance
Require exact head CI logs, all new gates and prior regressions. Real Android sysroot/link/load must be separately verified. No auto merge or paid resources. Future work: typed reference assignability, reference args, exception verification, BSS and JNI binding contracts.
