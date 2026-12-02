//! URL Cleaner Discord.
//!
//! Licensed under the Affero GNU Public License version 3.0 or later.
//!
//! <https://www.gnu.org/licenses/agpl-3.0.html>
//!
//! <https://github.com/Scripter17/url-cleaner>

use std::path::PathBuf;
use std::borrow::Cow;
use std::sync::Arc;

use clap::Parser;
use bytes::Bytes;
use serenity::all::*;
use thiserror::Error;

use url_cleaner_engine::prelude::*;

mod help;
mod clean_url;
mod clean_urls;
mod get_urls;

/// The enabled features.
const ENABLED: &str = const_str::join!(&[
    #[cfg(feature = "bundled-cleaner")] "bundled-cleaner",
    #[cfg(feature = "http"           )] "http"           ,
    #[cfg(feature = "cache"          )] "cache"          ,
], ", ");

/// The disabled features.
const DISABLED: &str = const_str::join!(&[
    #[cfg(not(feature = "bundled-cleaner"))] "bundled-cleaner",
    #[cfg(not(feature = "http"           ))] "http"           ,
    #[cfg(not(feature = "cache"          ))] "cache"          ,
], ", ");

/// The lines of help text.
const HELP_LINES: &[&str] = &[
    const_str::format!("URL Cleaner Discord - v{}", env!("CARGO_PKG_VERSION")),
    "A discord bot frontend for URL Cleaner",
    "Licensed under the Affero General Public License V3 or later",
    "https://www.gnu.org/licenses/agpl-3.0.html",
    env!("CARGO_PKG_REPOSITORY"),
    const_str::format!("Enabled features: {ENABLED}"),
    const_str::format!("Disabled features: {DISABLED}"),
    "Use either the `clean_url` slash command or the various \"Clean URLs\" context menu commands to clean URLs.",
    "Uses the URLCD_TOKEN environment variable to log in",
];

/// The args.
#[derive(Debug, Parser)]
#[command(about = HELP_LINES[0], long_about = const_str::join!(HELP_LINES, "\n\n"))]
struct Args {
    /// The Cleaner to use.
    #[cfg(feature = "bundled-cleaner")]
    #[arg(long, short = 'c', value_name = "PATH")]
    cleaner: Option<PathBuf>,
    /// The Cleaner to use.
    #[cfg(not(feature = "bundled-cleaner"))]
    #[arg(long, short = 'c', value_name = "PATH")]
    cleaner: PathBuf,

    /// The ProfilesConfig to use.
    #[arg(long, value_name = "PATH")]
    profiles: Option<PathBuf>,

    /// Print the Bundled Cleaner and exit.
    #[cfg(feature = "bundled-cleaner")]
    #[arg(long)]
    export_bundled_cleaner: bool,

    /// The Secrets to use.
    #[arg(long, value_name = "PATH")]
    secrets: Option<PathBuf>,

    /// Disable the HTTP client.
    #[cfg(feature = "http")]
    #[arg(long, short = 'H')]
    no_http: bool,

    /// The CacheTarget to use.
    #[cfg(feature = "cache")]
    #[arg(long, default_value = "url-cleaner-discord.sqlite")]
    cache: CacheTarget,

    /// Disable reading from the cache.
    #[cfg(feature = "cache")]
    #[arg(long, short = 'R')]
    no_read_cache: bool,
    /// Disable writing to the cache.
    #[cfg(feature = "cache")]
    #[arg(long, short = 'W')]
    no_write_cache: bool,
    /// Hide cache reads.
    #[cfg(feature = "cache")]
    #[arg(long, short = 'C')]
    hide_cache: bool
}

/// The bot's state.
#[derive(Debug)]
pub struct Bot {
    /// The Cleaner as a file.
    cleaner_file: CreateAttachment<'static>,
    /// The ProfilesConfig as a file.
    profiles_file: CreateAttachment<'static>,
    /// The [`ProfiledCleaner`].
    profiled_cleaner: ProfiledCleaner<'static>,
    /// The [`Secrets`].
    secrets: Secrets,
    /// The [`HttpClient`].
    #[cfg(feature = "http")]
    http_client: Option<HttpClient>,
    /// The [`CacheClient`].
    #[cfg(feature = "cache")]
    cache_client: CacheClient,
    /// The [`CacheConfig`].
    #[cfg(feature = "cache")]
    cache_config: CacheConfig,
}

/// [`main`].
#[derive(Debug, Error)]
enum UrlCleanerDiscordError {
    /** [`LoadCleanerError`].        */ #[error(transparent)] LoadCleanerError       (#[from] LoadCleanerError       ),
    /** [`LoadProfilesConfigError`]. */ #[error(transparent)] LoadProfilesConfigError(#[from] LoadProfilesConfigError),
    /** [`LoadSecretsError`].        */ #[error(transparent)] LoadSecretsError       (#[from] LoadSecretsError       ),
    /** [`TokenError`].              */ #[error(transparent)] TokenError             (#[from] TokenError             ),
    /** [`serenity::Error`].         */ #[error(transparent)] SerenityError          (#[from] serenity::Error        ),
}

