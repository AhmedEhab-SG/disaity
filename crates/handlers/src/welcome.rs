use serenity::{
    all::{FullEvent, Mentionable},
    async_trait,
};

use disaity_core::{Error, Handler, HandlerCtx};

/// greets new members in the server's system channel
pub struct WelcomeHandler;

#[async_trait]
impl Handler for WelcomeHandler {
    async fn event(&self, ctx: &HandlerCtx<'_>, event: &FullEvent) -> Result<(), Error> {
        let FullEvent::GuildMemberAddition { new_member } = event else {
            return Ok(());
        };

        let channel = new_member
            .guild_id
            .to_guild_cached(ctx.serenity)
            .and_then(|guild| guild.system_channel_id);

        let line = ctx
            .data
            .config
            .persona
            .interactions
            .events
            .guild
            .on_welcome
            .get_random_res();

        let (Some(channel), Some(line)) = (channel, line) else {
            return Ok(());
        };

        channel
            .say(ctx.serenity, format!("{} {line}", new_member.mention()))
            .await?;

        Ok(())
    }
}
