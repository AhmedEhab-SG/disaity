# Bot Info

`Info` holds what's about the bot rather than its character: its prefix, its
owner, and the signature in the `help` menu.

```rust
use disaity::prelude::*;

let info = Info::new().with_prefix("?");
```

Pass it with `ConfigBuilder::with_info`, see [Data and Config](../core/data.md).

| Key         | Default                                       | What it does                                                                         |
| ----------- | --------------------------------------------- | ------------------------------------------------------------------------------------ |
| `prefix`    | `!`                                           | what prefix commands start with                                                      |
| `owner`     | none                                          | you, see [below](./info.md#owner)                                                    |
| `signature` | three lines like `Handcrafted by {username}.` | one is picked at random for the `help` footer, with `{username}` as the owner's name |

`with_signature` replaces the lines and `extend_signature` adds to them.

## Owner

```rust
use disaity::{Owner, prelude::*};

let info = Info::new().with_owner(Owner {
    id: 123456789012345678,
    icon_url: Some("https://example.com/me.png".into()),
    ..Default::default()
});
```

Or from a file:

```toml
# info.toml
prefix = "!"

[owner]
id = 123456789012345678
icon_url = "https://example.com/me.png"
deafen = false    # optional
```

```rust
use std::path::Path;

use disaity::prelude::*;

let info = Info::new().from_file_over(Path::new("info.toml"))?;
```

Like personas, anything you leave out keeps its default.

The owner gets a few things nobody else does:

- Some commands passes the [Check](../commands/custom.md#checks) auth for DMs,
  for the owner only.
- When the owner calls `play` or `join`, the bot doesn't deafen itself. Set
  `deafen = true` if you want it deafened for you too.
- The `help` footer shows the signature with the owner's name and `icon_url`.

`id` is your Discord user ID. Turn on Developer Mode in Discord's settings, then
right-click your name and copy it.
