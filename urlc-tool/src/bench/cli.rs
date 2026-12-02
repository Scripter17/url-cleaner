//! CLI.

use super::prelude::*;

/// CLI.
#[derive(Debug, Parser)]
pub struct Args {
    /** The name.       */ #[arg(long)] pub name       : String,
    /** The task.       */ #[arg(long)] pub task       : String,
    /** The num.        */ #[arg(long)] pub num        : u64,
    /** The ParamsDiff. */ #[arg(long)] pub params_diff: Option<String>,
    /** The tool.       */ #[arg(long)] pub tool       : ClientTool,
    /** Debug mode.     */ #[arg(long)] pub debug      : bool,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) -> String {
        let Self {name, task, num, params_diff, tool, debug} = self;

        let out_dir = format!("{OUT}/cli/{}/{name}/{num}", tool.kebab());
        let tmp_dir = format!("{TMP}/cli/{}/{name}/{num}", tool.kebab());

        let out = format!("{out_dir}/{}.out", tool.kebab());

        fresh_dir(&out_dir);
        fresh_dir(&tmp_dir);
        let _params_diff_deleter = write_params_diff(params_diff.as_deref());
        let _stdin_deleter       = write_stdin      (&task, num            );

        let mut cmd = match tool {
            ClientTool::Hyperfine(_) => {
                let mut cmd = Command::new("hyperfine");

                match debug {
                    true  => {cmd.arg ("--show-output"    );},
                    false => {cmd.args(["--style", "none"]);},
                }

                cmd.args([
                    "--input", STDIN,
                    "--export-json", &out,
                    match params_diff.is_some() {
                        true  => "target/release/url-cleaner --params-diff urlc-tool/tmp/bench/params_diff.json",
                        false => "target/release/url-cleaner"
                    }
                ]);

                cmd
            },
            ClientTool::Valgrind(tool) => {
                let mut cmd = Command::new("valgrind");

                cmd.arg(format!("--tool={}", tool.kebab()));
                cmd.arg(format!("--{}-out-file={out}", tool.kebab()));

                match tool {
                    Valgrind::Callgrind => {cmd.arg("--separate-threads=yes");},
                    Valgrind::Massif    => {},
                }

                cmd.arg("target/release/url-cleaner");

                if params_diff.is_some() {
                    cmd.args(["--params-diff", PARAMS_DIFF]);
                }

                cmd.stdin(File::open(STDIN).unwrap());

                cmd
            },
        };

        match debug {
            true => {
                cmd.stdout(OO.open(format!("{tmp_dir}/cli-stdout.txt")).unwrap());
                cmd.stderr(OO.open(format!("{tmp_dir}/cli-stderr.txt")).unwrap());
            },
            false => {
                cmd.stdout(std::process::Stdio::null());
                cmd.stderr(std::process::Stdio::null());
            },
        }

        assert_eq!(cmd.spawn().unwrap().wait().unwrap().code(), Some(0));

        out
    }
}
