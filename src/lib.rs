//! Disaity — a batteries-included Rust framework for Discord bots, on top of
//! [`serenity`] and [`poise`], with built-in commands and persona.
//!
//! ```no_run
//! use disaity::prelude::*;
//!
//! # async fn run() -> Result<(), Error> {
//! let data = DataBuilder::new()
//!     .with_config(
//!         ConfigBuilder::new()
//!             .with_info(Info::new().with_prefix("!"))
//!             .with_persona(Persona::new(Preset::default()))
//!             .build(),
//!     )
//!     .build()
//!     .await?;
//!
//! Client::new()
//!     .with_command(CommandId::Ping)
//!     .with_data(data)
//!     .run()
//!     .await
//! # }
//! ```

pub mod prelude;
use disaity_cli as cli;
use disaity_commands as commands;
use disaity_config as config;
use disaity_core as core;
use disaity_handlers as handlers;
use disaity_subscriptions as subscriptions;

pub use cli::{Binaries, BinarySpec, FFMPEG, Interface, ResolvedBinary, YTDLP};
pub use commands::{Check, Commands, CommandsExt, Guard};
pub use config::{
    ActivityType, AiAccess, Assets, Bin, Category, CommandId, CommandRegistry, Config,
    ConfigBuilder, Env, Info, LogLevel, Needs, Owner, Persona, Platform, Preset, Provider, Status,
};
pub use core::{
    AiAgent, AiUrl, AsSubscription, Client, CommandMeta, Context, ContextExt, Data, DataBuilder,
    Database, Decorate, Error, ErrorExt, Feature, FeatureBuilder, Handler, HandlerCtx,
    ReactionUtils, SubscriptionModule, TrackMetadata, VoiceUtils, genai, poise, reply, reqwest,
    say, send, serde, serenity, songbird, sqlx, tokio,
};
pub use handlers::{Handlers, HandlersExt, StatusHandler, WelcomeHandler};
pub use subscriptions::{FreeGamesSubscription, Subscriptions, SubscriptionsExt};
