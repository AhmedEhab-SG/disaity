# Roadmap

This is a dump file where every feature is dumped which wanted to implement or
comes to my mind. List has no particular order.

1. [ ] Publish on crates.io **(when poise and serenity next releases)**
   - [ ] write `///` docs for the public API.
2. [ ] Invite link built from the bot's permissions
   - [ ] add `Info.permissions` on top.
   - [ ] log the link at startup.
3. [ ] expose `Binaries::ffmpeg()`, and adjust `Binaries::ytdlp()`.
4. [ ] JS runtimes other than Node.js for yt-dlp and expose it's API.
5. [ ] Override registry commands fuction itself by registry command id (it only
       takes name, 'headers' rn)
   - [ ] Override subcommands in the command registry file.
6. [ ] A separate persona line for commands that break in DMs
   - [ ] Handling errors responses from framework, external libs and custom
         errors.
7. [ ] Add unit tests for whole framework
8. [ ] Make a `with_state` indecates it gets override
9. [ ] Make public api for `sqlx` to handle to types of databases cloud or local

---

This is a list of clean ups or imporvments wanted to implements

1. [ ] Move to serenity next and poise next
   - [ ] update to `reqwest` 0.13.
   - [ ] drop the `rustls`.
   - [ ] serenity's `EventHandler::dispatch` instead of the type map and poise's
         `event_handler`
   - [ ] remove `#![allow(unreachable_code)]` from commands
2. [ ] Handle user messages errors from internal
   - [ ] a public type for errors meant for users
   - [ ] switch the built-in commands' `.into()` errors to it
   - [ ] answer internal errors (sqlx, reqwest, songbird) with `guild.on_error`,
         and log them
3. [ ] Clean up some commands like `help` menu.
4. [ ] Move `VoiceUtils` into the voice mod and adj its strcuture.
5. [ ] The registry's `options` options come from the function **(this may
       removed entirely)**
6. [ ] The registry's `timeout` isn't getting read by all commands
7. [ ] `Owner.url` isn't read anywhere: should be read in `help` menu or others.
8. [ ] Make `CommandMeta::needs_of` walk throw subcommands too, so `needs` on a
       subcommand counts
9. [ ] Add a command macro as a wapper around `poise` command macro to be easily
       imported
10. [ ] Adjust `DISAITY_HONE` variable to align with root directory.
11. [ ] Find a way to clean up move subscription treat from `feature.rs` without
        breaking cyclic.
12. [ ] Add a span for serenity's gateway logs: its shard tasks run outside
        the client span, so they're hidden below `WARN`.

---
