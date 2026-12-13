//! Build.

use super::prelude::*;

/// Build release with debug info and no warnings.
#[derive(Debug, Parser)]
pub struct Args {
    /** The binary to run.             */                     pub bin     : Bin,
    /** Don't build.                   */ #[arg(long)]        pub no_build: bool,
    /** --no-default-features          */ #[arg(long)] pub no_default_features: bool,
    /** --features                     */#[arg(long)] pub features: Option<String>,
    /** Run under a wrapper.           */ #[arg(long)]        pub wrapper : Option<Wrapper>,
    /** The arguments for the program. */ #[arg(last = true)] pub args    : Vec<String>,
}

/// The wrapper to use.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Wrapper {
    /** Callgrind. */ Callgrind,
    /** Massif.    */ Massif   ,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        if !self.no_build {
            crate::build::Args {
                bins: vec![self.bin],
                no_default_features: self.no_default_features,
                features: self.features,
            }.r#do();
        }

        let mut cmd = match self.wrapper {
            Some(Wrapper::Callgrind) => {
                let mut cmd = Command::new("valgrind");
                cmd.args(["--tool=callgrind", "--separate-threads=yes", self.bin.release_path()]);
                cmd
            },
            Some(Wrapper::Massif) => {
                let mut cmd = Command::new("valgrind");
                cmd.args(["--tool=massif", self.bin.release_path()]);
                cmd
            },
            None => Command::new(self.bin.release_path()),
        };

        cmd.args(self.args);

        assert_eq!(cmd.spawn().unwrap().wait().unwrap().code(), Some(0));
    }
}

