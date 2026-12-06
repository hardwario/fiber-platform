# Fixtures of the converge test

- `config.txt.stock`: `config.txt` of the base of the ready-made image (Raspberry Pi OS Lite
  trixie arm64, `provision/image/base.env`), taken from `pi-gen` at the tag
  `2026-10-06-raspios-trixie-arm64`, `stage1/00-boot-files/files/config.txt`. The same, byte for
  byte, as the one on the boot partition of the image of 2026-10-06 and of 2026-12-05 (read from
  both, 2026-12-06).
- `config.txt.expected`: the same file after the `base` role, byte for byte: the stock file with
  `provision/boot/config-fiber.txt` between the two marks at its end.
