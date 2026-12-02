//! Site CLIent.

use super::prelude::*;

/// Site CLIent.
#[derive(Debug, Parser)]
pub struct Args {
    /** The name.       */ #[arg(long)] pub name       : String,
    /** The task.       */ #[arg(long)] pub task       : String,
    /** The num.        */ #[arg(long)] pub num        : u64,
    /** The ParamsDiff. */ #[arg(long)] pub params_diff: Option<String>,
    /** The protocol.   */ #[arg(long)] pub protocol   : Protocol,
    /** The tool.       */ #[arg(long)] pub tool       : ClientTool,
    /** Debug mode.     */ #[arg(long)] pub debug      : bool,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) -> String {
        let Self {name, task, num, params_diff, protocol, tool, debug} = self;

        let out_dir = format!("{OUT}/site-client/{}/{}/{name}/{num}", protocol.kebab(), tool.kebab());
        let tmp_dir = format!("{TMP}/site-client/{}/{}/{name}/{num}", protocol.kebab(), tool.kebab());

        let out = format!("{out_dir}/{}.out", tool.kebab());

        fresh_dir(&out_dir);
        fresh_dir(&tmp_dir);
        let _params_diff_deleter = write_params_diff(params_diff.as_deref());
        let _stdin_deleter       = write_stdin      (&task, num            );


        let mut cmd = Command::new("target/release/url-cleaner-site");

        cmd.args(["run", "--port", "9148"]);

        if protocol.is_tls() {
            cmd.args([
                "--key", "urlcs-tls-stuff/urlcs.key",
                "--cert", "urlcs-tls-stuff/urlcs.crt"
            ]);
        }

        match debug {
            true => {
                cmd.stdout(OO.open(format!("{tmp_dir}/site-stdout.txt")).unwrap());
                cmd.stderr(OO.open(format!("{tmp_dir}/site-stderr.txt")).unwrap());
            },
            false => {
                cmd.stdout(std::process::Stdio::null());
                cmd.stderr(std::process::Stdio::null());
            },
        }

        assert_no_site();

        let mut site = TerminateOnDrop(cmd.spawn().unwrap());

        await_site(&mut site.0);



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
                    &match params_diff {
                        Some(params_diff) => format!("target/release/url-cleaner-site-client clean {} --params-diff '{params_diff}'", protocol.endpoint()),
                        None              => format!("target/release/url-cleaner-site-client clean {}"                              , protocol.endpoint()),
                    }
                ]);

                cmd
            },
            ClientTool::Valgrind(tool) => {
                let mut cmd = Command::new("valgrind");

                cmd.args([
                    format!("--tool={}"          , tool.kebab()),
                    format!("--{}-out-file={out}", tool.kebab()),
                ]);

                match tool {
                    Valgrind::Callgrind => {cmd.arg("--separate-threads=yes");},
                    Valgrind::Massif    => {},
                }

                cmd.args(["target/release/url-cleaner-site-client", "clean", protocol.endpoint()]);

                if let Some(params_diff) = params_diff {
                    cmd.args(["--params-diff", &params_diff]);
                }

                cmd.stdin(File::open(STDIN).unwrap());

                cmd
            },
        };

        match debug {
            true => {
                cmd.stdout(OO.open(format!("{tmp_dir}/site-client-stdout.txt")).unwrap());
                cmd.stderr(OO.open(format!("{tmp_dir}/site-client-stderr.txt")).unwrap());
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
