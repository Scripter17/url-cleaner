//! [`clean_urls`].

use std::fmt::Write;

use crate::*;

impl Bot {
    /// The `clean_urls` message context menu command.
    #[expect(clippy::missing_panics_doc, reason = "Shouldn't be possible.")]
    pub async fn clean_urls(&self, context: &Context, command: &CommandInteraction, profile: Option<&str>) {
        if let Some(ResolvedTarget::Message(msg)) = command.data.target() {
            let job = Job {
                cleaner     : self.profiled_cleaner.get(profile).expect("To only be given valid profiles."),
                context     : Default::default(),
                secrets     : &self.secrets,
                thread_hider: None,
                #[cfg(any(feature = "http", feature = "cache"))]
                runtime_handle: tokio::runtime::Handle::current(),
                #[cfg(feature = "http")]
                http_client : self.http_client.as_ref(),
                #[cfg(feature = "cache")]
                cache_client: &self.cache_client,
                #[cfg(feature = "cache")]
                cache_config:  self.cache_config,
            };

            let mut ret = String::new();

            tokio::task::block_in_place(|| clean_message(msg, &job, &mut ret));

            if ret.is_empty() {
                ret = "No URLs found".into();
            } else if msg.content.contains("||") {
                ret = format!("Found \\|\\|; Assuming all URLs are spoilers\n||{ret}||");
            }

            command.create_response(&context.http, CreateInteractionResponse::Message(CreateInteractionResponseMessage::new().ephemeral(true).content(ret))).await.expect("Sending the response to work.");
        }
    }
}

/// Clean the URLs in a [`Message`] and output them to `out`.
fn clean_message(message: &Message, job: &Job<'_>, out: &mut String) {
    clean_str(&message.content, job, out);

    for (i, embed) in (1..).zip(&message.embeds) {
        let mut temp = String::new();

        clean_embed(embed, job, &mut temp);

        if !temp.is_empty() {
            writeln!(out, "Embed {i}:\n{temp}").expect("???");
        }
    }
}

/// Clean the URLs in an [`Embed`] and output them to `out`.
fn clean_embed(embed: &Embed, job: &Job<'_>, out: &mut String) {
    if let Some(description) = embed.description.as_deref() {
        clean_str(description, job, out);
    }

    for component in &embed.components {
        clean_component(component, job, out);
    }
}

/// Clean the URLs in a [`Component`] and output them to `out`.
fn clean_component(component: &Component, job: &Job<'_>, out: &mut String) {
    match component {
        Component::TextDisplay(text     ) => clean_str      (&text.content, job, out),
        Component::Container  (container) => clean_container(container    , job, out),
        _ => {}
    }
}

/// Clean the URLs in a [`Container`] and output them to `out`.
fn clean_container(container: &Container, job: &Job<'_>, out: &mut String) {
    for component in &container.components {
        if let ContainerComponent::TextDisplay(text) = component {
            clean_str(&text.content, job, out);
        }
    }
}

/// Clean the URLs in a [`str`] and output them to `out`.
fn clean_str(text: &str, job: &Job<'_>, out: &mut String) {
    for url in crate::get_urls::get_urls(text) {
        match job.r#do(url) {
            Ok ((_, x)) => writeln!(out, "{x}"   ).expect("???"),
            Err(e     ) => writeln!(out, "-{e:?}").expect("???"),
        }
    }
}
