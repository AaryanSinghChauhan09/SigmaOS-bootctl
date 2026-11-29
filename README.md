# SigmaOS-bootctl

Bootloader control and management for SigmaOS.

## Purpose

Provides tools for managing the bootloader on SigmaOS systems. Inspired by Arch Linux's bootctl and systemd-boot integration, this component offers:

- Boot entry management
- Kernel image management
- Bootloader configuration
- Secure boot integration
- Boot entry enumeration
- Default entry selection

## Features

- **List**: Show all boot entries
- **Status**: Show bootloader status
- **Add**: Add new boot entry
- **Remove**: Remove boot entry
- **Default**: Set default boot entry
- **Reboot**: Reboot into specific entry
- **Update**: Update bootloader configuration

## Usage

```bash
# List all boot entries
sigmaos-bootctl list

# Show bootloader status
sigmaos-bootctl status

# Add new boot entry
sigmaos-bootctl add --title "SigmaOS" --kernel /boot/vmlinuz-linux --initrd /boot/initramfs-linux.img

# Remove boot entry
sigmaos-bootctl remove sigmaos-old

# Set default entry
sigmaos-bootctl default sigmaos

# Reboot into specific entry
sigmaos-bootctl reboot sigmaos

# Update bootloader
sigmaos-bootctl update

# Show current kernel command line
sigmaos-bootctl kernel-args
```

## Supported Bootloaders

- systemd-boot (UEFI)
- GRUB (BIOS/UEFI)
- Syslinux (BIOS)

## See Also

- [SigmaOS-ab-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-ab-boot) — A/B boot management
- [SigmaOS-sigma-bootloader](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-bootloader) — SigmaOS bootloader
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — ISO build system