#[tokio::main]
async fn main() -> Result<(), UrlCleanerDiscordError> {
    Args::parse().r#do().await
}

impl Args {
    /// Do the command.
    pub async fn r#do(self) -> Result<(), UrlCleanerDiscordError> {
        #[cfg(feature = "bundled-cleaner")]
        if self.export_bundled_cleaner {
            println!("{}", url_cleaner_engine::cleaner::BUNDLED_CLEANER_STR);

            return Ok(());
        }

        let (cleaner_string, cleaner) = cfg_select! {
            feature = "bundled-cleaner" => Cleaner::load_or_get_bundled(self.cleaner)?,
            _                           => {{let (x, y) = Cleaner::load(self.cleaner)?; (Cow::<str>::Owned(x), y)}},
        };

        let cleaner_bytes = match cleaner_string {
            Cow::Owned   (x) => Bytes::from(x),
            Cow::Borrowed(x) => Bytes::from(x),
        };

        let (profiles_string, profiles) = ProfilesConfig::load_or_default(self.profiles)?;

        let profiles_bytes = match profiles_string {
            Cow::Owned   (x) => Bytes::from(x),
            Cow::Borrowed(x) => Bytes::from(x),
        };

        #[cfg(feature = "http" )] let http_client  = HttpClient::default();
        #[cfg(feature = "cache")] let cache_client = CacheClient::new(self.cache).await;

        let bot = Bot {
            cleaner_file : CreateAttachment::bytes(cleaner_bytes , "cleaner.json" ).description("The Cleaner"       ),
            profiles_file: CreateAttachment::bytes(profiles_bytes, "profiles.json").description("The ProfilesConfig"),
            profiled_cleaner: profiles.make(Box::leak(Box::new(cleaner))),
            secrets: Secrets::load_or_default(self.secrets)?,
            #[cfg(feature = "http")]
            http_client: (!self.no_http).then_some(http_client),
            #[cfg(feature = "cache")]
            cache_client,
            #[cfg(feature = "cache")]
            cache_config: CacheConfig {
                read : !self.no_read_cache ,
                write: !self.no_write_cache,
                hide :  self.hide_cache    ,
            },
        };

        ClientBuilder::new(Token::from_env("URLCD_TOKEN")?, GatewayIntents::non_privileged())
            .event_handler(Arc::new(bot))
            .activity(serenity::gateway::ActivityData::custom(env!("CARGO_PKG_REPOSITORY")))
            .await?.start().await?;

        Ok(())
    }
}

#[serenity::async_trait]
impl EventHandler for Bot {
    async fn dispatch(&self, context: &Context, event: &FullEvent) {
        match event {
            FullEvent::Ready {data_about_bot, ..} => {
                println!("https://discord.com/oauth2/authorize?client_id={0}"          , data_about_bot.application.id);
                println!("https://discord.com/oauth2/authorize?client_id={0}&scope=bot", data_about_bot.application.id);

                let mut commands = Vec::new();

                commands.push(CreateCommand::new("help").description("Help").kind(CommandType::ChatInput));

                let mut profile_option = CreateCommandOption::new(CommandOptionType::String, "profile", "The profile");

                for name in self.profiled_cleaner.named.keys() {
                    profile_option = profile_option.add_string_choice(name, name);
                }

                commands.push(CreateCommand::new("clean_url")
                    .description("Clean a URL")
                    .kind(CommandType::ChatInput)
                    .add_option(CreateCommandOption::new(CommandOptionType::String, "url", "The URL to clean").required(true))
                    .add_option(profile_option));

                commands.push(CreateCommand::new("Clean URLs").kind(CommandType::Message));

                for name in self.profiled_cleaner.named.keys() {
                    commands.push(CreateCommand::new(format!("Clean URLs ({name})")).kind(CommandType::Message));
                }

                let new_commands = context.http.create_global_commands(&commands).await.expect("Creating global commands to work");

                for old_command in context.http.get_global_commands().await.expect("Getting global commands to work") {
                    if !new_commands.iter().any(|new_command| new_command.name == old_command.name) {
                        context.http.delete_global_command(old_command.id).await.expect("Deleting old global commands to work.");
                    }
                }
            },
            FullEvent::InteractionCreate {interaction: Interaction::Command(command), ..} if command.data.name == "help"                                => self.help      (context, command                              ).await,
            FullEvent::InteractionCreate {interaction: Interaction::Command(command), ..} if command.data.name == "clean_url"                           => self.clean_url (context, command                              ).await,
            FullEvent::InteractionCreate {interaction: Interaction::Command(command), ..} if let Some(x) = command.data.name.strip_prefix("Clean URLs") => self.clean_urls(context, command, x.strip_circumfix(" (", ")")).await,
            _ => {},
        }
    }
}
