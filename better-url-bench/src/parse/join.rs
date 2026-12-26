//! Benchmark URL joining.

use std::io::Read;
use serde::Deserialize;

use crate::prelude::*;

/// Benchmark URL joining and compare against other implementations.
///
/// Reads from STDIN a JSON object of the format {"bases": ["base1", "base2", ...], "joins": ["join1", "join2", ...]}
///
/// The columns are:
///
/// 1. The line number starting at 1.
///
/// 2. BetterUrl::join_new.
///
/// 3. (if --servo) url::Url::join.
///
/// 4. (if --servo) The current row's column 3 divided by the current row's column 2.
///
/// 5. (if --servo) The current sum of column 3 divided by the current sum of column 2.
///
/// 6. (if --ada) ada_url::Url::parse.
///
/// 7. (if --ada) The current row's column 6 divided by the current row's column 2.
///
/// 8. (if --ada) The current sum of column 6 divided by the current sum of column 2.
#[derive(Debug, Parser)]
pub struct Args {
    /** --servo and --ada.         */ #[arg(long)] pub all  : bool,
    /** Servo's url::Url::join.    */ #[arg(long)] pub servo: bool,
    /** Ada's ada_url::Url::parse. */ #[arg(long)] pub ada  : bool,

    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

/// The input from STDIN.
#[derive(Debug, Deserialize)]
pub struct Inputs {
    /** The bases. */ pub bases: Vec<String>,
    /** The joins. */ pub joins: Vec<String>,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        let mut burl_total  = MyDuration::default();
        let mut servo_total = MyDuration::default();
        let mut ada_total   = MyDuration::default();

        let mut input = String::new();

        std::io::stdin().lock().read_to_string(&mut input).unwrap();

        let inputs = serde_json::from_str::<Inputs>(&input).unwrap();

        self.servo |= self.all;
        self.ada   |= self.all;

        let mut i = 0;

        for base in &inputs.bases {
            for join in &inputs.joins {
                i += 1;

                print!("{i}");

                let burl = self.bbt.bench_with_input(|x| if let Ok(url) = &x && let Ok(url) = url.join_new(join) {Some(url)} else {None}, &BetterUrl::new(base));
                burl_total += burl;
                print!("\t{burl:.3}");



                if self.servo {
                    let servo = self.bbt.bench_with_input(|x| if let Ok(url) = &x && let Ok(url) = url.join(join) {Some(url)} else {None}, &url::Url::parse(base));

                    servo_total += servo;

                    let factor       = servo       / burl      ;
                    let total_factor = servo_total / burl_total;

                    print!("\t{servo:.3}\t{factor:.3}\t{total_factor:.3}");
                }



                if self.ada {
                    let ada = self.bbt.bench_with_input(|x| if let Ok(url) = &x && let Ok(url) = ada_url::Url::parse(join, Some(url)) {Some(url)} else {None}, &ada_url::Url::parse(base, None));

                    ada_total += ada;

                    let factor       = ada       / burl      ;
                    let total_factor = ada_total / burl_total;

                    print!("\t{ada:.3}\t{factor:.3}\t{total_factor:.3}");
                }



                println!();
            }
        }
    }
}
