# 200-phase master roadmap / Master-Roadmap

A = authored (verification or completion may still be pending); P = planned. No phase is accepted merely because a file exists. Dependency path: governance → frontend → IR → runtime → native backend → object formats → Android → conformance → release. Each wave is limited to one coherent vertical slice and bounded CI. Stop on failed or unavailable checks; no auto merge.

## 1. Governance
- 001 [A] baseline inventory — evidence: bootstrap source or documentation; acceptance pending
- 002 [A] ADR — evidence: bootstrap source or documentation; acceptance pending
- 003 [A] version contract — evidence: bootstrap source or documentation; acceptance pending
- 004 [P] license review — evidence: not implemented
- 005 [P] threat model — evidence: not implemented
- 006 [P] coding standards — evidence: not implemented
- 007 [P] dependency policy — evidence: not implemented
- 008 [A] budget gates — evidence: bootstrap source or documentation; acceptance pending
- 009 [A] acceptance registry — evidence: bootstrap source or documentation; acceptance pending
- 010 [P] release governance — evidence: not implemented

## 2. Frontend
- 011 [A] bounded lexer — evidence: bootstrap source or documentation; acceptance pending
- 012 [A] expression parser — evidence: bootstrap source or documentation; acceptance pending
- 013 [A] source limits — evidence: bootstrap source or documentation; acceptance pending
- 014 [P] diagnostics spans — evidence: not implemented
- 015 [P] Java identifiers — evidence: not implemented
- 016 [P] literal semantics — evidence: not implemented
- 017 [P] statements — evidence: not implemented
- 018 [P] declarations — evidence: not implemented
- 019 [P] packages — evidence: not implemented
- 020 [P] error recovery — evidence: not implemented

## 3. Type system
- 021 [A] int arithmetic — evidence: bootstrap source or documentation; acceptance pending
- 022 [P] primitive types — evidence: not implemented
- 023 [A] reference types — evidence: Wave 05 restricted foundation authored; acceptance pending
- 024 [P] overload resolution — evidence: not implemented
- 025 [P] generics — evidence: not implemented
- 026 [P] annotations — evidence: not implemented
- 027 [P] type inference — evidence: not implemented
- 028 [P] access checking — evidence: not implemented
- 029 [A] flow analysis — evidence: Wave 05 restricted foundation authored; acceptance pending
- 030 [P] type conformance — evidence: not implemented

## 4. Compiler IR
- 031 [A] OMBC v1 format — evidence: bootstrap source or documentation; acceptance pending
- 032 [P] IR versioning — evidence: not implemented
- 033 [A] control flow graph — evidence: Wave 03 restricted work authored; acceptance pending
- 034 [P] SSA — evidence: not implemented
- 035 [P] constant folding — evidence: not implemented
- 036 [P] dead code elimination — evidence: not implemented
- 037 [P] inlining — evidence: not implemented
- 038 [P] escape analysis — evidence: not implemented
- 039 [P] optimization checks — evidence: not implemented
- 040 [P] IR visualizer — evidence: not implemented

## 5. Classfile
- 041 [A] constant pool — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 042 [A] class header — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 043 [A] field table — evidence: Wave 04 restricted foundation authored; acceptance pending
- 044 [A] method table — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 045 [A] Code attributes — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 046 [A] StackMapTable — evidence: Wave 04 restricted foundation authored; acceptance pending
- 047 [P] annotations — evidence: not implemented
- 048 [P] module attributes — evidence: not implemented
- 049 [A] classfile emission — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 050 [P] javap differential — evidence: not implemented

## 6. Runtime
- 051 [A] bytecode verifier — evidence: bootstrap source or documentation; acceptance pending
- 052 [A] stack interpreter — evidence: bootstrap source or documentation; acceptance pending
- 053 [A] wrapping arithmetic — evidence: bootstrap source or documentation; acceptance pending
- 054 [P] class loader — evidence: not implemented
- 055 [A] method dispatch — evidence: Wave 03 restricted work authored; acceptance pending
- 056 [A] exceptions — evidence: Wave 07 restricted foundation authored; acceptance pending
- 057 [A] objects — evidence: Wave 03 restricted work authored; acceptance pending
- 058 [P] arrays — evidence: not implemented
- 059 [P] reflection — evidence: not implemented
- 060 [P] runtime conformance — evidence: not implemented

