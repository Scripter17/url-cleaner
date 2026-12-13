//! Check URLs.

use crate::prelude::*;

/// Check URLs.
#[derive(Debug, Parser)]
pub struct Args {
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        for (i, line) in (1..).zip(std::io::stdin().lines().map(Result::unwrap)) {
            print!("{i}");

            let a = better_url::BetterUrl::new  (&*line      );
            let b = ada_url   ::Url      ::parse(&*line, None);

            match a.as_ref() {
                Ok (x) if x.as_str() == line => print!("\t="   ),
                Ok (x)                       => print!("\t{x}" ),
                Err(e)                       => print!("\t-{e}"),
            }

            match b.as_ref() {
                Ok (x) if x.as_str() == line => print!("\t="   ),
                Ok (x)                       => print!("\t{x}" ),
                Err(e)                       => print!("\t-{e}"),
            }

            println!();

            match (a, b) {
                (Ok(x), Ok(y)) => {
                    assert_eq!(x.as_str(), y.as_str(), "Better URL and Ada disagree on {line}");

                    assert_eq!(UrlDetails::from(x.details()), UrlDetails::parse(x.as_str()).unwrap());

                    if x.as_str() == line {
                        assert_eq!(UrlDetails::from(x.details()), UrlDetails::parse(&line).unwrap());
                    } else {
                        assert!(UrlDetails::parse(&line).is_err());
                    }
                },
                (Ok (_), Err(_)) => panic!("Better URL returned Ok where Ada returned Err: {line}"),
                (Err(_), Ok (_)) => panic!("Ada returned Ok where Better URL returned Err: {line}"),
                (Err(_), Err(_)) => {},
            }
        }
    }
}
