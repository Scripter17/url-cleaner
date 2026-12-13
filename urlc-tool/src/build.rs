//! Build.

use super::prelude::*;

/// Build release with debug info and no warnings.
#[derive(Debug, Default, Parser)]
pub struct Args {
    /// --package
    #[arg(num_args = 1.., default_values = ["cli", "site", "site-client", "discord"])]
    pub bins: Vec<Bin>,
    /// --no-default-features
    #[arg(long)]
    pub no_default_features: bool,
    /// --features
    #[arg(long)]
    pub features: Option<String>,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        let mut cmd = Command::new("cargo");

        cmd.env("RUSTFLAGS", "-Awarnings");

        cmd.args(["build", "-r", "--config", "profile.release.strip=false", "--config", "profile.release.debug=2"]);

        for bin in self.bins {
            cmd.args(["--package", bin.file_name()]);
        }

        if self.no_default_features {
            cmd.arg("--no-default-features");
        }

        if let Some(features) = self.features.as_deref() {
            cmd.args(["--features", features]);
        }

        assert_eq!(cmd.spawn().unwrap().wait().unwrap().code(), Some(0));
    }
}
