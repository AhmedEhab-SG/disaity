# Troubleshooting

## The bot won't start

| Message                                                                 | Fix                                                                                      |
| ----------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `missing client token as an env`                                        | add it to `.env`, see [Environment](environment.md)                                      |
| `an AI feature is registered but AI_URL is not set`                     | set [`AI_URL`](core/ai.md).                                                              |
| `a subscription feature is registered but DB_PATH is not set`           | set `DB_PATH` to a folder.                                                               |
| `yt-dlp was not found: ...` or `ffmpeg was not found: ...`              | run once with `-bi`, see [Binaries](cli/binaries.md)                                     |
| `AI_URL: unknown provider ...` or `AI_URL needs a model at the end ...` | check the name and model, see [AI](core/ai.md#parts)                                     |
| an error about disallowed gateway intents                               | turn on Intents in the Developer Portal, see [`without_intents`](core/client.md#intents) |

## No logs

Call `with_tracing()` on the client and set `LOG_LEVEL=debug`. Without it the
bot prints nothing.
