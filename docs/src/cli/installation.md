# Installation
**selene** is written in Rust, and the recommended installation method is through the [Cargo package manager](https://doc.rust-lang.org/cargo/).

To use Cargo, you must first install Rust. [rustup.rs](https://rustup.rs/) is a tool that makes this very easy.

Once you have Rust installed, use either command:

**If you want the most stable version of selene**
```
cargo install selene
```

**If you want the most up to date version of selene**
```
cargo install --branch main --git https://github.com/Kampfkarren/selene selene
```

### Disabling Roblox features
selene is built with Roblox specific lints by default. If you don't want these, then pass `--no-default-features` to the `cargo install` command.

### Package managers
selene is also available from the following package managers. These packages are maintained by their respective communities, so a new release may take some time to show up.

**macOS and Linux, with [Homebrew](https://formulae.brew.sh/formula/selene)**
```
brew install selene
```

**Arch Linux, from the [extra repository](https://archlinux.org/packages/extra/x86_64/selene/)**
```
sudo pacman -S selene
```

**Windows, with [Scoop](https://scoop.sh/) from the `extras` bucket**
```
scoop bucket add extras
scoop install selene
```
