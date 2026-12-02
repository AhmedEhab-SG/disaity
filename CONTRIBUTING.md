# Contributing to Disaity

Thanks for wanting to help. It's a small project, so keep issues and pull requests small, and about one thing each.

## LLMs

Use them if you like, but you make the decisions, not the model. Don't open a pull request with code you can't explain line by line.

## Issues

- One bug or one request per issue.
- For a bug, say what you ran, what you expected and what happened instead. Logs help a lot: call `with_tracing()` and run with `LOG_LEVEL=debug`.
- For a new command or feature, say how your bot would use it.

## Pull requests

- Open an issue first for anything bigger than a small fix, so we agree on the design before you write the code.
- Read [ARCHITECTURE.md](ARCHITECTURE.md) before changing `disaity-core`. It has the rules the code depends on.
- Branch from `next` and open the pull request against it. `main` only gets released code.
- Update `docs/src/` when you change something a bot author can see.

### Building

You need a C compiler and CMake. On Debian or Ubuntu, CI also installs `libopus-dev`:

```sh
sudo apt install build-essential cmake libopus-dev
```

CI runs these with warnings as errors, so run them before you push:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo doc --workspace --no-deps
```

To try a change on Discord, copy `.env.example` to `.env`, fill in `CLIENT_TOKEN`, and run an example:

```sh
cargo run --example default -- -bi    # once, downloads ffmpeg and yt-dlp into bin/
cargo run --example default
```

`cargo run` keeps `bin/` at the workspace root, so every example shares it and you only download once.

To preview the docs, install [mdBook](https://rust-lang.github.io/mdBook/) and run `mdbook serve docs`.

### Adding a built-in command

A command lives in four places:

1. a variant in `CommandId`, in `crates/config/src/commands.rs`
2. an entry in `crates/config/default/commands.json`, keyed by the same name in snake_case
3. the function, in its category's folder under `crates/commands/src/`
4. an arm in `Commands::ctor`, in `crates/commands/src/lib.rs`

The function's name has to match the id, see [ARCHITECTURE.md](ARCHITECTURE.md#rules-the-compiler-wont-check). Then add the command to the table in `docs/src/commands/built-in.md`.

### Commit messages

Short and lowercase, saying what the change does: `add seek command`, `fix idle leave after reconnect`.
