# 📦 FLUX Registry (Rust)

![Crates.io](https://img.shields.io/crates/v/flux-registry-cli)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![License](https://img.shields.io/badge/License-MIT-yellow)

> **npm for agent policies — now in Rust.** 🦀 Install and run pre-compiled FLUX bytecode policies from the static GitHub registry.

A Rust CLI for the FLUX Registry: download, inspect, and execute pre-compiled agent policies. Same policies, same bytecode, different shell.

---

## Philosophy

Part of [Working Animal Architecture](https://github.com/SuperInstance/AI-Writings), where **γ + η = C** (genome + nurture = capability). The FLUX Registry is the **breed catalog** — pre-compiled policies that any working animal can be trained on. Install a policy like choosing a breed for a task: the right dog for the right job, the right bytecode for the right fence.

## Install

```bash
cargo install flux-registry-cli
```

Or build from source:

```bash
git clone https://github.com/SuperInstance/flux-registry-rs.git
cd flux-registry-rs
cargo build --release
# Binary at target/release/flux-registry
```

## Quick Start

```bash
# Browse available policies in the remote registry
flux-registry list --remote

# Install a policy locally
flux-registry install deadband-controller

# Run it with inputs
flux-registry run deadband-controller --input temperature=72
# → action=idle

flux-registry run deadband-controller --input temperature=80
# → action=cool

flux-registry run deadband-controller --input temperature=60
# → action=heat

# Inspect policy metadata
flux-registry info deadband-controller
```

## Commands

| Command | Description |
|---------|-------------|
| `flux-registry install <policy>` | Install a policy from the remote registry |
| `flux-registry list [--remote]` | List installed (or remote) policies |
| `flux-registry info <policy>` | Show detailed metadata, inputs, and outputs |
| `flux-registry run <policy> --input K=V [--input K2=V2]` | Execute a policy with given inputs |
| `flux-registry remove <policy>` | Remove an installed policy |
| `flux-registry update-index` | Check the registry and count its policies |

## Available Policies

| Policy | Description | Inputs | Outputs |
|--------|-------------|--------|---------|
| `deadband-controller` | Thermostat with hysteresis — AC at 75°F, heat at 65°F | `temperature` (°F) | `action`: idle / cool / heat |
| `budget-tracker` | Conservation budget enforcement — track resource depletion | `cost`, `budget` | `remaining`, `status`: ok / exceeded |
| `rate-limiter` | Token bucket rate limiting — check and consume tokens | `tokens`, `cost` | `remaining`, `allowed`: denied / allowed |
| `security-scanner` | Basic vulnerability detection — threshold-based policy check | `value`, `threshold` | `verdict`: safe / violation, `severity` |

## Policy Format

Each policy is a self-contained JSON file:

```json
{
  "name": "deadband-controller",
  "version": "0.1.0",
  "description": "Thermostat deadband controller",
  "author": "SuperInstance",
  "bytecode": "<base64-encoded FLX0 binary>",
  "source": "deadband-controller.flx",
  "bytecode_hash": "sha256...",
  "bytecode_size": 30,
  "inputs": [
    {"name": "temperature", "type": "float", "register": "R0"}
  ],
  "outputs": [
    {"name": "action", "type": "int", "register": "R1",
     "values": {"0": "idle", "1": "cool", "2": "heat"}}
  ],
  "conservation": {"max_steps": 100, "memory_budget": 256},
  "conformance": "verified on flux-vm 0.1.0, fluxvm 0.1.0, flux-js 0.1.0",
  "tags": ["iot", "thermostat", "hvac"],
  "license": "MIT"
}
```

### What `run` checks

- The bytecode must match the policy's `bytecode_hash` (SHA-256). If a policy has no hash, you are told it was not verified. The hash comes from the same place as the bytecode, so it finds damage and mix-ups, not a dishonest registry.
- Policy names are letters, digits, `-` and `_`, so a name never leads out of `~/.flux/policies/`.
- A run succeeds only if it reaches `HALT`. It stops after the policy's `max_steps` (never more than 1,000,000) and the stack holds at most 1024 values. `memory_budget` is not enforced.
- Every input the policy lists must be given.
- Range, domain, time and signature opcodes are not implemented and stop the run.

## Library

The library crate is `flux_registry_cli_lib`:

```rust
use flux_registry_cli_lib::vm::FluxMiniVm;

// PUSH_I8 7, STORE_OUTPUT R1, HALT
let result = FluxMiniVm::new(&[0x43, 7, 0x41, 1, 0x31], 100).run();
assert!(result.fault.is_none());
assert_eq!(result.registers["R1"], 7);
```

`policy` holds the manifest (`Policy::verified_bytecode`), `registry` fetches (`RegistryClient`), `store` keeps installed policies (`PolicyStore`).

## Architecture

The CLI reads JSON manifests from the registry on GitHub, keeps them in `~/.flux/policies/`, and runs their FLX0 bytecode with a small built-in stack VM.

## Testing

```bash
# Run all tests
cargo test

# Run with verbose output
cargo test -- --nocapture

# Integration tests use tempfile for isolated policy installs
cargo test --test test_cli
```

## Cross-Implementation

| Runtime | Language | Install |
|---------|----------|---------|
| [flux-registry](https://github.com/SuperInstance/flux-registry) | Python | `pip install flux-registry` |
| **flux-registry-cli** | **Rust** | `cargo install flux-registry-cli` |
| [flux-js](https://github.com/SuperInstance/flux-js) | JavaScript | `npm install flux-js` |

## Ecosystem

### FLUX Runtime
- [flux-vm](https://github.com/SuperInstance/flux-vm) — Python VM (`pip install flux-vm`)
- [flux-core](https://github.com/SuperInstance/flux-core) — Rust VM (`cargo add fluxvm`)
- [flux-js](https://github.com/SuperInstance/flux-js) — JavaScript VM (`npm install flux-js`)

### Conservation
- [conservation-enforcer](https://github.com/SuperInstance/conservation-enforcer-rs) — Conservation-law enforcement for LLM outputs
- [flux-policy-tester](https://github.com/SuperInstance/flux-policy-tester-rs) — Testing framework for policies

### Tooling
- [flux-compiler](https://github.com/SuperInstance/flux-compiler-rs) — Bytecode assembler, disassembler, validator

### Theory
- [AI-Writings](https://github.com/SuperInstance/AI-Writings) — Paradigm essays

## Version history

| Version | Released | Changes |
|---|---|---|
| 0.2.0 | see crates.io | Names are checked, hashes are verified, unfinished runs fail. See CHANGELOG.md |
| 0.1.x | see crates.io | First releases |

## License

MIT — Same bytecode, different shells. 🦀
