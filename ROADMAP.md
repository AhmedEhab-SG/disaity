# Roadmap

This is a dump file where every feature is dumped which wanted to implement or
comes to my mind. List has no particular order.

1. [ ] Publish on crates.io, once poise and serenity ship their next releases
   - [ ] write `///` docs for the public API, so docs.rs isn't bare signatures: `Client`, `DataBuilder`, `Handler`, `Feature`, `CommandMeta`, the reply macros
2. [ ] Invite link built from the bot's permissions (`commands/src/other/help.rs:177`)
   - [ ] OR together `required_bot_permissions` of every registered command and subcommand
   - [ ] add `Info.permissions` on top, as extras
   - [ ] log the link at startup, and show it in the `help` menu
3. [ ] `Binaries::ffmpeg()`, like `Binaries::ytdlp()`. A command can mark `Bin::Ffmpeg` but can't read its path (`cli/src/binaries/mod.rs:69`)
4. [ ] JS runtimes other than Node.js for yt-dlp and expose it as an public API
5. [ ] Let a bot take command line flags of its own, next to the disaity CLI. `Interface::run_once` parses every argument.
6. [ ] Override subcommands in the command registry file, not just top-level commands
7. [ ] A separate persona line for commands that break in DMs. `guild.on_error` is used there too
8. [ ] Work out gateway intents from what's registered, as a field on `Needs`
9. [ ] Add unit tests for whole framework

---

This is a list of clean ups or imporvments wanted to implements

1. [ ] Move to serenity next and poise next
   - [ ] reqwest 0.13, swap the two `reqwest` entries (`Cargo.toml:43`)
   - [ ] drop the `rustls` dep (`Cargo.oml:56`) and the ring provider workaround (`core/src/client/mod.rs:93`)
   - [ ] serenity's `EventHandler::dispatch` instead of the type map and poise's `event_handler` and `setup` (`core/src/client/event.rs:1`)
   - [ ] remove `#![allow(unreachable_code)]` from commands
   - [ ] update the guide and ARCHITECTURE.md where they describe events and setup
2. [ ] Tell user messages apart from internal errors (`core/src/errors.rs:16`)
   - [ ] a public type for errors meant for users
   - [ ] switch the built-in commands' `.into()` errors to it
   - [ ] answer internal errors (sqlx, reqwest, songbird) with `guild.on_error`, and log them
3. [ ] Clean up the `help` menu (`commands/src/other/help.rs:176`)
4. [ ] Move `VoiceUtils` into the voice mod and adj its strcuture (`core/src/utils/voice.rs:17`)
5. [ ] The registry's `options` options come from the function **(this may removed entirely)**
6. [ ] The registry's `timeout` isn't getting read by all commands
7. [ ] `Owner.url` isn't read anywhere: it in the `help` menu.
8. [ ] Make `CommandMeta::needs_of` walk subcommands too, so `needs` on a subcommand counts
   - [ ] then drop the "only top-level commands count" rule from ARCHITECTURE.md and the guide
9. [ ] Add a command macro as a wapper around `poise` command macro to be easily imported

---
