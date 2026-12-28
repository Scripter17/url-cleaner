//! Benchmark URL joining.

use crate::prelude::*;

/// Benchmark URL joining and compare against other implementations.
///
/// Reads from STDIN a JSON object of the format {"bases": ["base1", "base2", ...], "joins": ["join1", "join2", ...]}
///
/// The columns are:
///
/// 1. BetterUrl::join_new.
///
/// 2. (if --servo) url::Url::join.
///
/// 3. (if --ada) ada_url::Url::parse.
#[derive(Debug, Parser)]
pub struct Args {
    /// The data.
    #[arg(long)]
    pub data: PathBuf,

    /** --servo and --ada.         */ #[arg(long)] pub all  : bool,
    /** Servo's url::Url::join.    */ #[arg(long)] pub servo: bool,
    /** Ada's ada_url::Url::parse. */ #[arg(long)] pub ada  : bool,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

/// The input from STDIN.
#[derive(Debug, Deserialize)]
pub struct Data {
    /** The bases. */ pub bases: Vec<String>,
    /** The joins. */ pub joins: Vec<String>,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        let data = serde_json::from_str::<Data>(&std::fs::read_to_string(self.data).unwrap()).unwrap();

        self.servo |= self.all;
        self.ada   |= self.all;

        for base in &data.bases {
            for join in &data.joins {
                print!("{:.3}", self.bbt.bench_with_input(|x| if let Ok(url) = &x && let Ok(url) = url.join_new(join) {Some(url)} else {None}, &BetterUrl::new(base)));

                if self.servo {
                    print!("\t{:.3}", self.bbt.bench_with_input(|x| if let Ok(url) = &x && let Ok(url) = url.join(join) {Some(url)} else {None}, &url::Url::parse(base)));
                }

                if self.ada {
                    print!("\t{:.3}", self.bbt.bench_with_input(|x| if let Ok(url) = &x && let Ok(url) = ada_url::Url::parse(join, Some(url)) {Some(url)} else {None}, &ada_url::Url::parse(base, None)));
                }

                println!();
            }
        }
    }
}
