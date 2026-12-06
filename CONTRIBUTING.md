# Contributing

Thanks for wanting to help.

## About Me

I made this project to build Discord bots in Rust, just because I love this
language. Most of the time i would be on discord so why not learn it while doing
something i could use, and how to build a structured, scalable open source
project as much I understand. I'm in no hurry with it: I take my time, keep
learning new patterns, and try them out here.

Its started as a small bot but i wanted to share it's built-in feature with
others, Its small project, So keep it small and clear please.

## LLMs

I know many people don't write code by hand anymore, but I made this project
purely to learn. Using LLMs for autocomplete, or to understand the project's
structure and patterns, is fine. Please don't use them to generate whole
functions, structs or other large blocks of code, and the same goes for
documentation. You can always learn from them, but write it by hand.

I know I can't verify that but everything starts with a trust.

## Issues

- One bug or one request per issue.
- For a bug, say what you ran, what you expected and what happened instead. log
  it by calling `with_tracing()` and run with `LOG_LEVEL=debug`.
- For a new command or feature, explain how can others it.

## Pull requests

- Open an issue first for anything bigger than a small fix, so we agree on the
  desgin first.
- Read [Architecture](./ARCHITECTURE.md) first. It help to understand the
  layout.
- Branch from `next` and open the pull request. `main` only gets released code.
- Update `guide/src/` when you change something.

### Checks

Run checks before you push:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo doc --workspace --no-deps
```

Copy `.env.example` to `.env`, fill in `CLIENT_TOKEN`, and check what you have
changed.

### Commit messages

Short and lowercase, saying what the change does: `add seek command`,
`fix idle leave after reconnect`.

```bash
git commit -m "add seek command" -m "fix idle leave after reconnect"
```
