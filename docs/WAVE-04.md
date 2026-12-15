# Wave 04 — bounded runtime and backend expansion
## Verified baseline
Run https://github.com/Pierreg99/JDK-NDK-JRE-OMEGA/actions/runs/49441874551 at cd8b76f958a099a1d3b989a27d8bff52a8051a34: success. Job logs 152193096234 (Linux), 152193096859 (Windows), 152193096924 (macOS) each confirm 6+5+3 Rust tests, zero failures. Linux logs show 15 differential checks including actual independent ELF execution. No observed failure to fix.
## Authored scope (not accepted until new CI)
- Same-class default-initialized int instance fields, trivial Object-only constructor, bounded layout. No reference fields, inheritance, static fields, virtual dispatch.
- Nonmoving integer-field heap, explicit root sweep at top-level allocation safe points; nested calls never collect, allocation limit remains. No tracing of reference fields, generational GC or concurrent collection.
- StackMapTable structural parsing, bounded local/stack counts, reference CP and frame boundary checks. Not full dataflow/type-state verification; uninitialized offsets checked for new opcode only.
- Runtime C integer parameter and named v_ locals, separate interpreter IR with checked arithmetic; no native C lowering yet.
- Text-only ELF64 multi-object linker, named global symbol resolution, PC32/PLT32 relocations, 2–16 objects, duplicate/unresolved/overlapping relocations rejected. No data sections, local or weak symbols, archives or dynamic linking. Only trusted code should be executed.
- AArch64 original raw leaf emitter for OMBC integer operations, AAPCS64 stack alignment. Byte fixture only; native execution not yet verified.
- Four Rust tests, three Linux differential groups. All 14+15 prior cases preserved. No extra runners or paid services. Actual Wave 04 CI pending.
## Next acceptance
Run new CI, fix first causal error, add AArch64 native execution on existing ARM64 host, develop verifier dataflow and reference-aware GC, native C lowering and broader ELF sections/relocations. No merge without review.
