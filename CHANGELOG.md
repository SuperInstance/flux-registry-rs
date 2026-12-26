# Changelog

## 0.2.0

- Policy names are restricted to letters, digits, `-` and `_`; the registry's answer must carry the name asked for.
- `bytecode_hash` is verified on install and run; a policy without one is reported as not verified.
- A run that does not reach `HALT` is a fault. So are unimplemented opcodes, truncated operands, bad jumps, overflow and `POP` on an empty stack.
- Steps, stack and response size are bounded.
- `run` requires every declared input and refuses unknown ones.
- The unused `fluxvm` dependency was removed.
