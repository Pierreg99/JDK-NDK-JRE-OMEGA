# Architecture decision ADR-001 / Architekturentscheidung
Status: proposed, bootstrap implementation supplied; validation pending.

Goal: independently implement compiler, managed runtime and native backend without importing OpenJDK or LLVM implementation code. A host Rust compiler is a bootstrap dependency, not an OMEGA compiler replacement.

| Alternative | Independence 35 | Compatibility 30 | Safety 20 | Delivery 15 | Weighted / 5 |
|---|---:|---:|---:|---:|---:|
| Original Rust core | 5 | 2 | 4 | 4 | 3.75 |
| OpenJDK + LLVM distribution | 1 | 5 | 4 | 5 | 3.40 |
| Original C/C++ core | 5 | 2 | 2 | 3 | 3.20 |

Scores are provisional design judgments, not benchmarks. Choose original Rust core with separate Java SE compatibility track. Java SE 25 specifications: https://docs.oracle.com/en/java/javase/25/docs/specs/index.html ; Android ABI: https://developer.android.com/ndk/guides/abis . No certification claim. Compare Java arithmetic on supported inputs and eventually execute identical standard class files; measure throughput, binary size and memory with pinned environments. Native code must pass actual ABI execution before support is claimed.

## Boundaries / Grenzen
JDK parses an explicitly restricted source grammar; JRE verifies OMBC and interprets 32-bit wrapping arithmetic; NDK emits raw x86-64 leaf function bytes, not ELF/PE/Mach-O nor an Android NDK replacement. No external calls, executable memory, networking, class loading or sandbox claims. All unsupported inputs fail closed.

## Format v1
Magic ASCII OMBC, version byte 1; opcode 1 followed by little-endian i32; 2 add, 3 subtract, 4 multiply, 5 negate, 255 return. Exact one return, no trailing bytes, max depth 256 and input 32768 bytes. Source max 16384 bytes, 2048 tokens, nesting 64. Grammar: public class Name { public static int value() { return expression; } }. Decimal nonnegative i32 literals, unary minus and parentheses. No octal/hex semantics or other Java syntax.

## Delivery gate / Freigabe
No automatic merges, paid build services, native executable loading or published binaries without explicit review. CI results must be tied to commit. Native runtime, Java libraries and Android toolchain are separate later milestones.
