# Troubleshooting

## The bot won't start

| Message                                                       | Why                                                 | Fix                                                                                   |
| ------------------------------------------------------------- | --------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `missing client token as an env`                              | `CLIENT_TOKEN` isn't set                            | add it to `.env`, and run the bot from that folder, see [Environment](environment.md) |
| `an AI feature is registered but AI_URL is not set`           | `ask` or `assist` is registered                     | set [`AI_URL`](core/ai.md), or leave those two out                                    |
| `a subscription feature is registered but DB_PATH is not set` | `free_games` is registered                          | set `DB_PATH` to a folder                                                             |
| `yt-dlp was not found: ...` or `ffmpeg was not found: ...`    | `play` is registered and the program isn't anywhere | run once with `-bi`, see [Binaries](cli/binaries.md)                                  |
| `AI_URL: unknown provider ...`                                | the part before `://` isn't a genai provider        | check the name, see [AI](core/ai.md#parts)                                        |
| `AI_URL needs a model at the end ...`                         | the URL has no model                                | add it as the last part of the path                                                   |
| an error about disallowed gateway intents                     | privileged intents are off                          | turn on Server Members Intent and Message Content Intent in the Developer Portal, or take them out with [`without_intents`](core/client.md#intents) |
| an error about an unexpected argument                         | the bot got arguments that aren't a disaity command | the command line belongs to [the disaity command](cli/commands.md)                    |

## Commands don't show up

| Problem                               | Fix                                                                                                                                                                                |
| ------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `!ping` does nothing                  | turn on Message Content Intent, and check the prefix. It's `!` unless you changed it                                                                                               |
| `/ping` isn't in the slash menu       | slash commands are registered when the bot starts, and Discord can take a while to show them. Reloading Discord helps                                                              |
| the bot answers twice                 | two bots with the same prefix in one server                                                                                                                                        |
| `assist` won't run a command          | it needs `ai_access: general` and a prefix action, and you need its permissions, see [Chat and Assist](commands/chat.md)                                                           |

## Music

| Problem                          | Fix                                                                                          |
| -------------------------------- | -------------------------------------------------------------------------------------------- |
| YouTube songs don't load         | install Node.js, yt-dlp needs it. Then update yt-dlp with `-bu`, since YouTube changes often |
| `You must be in a voice channel` | join a voice channel first, the same one as the bot                                          |
| `I'm currently muted`            | unmute the bot in the voice channel                                                          |
| the bot leaves by itself         | it leaves after 5 minutes with an empty queue or nobody else in the channel                  |

## No logs

Call `with_tracing()` on the client and set `LOG_LEVEL=debug`. Without `with_tracing()`, the bot prints nothing.
