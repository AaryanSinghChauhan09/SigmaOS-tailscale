# SigmaOS-tailscale

> SigmaOS Tailscale CLI — thin front-end over the `SigmaOS-tailscale` library

Manages Tailscale mesh connectivity for SigmaOS: auth-key login, hostname,
up/down state, and status.

## Details

- **Kind:** binary + library (`SigmaOS-tailscale`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml` (`status: consolidated`)
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-tailscale <status|version> [--auth-key KEY] [--hostname NAME]
sigmaos-tailscale down / up
sigmaos-tailscale --help
```

Credentials come from flags/env — never hardcode keys in configs or logs.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-wireguard](https://github.com/AaryanSinghChauhan09/SigmaOS-wireguard)
- [SigmaOS-openvpn](https://github.com/AaryanSinghChauhan09/SigmaOS-openvpn)
