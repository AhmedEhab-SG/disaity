use std::error::Error as ErrorStd;

use poise::FrameworkError;
use serenity::all::ReactionType;

use super::{
    context::{Context, ContextExt, Data},
    say,
    utils::ReactionUtils,
};

pub type Error = Box<dyn ErrorStd + Send + Sync>;

pub struct ErrorExt;

// TODO: `?` on internal errors (sqlx, reqwest, songbird) shows their raw text to the user.
// tell user messages apart from internal errors, and answer internal ones with `guild.on_error`
impl ErrorExt {
    /// the persona's color for every error reply
    fn color(ctx: Context<'_>) -> u32 {
        ctx.data().config.persona.interactions.colors.error
    }

    /// a persona line for when a command broke, not something the user did
    fn broke(ctx: Context<'_>) -> String {
        ctx.data()
            .config
            .persona
            .interactions
            .events
            .guild
            .on_error
            .get_random_res()
            .unwrap_or("Something went wrong on my side.")
            .to_owned()
    }

    fn tracing_error(error: &FrameworkError<'_, Data, Error>) {
        match &error {
            FrameworkError::UnknownCommand { .. }
            | FrameworkError::ArgumentParse { .. }
            | FrameworkError::CommandCheckFailed { .. }
            | FrameworkError::MissingUserPermissions { .. }
            | FrameworkError::CooldownHit { .. }
            | FrameworkError::SubcommandRequired { .. }
            | FrameworkError::NotAnOwner { .. }
            | FrameworkError::GuildOnly { .. }
            | FrameworkError::DmOnly { .. }
            | FrameworkError::NsfwOnly { .. } => tracing::debug!("{error}"),

            FrameworkError::Command { error: why, .. } => tracing::warn!("{error}: {why}"),

            FrameworkError::MissingBotPermissions { .. } => tracing::warn!("{error}"),

            FrameworkError::Setup { error: why, .. }
            | FrameworkError::EventHandler { error: why, .. } => tracing::error!("{error}: {why}"),

            _ => tracing::error!("{error}"),
        }
    }

    pub async fn on_error(error: FrameworkError<'_, Data, Error>) -> Result<(), Error> {
        Self::tracing_error(&error);

        match error {
            FrameworkError::CommandCheckFailed { ctx, error, .. } => {
                if let Some(err_msg) = error {
                    say!(ctx, err_msg.to_string(), color = Self::color(ctx));

                    ctx.utils().on_error_react(None::<&[char]>).await?;
                }
            }
            FrameworkError::Command { ctx, error, .. } => {
                say!(ctx, error.to_string(), color = Self::color(ctx));
            }

            // a bug in the command, poise would show "Internal error", the persona says it instead
            FrameworkError::CommandPanic { ctx, .. } => {
                say!(ctx, Self::broke(ctx), color = Self::color(ctx));

                ctx.utils().on_error_react(None::<&[char]>).await?;
            }

            FrameworkError::ArgumentParse {
                ctx, error, input, ..
            } => {
                say!(
                    ctx,
                    format!("Bad argument `{}`: {error}", input.unwrap_or_default()),
                    color = Self::color(ctx)
                );

                ctx.utils()
                    .on_error_react(Some(&[ReactionType::Unicode("⁉️".into())]))
                    .await?;
            }

            FrameworkError::MissingBotPermissions {
                missing_permissions,
                ctx,
                ..
            } => {
                say!(
                    ctx,
                    format!("I'm missing permissions: {missing_permissions}"),
                    color = Self::color(ctx)
                );

                ctx.utils().on_error_react(None::<&[char]>).await?;
            }

            FrameworkError::MissingUserPermissions {
                missing_permissions,
                ctx,
                ..
            } => {
                say!(
                    ctx,
                    format!(
                        "You're missing permissions: {}",
                        missing_permissions.map_or("unknown".into(), |p| p.to_string())
                    ),
                    color = Self::color(ctx)
                );

                ctx.utils().on_error_react(None::<&[char]>).await?;
            }

            other => {
                let ctx = other.ctx().ok_or("Failed to fetch context")?;

                if let Err(e) = poise::builtins::on_error(other).await {
                    tracing::error!("couldn't send poise's error reply: {e}");

                    say!(ctx, Self::broke(ctx), color = Self::color(ctx));

                    ctx.utils().on_error_react(None::<&[char]>).await.ok();
                }
            }
        }

        Ok(())
    }

    /// the same failure a user would see, as plain text for the ai
    pub fn text(error: &FrameworkError<'_, Data, Error>) -> String {
        match error {
            FrameworkError::Command { error, .. } => error.to_string(),

            FrameworkError::CommandCheckFailed {
                error: Some(error), ..
            } => error.to_string(),

            FrameworkError::MissingUserPermissions {
                missing_permissions: Some(missing),
                ..
            } => format!("the requester is missing: {missing}"),

            FrameworkError::MissingBotPermissions {
                missing_permissions,
                ..
            } => format!("I'm missing: {missing_permissions}"),

            FrameworkError::ArgumentParse { error, .. } => format!("bad arguments: {error}"),
            other => other.to_string(),
        }
    }
}
