//! [`Bot::help`].

use crate::*;

/// The base help message.
const DISCORD_HELP: &str = const_str::join!(HELP_LINES.split_last().unwrap().1, "\n");

impl Bot {
    /// The `help` slash command.
    #[expect(clippy::missing_panics_doc, reason = "Shouldn't be possible.")]
    pub async fn help(&self, context: &Context, command: &CommandInteraction) {
        let bot_info = context.http.get_current_application_info().await.expect("???");

        let message = match (bot_info.bot_public, bot_info.id) {
            (true, id) => format!("{DISCORD_HELP}\
                Install to your account: https://discord.com/oauth2/authorize?client_id={id}\
                Install to a server: https://discord.com/oauth2/authorize?client_id={id}&scope=bot\
            "),
            (false, _) => format!("{DISCORD_HELP}\nThis instance is private. Sorry"),
        };

        let response = CreateInteractionResponseMessage::new()
            .content(message)
            .ephemeral(true)
            .add_files([self.cleaner_file.clone(), self.profiles_file.clone()]);

        command.create_response(&context.http, CreateInteractionResponse::Message(response)).await.expect("Sending response to work.");
    }
}
