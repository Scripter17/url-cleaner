//! Parsing.

use clap::Parser;

mod literals;
mod url;
mod join;
mod scheme;
mod userinfo;
mod host;
mod port;
mod path;
mod query;
mod fragment;

/// Parsing.
#[expect(missing_docs, reason = "Makes clap inherit the docs.")]
#[derive(Debug, Parser)]
pub enum Args {
    Literals(literals::Args),
    Url(url::Args),
    Join(join::Args),
    Scheme(scheme::Args),
    Userinfo(userinfo::Args),
    Host(host::Args),
    Port(port::Args),
    Path(path::Args),
    Query(query::Args),
    Fragment(fragment::Args),
}
impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self {
            Self::Literals(args) => args.r#do(),
            Self::Url     (args) => args.r#do(),
            Self::Join    (args) => args.r#do(),
            Self::Scheme  (args) => args.r#do(),
            Self::Userinfo(args) => args.r#do(),
            Self::Host    (args) => args.r#do(),
            Self::Port    (args) => args.r#do(),
            Self::Path    (args) => args.r#do(),
            Self::Query   (args) => args.r#do(),
            Self::Fragment(args) => args.r#do(),
        }
    }
}

