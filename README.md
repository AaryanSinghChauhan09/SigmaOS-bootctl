# SigmaOS-bootctl

Boot entry management for SigmaOS. Detects the installed bootloader
(systemd-boot, GRUB, or syslinux), keeps a SigmaOS-side registry of
boot entries, and can set the systemd-boot default entry.

- **Category:** System
- **Language:** Rust

## How it works

`BootctlManager` probes `/boot` and `/efi` for `EFI/systemd`,
`grub/grub.cfg`, and `syslinux.cfg` to identify the bootloader, then
loads entry state from `$XDG_STATE_HOME/sigmaos/bootctl.json`
(falling back to `/var/lib/sigmaos/bootctl.json`). Entries record a
title, kernel path, optional initrd, kernel options, and an optional
EFI stub path.

`default` writes `default <id>` + `timeout 5` into the detected
systemd-boot `loader.conf`; it is rejected for GRUB/syslinux. Note the
entry registry is SigmaOS-side state — `add`/`remove` do not rewrite
GRUB or systemd-boot entry files.

## CLI

```
sigmaos-bootctl list                          # list registered entries
sigmaos-bootctl status                        # detected bootloader + paths + count
sigmaos-bootctl add --title <t> --kernel <k> [--initrd <i>] [--options <o>] [--efi <path>]
sigmaos-bootctl remove <name>                 # remove entry by id
sigmaos-bootctl default <name>                # set default (systemd-boot only)
sigmaos-bootctl path                          # print state file path
```

Entry ids are derived from the title (lowercased, spaces → dashes).

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: Add secure boot integration
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-ab-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-ab-boot) — A/B boot slots
- [SigmaOS-boot-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-boot-manager) — boot menu/entry manager
- [SigmaOS-grub](https://github.com/AaryanSinghChauhan09/SigmaOS-grub) — GRUB integration
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — ISO build system
