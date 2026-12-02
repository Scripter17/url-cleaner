//! [`clean_url`].

use crate::*;

impl Bot {
    /// The `clean_url` slash command.
    #[expect(clippy::missing_panics_doc, reason = "Shouldn't be possible.")]
    pub async fn clean_url(&self, context: &Context, command: &CommandInteraction) {
        let url     = command.data.options.iter().find_map(|x| {(x.name == "url"    ).then(|| x.value.as_str().expect("Value to be a string"))}).expect("A URL");
        let profile = command.data.options.iter().find_map(|x| {(x.name == "profile").then(|| x.value.as_str().expect("Value to be a string"))})                ;

        let cleaner = self.profiled_cleaner.get(profile).expect("Only valid profiles to be accepted");

        let job = Job {
            cleaner,
            context     : Default::default(),
            thread_hider: None,
            secrets     : &self.secrets,
            #[cfg(any(feature = "http", feature = "cache"))]
            runtime_handle: tokio::runtime::Handle::current(),
            #[cfg(feature = "http")]
            http_client : self.http_client.as_ref(),
            #[cfg(feature = "cache")]
            cache_client: &self.cache_client,
            #[cfg(feature = "cache")]
            cache_config:  self.cache_config,
        };

        let response = tokio::task::block_in_place(|| {
            match job.r#do(url) {
                Ok ((_, url)) => CreateInteractionResponseMessage::new().ephemeral(true).content(String::from(url)),
                Err(e       ) => CreateInteractionResponseMessage::new().ephemeral(true).content(format!("-{e:?}")),
            }
        });

        command.create_response(&context.http, CreateInteractionResponse::Message(response)).await.expect("Sending the response to work.");
    }
}
