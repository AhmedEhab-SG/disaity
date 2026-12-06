# AI

Some commands talk to a model through
[genai](https://github.com/jeremychone/rust-genai):

```text
provider://[key@]host[:port][/base]/model[?fallback=..&thinking=..&tls=..]
```

Some real ones:

```sh
# local Ollama
AI_URL=ollama://localhost:11434/llama3.2

# Gemini, falling back to a cheaper model when the first is out of quota
AI_URL=gemini://YOUR_KEY@default/gemini-3.5-flash-lite?fallback=gemini-3.1-flash-lite

# Anthropic
AI_URL=anthropic://YOUR_KEY@default/claude-sonnet-5-5

# Groq, through its OpenAI-compatible API
AI_URL=openai://YOUR_KEY@api.groq.com/openai/v1/llama-3.3-70b
```

## Parts

| Part           | What it is                                                                                                                                                                                                    |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `provider`     | genai's name for it: `openai`, `anthropic`, `gemini`, `ollama`, `groq`, `deepseek`, `xai`, `mistral`, `open-router` and [more](https://docs.rs/genai). A URL can't hold `_`, so write `-` where genai has one |
| `key`          | your API key. Leave it out for Ollama, or when the provider's own variable is set, like `OPENAI_API_KEY`                                                                                                      |
| `host`         | `default` for the provider's own API, or the host of your server                                                                                                                                              |
| `port`, `base` | where the API sits on that host, like `/openai/v1`                                                                                                                                                            |
| `model`        | the last part of the path                                                                                                                                                                                     |
| `fallback`     | a model to retry with when the first one answers 429 or 503                                                                                                                                                   |
| `thinking`     | how hard the model reasons: `none`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, or a token budget like `2048`                                                                                         |
| `tls`          | `localhost` and IP addresses use `http`, everything else `https`. `tls=true` or `tls=false` overrides that                                                                                                    |

## When it connects

Only when a registered command needs AI. [Chat category](../commands/chat.md)
needs it. If one of them is registered and `AI_URL` is missing or wrong, `run()`
stops before connecting to Discord.

## Using it in your own command

`ctx.data().ai` is the connection. It's `None` unless some command needs AI, so
mark yours with `needs.ai` in its `custom_data`, see
[Command Meta](meta.md#needs).

```rust
use disaity::{
    AiAgent,
    genai::chat::{ChatMessage, ChatRequest},
    prelude::*,
};

/// a haiku about anything
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    custom_data = CommandMeta::new().needs(Needs { ai: true, ..Default::default() })
)]
async fn haiku(ctx: Context<'_>, #[rest] topic: String) -> Result<(), Error> {
    let ai = ctx.data().ai.as_ref().ok_or("AI is not set up on this bot.")?;

    let req = ChatRequest::new(vec![ChatMessage::user(format!("a haiku about {topic}"))])
        .with_system(&ctx.data().config.persona.personality.system);

    let answer = AiAgent::text(ai.chat(&req).await?);

    say!(ctx, answer);

    Ok(())
}
```

`ai.chat` handles fallback by default.
