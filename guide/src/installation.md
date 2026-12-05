# Installation

You need a Rust toolchain, a C compiler and CMake. Some of disaity's dependencies build C code, so the compiler and CMake have to be there.

## Linux

Install Rust with [rustup](https://rustup.rs):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then the build tools:

```sh
sudo apt install build-essential cmake libopus-dev  # Debian, Ubuntu
sudo dnf install @development-tools cmake           # Fedora
sudo pacman -S base-devel cmake                     # Arch
```

## macOS

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

xcode-select --install       # the C compiler and linker
brew install cmake
```

## Windows

```powershell
winget install -e --id Rustlang.Rustup
winget install -e --id Kitware.CMake
```

Rust on Windows needs a linker. Pick one of the two.

**MSVC**, the one rustup uses by default:

```powershell
rustup default stable-x86_64-pc-windows-msvc

winget install --id Microsoft.VisualStudio.2022.BuildTools `
  --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

**MinGW**, the GNU one:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu

winget install -e --id BrechtSanders.WinLibs.POSIX.UCRT
```

## For music

Install [Node.js](https://nodejs.org). yt-dlp needs it for YouTube. external binaries can be downloaded throw [CLI](./cli/binaries.md).

## Creating a project

Add it through GitHub. (until it's available on crate.io)

```sh
cargo new my-bot
cd my-bot
cargo add disaity --git https://github.com/AhmedEhab-SG/disaity
```

Disaity re-exports tokio, serenity, poise, songbird and other libs, you can imports them as `disaity::tokio`, `disaity::serenity` etc.

Next, [Your First Bot](./first-bot.md).
