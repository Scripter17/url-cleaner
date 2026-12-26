//! URL.

use clap::Parser;

mod scheme;
mod username;
mod password;
mod host;
mod path;
mod query;
mod fragment;

/// URL.
#[expect(clippy::missing_docs_in_private_items, reason = "Makes clap inherit the docs.")]
#[derive(Debug, Parser)]
pub enum Args {
    Scheme  (scheme  ::Args),
    Username(username::Args),
    Password(password::Args),
    Host    (host    ::Args),
    Path    (path    ::Args),
    Query   (query   ::Args),
    Fragment(fragment::Args),
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self {
            Self::Scheme  (args) => args.r#do(),
            Self::Username(args) => args.r#do(),
            Self::Password(args) => args.r#do(),
            Self::Host    (args) => args.r#do(),
            Self::Path    (args) => args.r#do(),
            Self::Query   (args) => args.r#do(),
            Self::Fragment(args) => args.r#do(),
        }
    }
}

