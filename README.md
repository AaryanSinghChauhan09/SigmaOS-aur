# SigmaOS-aur

`sigma-aur` — lightweight AUR (Arch User Repository) helper for
SigmaOS, inspired by yay/paru. The interactive helper is the
`sigma-aur` shell script shipped in this repository and installed to
PATH on SigmaOS systems; the Rust crate provides the PKGBUILD model
and a thin dispatcher binary.

- **Category:** Packaging
- **Engine:** aur_helper
- **Language:** Rust + Bash

## Commands

```sh
sigma-aur search <query>    Search AUR packages
sigma-aur info <pkg>        Show package details
sigma-aur install <pkg>     Install package from AUR
sigma-aur update [pkg]      Update AUR packages
sigma-aur remove <pkg>      Remove installed AUR package
```

Exit statuses: `0` success, `1` failure, `2` usage error.

## Build & Test

```sh
cargo build
cargo test
bash -n sigma-aur
```

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [SigmaOS-yay](https://github.com/AaryanSinghChauhan09/SigmaOS-yay) - Full-featured AUR helper
- [SigmaOS-aurutils](https://github.com/AaryanSinghChauhan09/SigmaOS-aurutils) - AUR utility scripts
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) - Native package manager wrapper
- [SigmaOS-menu](https://github.com/AaryanSinghChauhan09/SigmaOS-menu) - Application launcher
