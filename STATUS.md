# sigmaos-bootctl — Current Working & Connection Status

## Component

- **Name:** sigmaos-bootctl
- **Description:** Bootloader control and management for SigmaOS
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `boot_management`, `system_boot`
- Depends on:  SigmaOS-ab-boot
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

## Debian-Edition Readiness

SigmaOS ships two base tracks (Arch pacman / Debian trixie apt). This component's Debian-track obligations:

- [ ] Mirror `bootctl` semantics for systemd-boot entries on both tracks;
      Debian installs must register entries via `kernel-install`/sd-boot
      conventions, not pacman hooks.
- [ ] Enumerate ESP layout expected after d-i install (`/boot/efi`,
      ``/efi`, removable-media fallback) matching the Debian e2e image.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Stable`
- **Next milestone:** Add secure boot integration
- **Test evidence:** Manual testing of bootloader operations
- Declared next milestone: Add secure boot integration
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
