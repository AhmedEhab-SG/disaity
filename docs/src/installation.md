# Installation

You need a Rust toolchain, a C compiler and CMake. Some of disaity's dependencies build C code, so the compiler and CMake have to be there.

## Linux

Install Rust with [rustup](https://rustup.rs):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then the build tools:

```sh
sudo apt install build-essential cmake           # Debian, Ubuntu
sudo dnf install @development-tools cmake        # Fedora
sudo pacman -S base-devel cmake                  # Arch
```

On Debian and Ubuntu, `libopus-dev` is worth adding too. With it, the voice codec doesn't get built from source.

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

Open a new terminal after installing, so the new `PATH` is picked up.

## For music

Install [Node.js](https://nodejs.org). yt-dlp needs it for YouTube. ffmpeg and yt-dlp themselves can be downloaded by disaity CLI, see [Binaries](cli/binaries.md).

## Creating a project

I didn't add the framework on crates.io yet. Until it's published, add it through GitHub.

```sh
cargo new my-bot
cd my-bot
cargo add disaity --git https://github.com/AhmedEhab-SG/disaity
```

That's the only dependency you need. Disaity re-exports tokio, serenity, poise, songbird and other libs, so you can use them as `disaity::tokio`, `disaity::serenity` and so on.

Next, [Your First Bot](first-bot.md).