## 7. Memory
- 061 [A] heap allocator — evidence: Wave 03 restricted work authored; acceptance pending
- 062 [A] object layout — evidence: Wave 04 restricted foundation authored; acceptance pending
- 063 [A] roots — evidence: Wave 04 restricted foundation authored; acceptance pending
- 064 [A] mark sweep — evidence: Wave 04 restricted foundation authored; acceptance pending
- 065 [P] generational GC — evidence: not implemented
- 066 [P] barriers — evidence: not implemented
- 067 [P] weak references — evidence: not implemented
- 068 [P] memory model — evidence: not implemented
- 069 [P] allocation stress — evidence: not implemented
- 070 [P] GC profiling — evidence: not implemented

## 8. Concurrency
- 071 [P] thread model — evidence: not implemented
- 072 [P] monitors — evidence: not implemented
- 073 [P] atomics — evidence: not implemented
- 074 [P] volatile — evidence: not implemented
- 075 [P] interrupts — evidence: not implemented
- 076 [P] thread pools — evidence: not implemented
- 077 [P] virtual-thread research — evidence: not implemented
- 078 [P] scheduler — evidence: not implemented
- 079 [P] race testing — evidence: not implemented
- 080 [P] deadlock diagnostics — evidence: not implemented

## 9. Class library
- 081 [P] java.lang — evidence: not implemented
- 082 [P] java.util — evidence: not implemented
- 083 [P] java.io — evidence: not implemented
- 084 [P] java.nio — evidence: not implemented
- 085 [P] java.time — evidence: not implemented
- 086 [P] java.math — evidence: not implemented
- 087 [P] java.net — evidence: not implemented
- 088 [P] collections conformance — evidence: not implemented
- 089 [P] security providers — evidence: not implemented
- 090 [P] library compatibility — evidence: not implemented

## 10. Native frontend
- 091 [A] C lexer — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 092 [A] C parser — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 093 [A] C type system — evidence: Wave 04 restricted foundation authored; acceptance pending
- 094 [A] C IR lowering — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 095 [P] C preprocessor — evidence: not implemented
- 096 [P] C++ parser research — evidence: not implemented
- 097 [P] C++ ABI research — evidence: not implemented
- 098 [P] headers — evidence: not implemented
- 099 [P] diagnostics — evidence: not implemented
- 100 [A] native conformance — evidence: Wave 02 restricted implementation or test authored; acceptance pending

## 11. Native backend
- 101 [A] x86-64 raw emitter — evidence: bootstrap source or documentation; acceptance pending
- 102 [A] machine-code fixtures — evidence: bootstrap source or documentation; acceptance pending
- 103 [A] x86-64 execution harness — evidence: Wave 02 CI run 49441426998 verifies restricted host build/smoke or native execution
- 104 [P] register allocation — evidence: not implemented
- 105 [A] AArch64 — evidence: Wave 04 restricted foundation authored; acceptance pending
- 106 [P] ARMv7 — evidence: not implemented
- 107 [P] x86 — evidence: not implemented
- 108 [P] RISC-V — evidence: not implemented
- 109 [A] relocations — evidence: Wave 03 restricted work authored; acceptance pending
- 110 [A] ABI differential — evidence: Wave 02 restricted implementation or test authored; acceptance pending

## 12. Object tools
- 111 [A] ELF writer — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 112 [P] PE/COFF writer — evidence: not implemented
- 113 [P] Mach-O writer — evidence: not implemented
- 114 [P] archive writer — evidence: not implemented
- 115 [A] symbol tables — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 116 [P] assembler — evidence: not implemented
- 117 [A] linker — evidence: Wave 03 restricted work authored; acceptance pending
- 118 [P] debug metadata — evidence: not implemented
- 119 [A] loader research — evidence: Wave 06 restricted foundation authored; acceptance pending
- 120 [A] object conformance — evidence: Wave 03 restricted work authored; acceptance pending

## 13. Android
- 121 [A] ABI inventory — evidence: Wave 05 restricted foundation authored; acceptance pending
- 122 [A] API-level matrix — evidence: Wave 05 restricted foundation authored; acceptance pending
- 123 [A] sysroot provenance — evidence: Wave 06 restricted foundation authored; acceptance pending
- 124 [A] Bionic linkage — evidence: Wave 07 restricted foundation authored; acceptance pending
- 125 [A] JNI bridge — evidence: Wave 06 restricted foundation authored; acceptance pending
- 126 [A] shared libraries — evidence: Wave 06 restricted foundation authored; acceptance pending
- 127 [P] Gradle integration — evidence: not implemented
- 128 [P] APK sample — evidence: not implemented
- 129 [P] emulator testing — evidence: not implemented
- 130 [P] device testing — evidence: not implemented

