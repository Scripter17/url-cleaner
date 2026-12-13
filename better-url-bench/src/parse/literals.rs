//! Literals.

use crate::prelude::*;

/// Literals.
#[derive(Debug, Parser)]
pub struct Args {
    /// The [`BasicBenchThing`].
    #[command(flatten)]
    pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        for (i, value) in (1..).zip(std::io::stdin().lock().lines().map(Result::unwrap)) {
            print!("{i}");

            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_file_path_literal            (value.as_bytes())));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_special_not_file_path_literal(value.as_bytes())));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_non_special_path_literal     (value.as_bytes())));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_opaque_path_literal          (value.as_bytes())));

            // print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_file_simple_pqf_literal            (value.as_bytes())));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_special_not_file_simple_pqf_literal(value.as_bytes())));
            // print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_non_special_simple_pqf_literal     (value.as_bytes())));
            // print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_opaque_simple_pqf_literal          (value.as_bytes())));

            // print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_freshly_split_file_path_literal            (value.as_bytes())));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_freshly_split_special_not_file_path_literal(value.as_bytes())));
            // print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_freshly_split_non_special_path_literal     (value.as_bytes())));
            // print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_freshly_split_opaque_path_literal          (value.as_bytes())));

            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_special_query_literal    (value.as_bytes())));
            print!("\t{:.3}", self.bbt.bench(|| better_url::util::is_non_special_query_literal(value.as_bytes())));

            println!();
        }
    }
}

