//! URL Cleaner Site.
//!
//! Licensed under the Affero GNU Public License version 3.0 or later.
//!
//! <https://www.gnu.org/licenses/agpl-3.0.html>
//!
//! <https://github.com/Scripter17/url-cleaner>

use clap::Parser;
use thiserror::Error;

mod run;
mod keygen;
mod userscript;

/// The userscript.
const USERSCRIPT: &str = include_str!("userscript.js");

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
    const_str::format!("URL Cleaner Site - v{}", env!("CARGO_PKG_VERSION")),
    "An HTTP/HTTPS/WS/WSS frontend for URL Cleaner",
    "Licensed under the Affero General Public License V3 or later",
    "https://www.gnu.org/licenses/agpl-3.0.html",
    env!("CARGO_PKG_REPOSITORY"),
    const_str::format!("Enabled features: {ENABLED}"),
    const_str::format!("Disabled features: {DISABLED}"),
];

#[derive(Debug, Parser)]
#[command(about = HELP_LINES[0], long_about = const_str::join!(HELP_LINES, "\n\n"))]
#[expect(clippy::missing_docs_in_private_items, reason = "Makes Clap propagate docs.")]
#[allow(clippy::large_enum_variant, reason = "It's fine.")]
enum Args {
    Run       (run       ::Args),
    Keygen    (keygen    ::Args),
    Userscript(userscript::Args),
    #[cfg(feature = "bundled-cleaner")]
    ExportBundledCleaner,
}

/// [`main`]
#[derive(Debug, Error)]
enum SiteError {
    /** [`run::RunError`],       */ #[error(transparent)] RunError   (#[from] run   ::RunError   ),
    /** [`keygen::KeygenError`], */ #[error(transparent)] KeygenError(#[from] keygen::KeygenError),
}

#[tokio::main]
async fn main() -> Result<(), SiteError> {
    match Args::parse() {
        Args::Run       (args) => args.r#do().await?,
        Args::Keygen    (args) => args.r#do().await?,
        Args::Userscript(args) => args.r#do().await ,
        #[cfg(feature = "bundled-cleaner")]
        Args::ExportBundledCleaner => println!("{}", url_cleaner_engine::cleaner::BUNDLED_CLEANER_STR),
    }

    Ok(())
}