## 14. JDK tooling
- 131 [A] CLI — evidence: bootstrap source or documentation; acceptance pending
- 132 [P] jar tooling — evidence: not implemented
- 133 [P] javap equivalent — evidence: not implemented
- 134 [P] jlink equivalent — evidence: not implemented
- 135 [P] jmod equivalent — evidence: not implemented
- 136 [P] javadoc equivalent — evidence: not implemented
- 137 [P] debugger — evidence: not implemented
- 138 [P] profiler — evidence: not implemented
- 139 [P] package manager — evidence: not implemented
- 140 [P] tool conformance — evidence: not implemented

## 15. Security
- 141 [A] malformed bytecode checks — evidence: bootstrap source or documentation; acceptance pending
- 142 [A] stack bound — evidence: bootstrap source or documentation; acceptance pending
- 143 [A] source bound — evidence: bootstrap source or documentation; acceptance pending
- 144 [P] fuzz harness — evidence: not implemented
- 145 [P] coverage — evidence: not implemented
- 146 [P] process sandbox — evidence: not implemented
- 147 [P] capability policy — evidence: not implemented
- 148 [P] security audit — evidence: not implemented
- 149 [P] vulnerability response — evidence: not implemented
- 150 [A] negative integration — evidence: Wave 03 restricted work authored; acceptance pending

## 16. Platform
- 151 [A] Linux build — evidence: Wave 02 CI run 49441426998 verifies restricted host build/smoke or native execution
- 152 [A] Windows build — evidence: Wave 02 CI run 49441426998 verifies restricted host build/smoke or native execution
- 153 [A] macOS build — evidence: Wave 02 CI run 49441426998 verifies restricted host build/smoke or native execution
- 154 [P] Android build — evidence: not implemented
- 155 [A] ARM64 hosts — evidence: Wave 02 CI run 49441426998 verifies restricted host build/smoke or native execution
- 156 [P] cross compilation — evidence: not implemented
- 157 [P] installer — evidence: not implemented
- 158 [P] portable distribution — evidence: not implemented
- 159 [A] platform smoke — evidence: Wave 02 CI run 49441426998 verifies restricted host build/smoke or native execution
- 160 [P] platform certification gate — evidence: not implemented

## 17. Studio
- 161 [P] design system — evidence: not implemented
- 162 [P] editor — evidence: not implemented
- 163 [P] syntax highlighting — evidence: not implemented
- 164 [P] build panel — evidence: not implemented
- 165 [P] IR explorer — evidence: not implemented
- 166 [P] debug UI — evidence: not implemented
- 167 [P] heap visualization — evidence: not implemented
- 168 [P] native inspector — evidence: not implemented
- 169 [P] project templates — evidence: not implemented
- 170 [P] accessibility — evidence: not implemented

## 18. Quality
- 171 [A] arithmetic tests — evidence: bootstrap source or documentation; acceptance pending
- 172 [A] deterministic emission — evidence: bootstrap source or documentation; acceptance pending
- 173 [A] CI matrix — evidence: bootstrap source or documentation; acceptance pending
- 174 [A] locked dependencies — evidence: bootstrap source or documentation; acceptance pending
- 175 [A] differential Java tests — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 176 [A] native execution tests — evidence: Wave 02 restricted implementation or test authored; acceptance pending
- 177 [P] benchmark suite — evidence: not implemented
- 178 [P] regression dashboards — evidence: not implemented
- 179 [P] reproducibility — evidence: not implemented
- 180 [P] independent review — evidence: not implemented

## 19. Federation
- 181 [P] SDK contracts — evidence: not implemented
- 182 [P] REST interface — evidence: not implemented
- 183 [P] MCP interface — evidence: not implemented
- 184 [P] CryoPG integration — evidence: not implemented
- 185 [P] package format — evidence: not implemented
- 186 [P] signing contract — evidence: not implemented
- 187 [P] developer platform bridge — evidence: not implemented
- 188 [P] plugin API — evidence: not implemented
- 189 [P] offline mode — evidence: not implemented
- 190 [A] compatibility matrix — evidence: Wave 05 restricted foundation authored; acceptance pending

## 20. Release
- 191 [A] DE/EN masterclass — evidence: bootstrap source or documentation; acceptance pending
- 192 [A] SVG identity — evidence: bootstrap source or documentation; acceptance pending
- 193 [A] roadmap — evidence: bootstrap source or documentation; acceptance pending
- 194 [P] SBOM — evidence: not implemented
- 195 [P] provenance — evidence: not implemented
- 196 [P] release signatures — evidence: not implemented
- 197 [P] documentation completeness — evidence: not implemented
- 198 [P] migration guide — evidence: not implemented
- 199 [P] release candidate — evidence: not implemented
- 200 [P] compatibility acceptance — evidence: not implemented
