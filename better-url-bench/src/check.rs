//! Check against Ada.

use std::io::Read;

use crate::prelude::*;

/// Check against Ada.
///
/// Takes a STDIN of lines of JSON strings.
///
/// For every pair of input lines, asserts that Better URL and Ada agree on both what parsing the first gives and what then joining with the second gives.
#[derive(Debug, Parser)]
pub struct Args {
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        let mut input = String::new();

        std::io::stdin().read_to_string(&mut input).unwrap();

        let lines = input.lines().map(|x| (x, serde_json::from_str::<String>(x).unwrap())).collect::<Vec<_>>();
        let len = lines.len();

        for (i, (base_json, base)) in (1..).zip(&lines) {
            match i {
                1 => println!("             Base ({i}/{len}): {base_json}"),
                _ => println!("\x1b[2A\x1b[KBase ({i}/{len}): {base_json}"),
            }

            let burl_base = BetterUrl::new(base);
            let ada_base  = ada_url::Url::parse(base, None);

            match (burl_base, ada_base) {
                (Ok(burl_base), Ok(ada_base)) => {
                    for (j, (join_json, join)) in (1..).zip(&lines) {
                        match j {
                            1 => println!("             Join ({j}/{len}): {join_json}"),
                            _ => println!("\x1b[1A\x1b[KJoin ({j}/{len}): {join_json}"),
                        }

                        assert_eq!(burl_base.as_str(), ada_base.as_str(), "Better URL and Ada disagree before the join");

                        let str_new   = burl_base.join_new      (join           ).ok();
                        let bytes_new = burl_base.join_bytes_new(join.as_bytes()).ok();
                        let str_mut   = {let mut temp = burl_base.clone(); temp.join      (join           ).ok().map(|()| temp)};
                        let bytes_mut = {let mut temp = burl_base.clone(); temp.join_bytes(join.as_bytes()).ok().map(|()| temp)};

                        assert_eq!(str_new  , bytes_new, "BetterUrl::join_new and BetterUrl::join_bytes_new disagree"  );
                        assert_eq!(str_new  , str_mut  , "BetterUrl::join_new and BetterUrl::join disagree"            );
                        assert_eq!(bytes_new, bytes_mut, "BetterUrl::join_bytes_new and BetterUrl::join_bytes disagree");

                        let burl_join = burl_base.join_new(join);
                        let ada_join  = ada_url::Url::parse(join, Some(&ada_base));

                        match (burl_join, ada_join) {
                            (Ok (burl_join), Ok (ada_join)) => assert_eq!(burl_join.as_str(), ada_join.as_str(), "Better URL and Ada disagree after the join"),
                            (Err(e        ), Ok (ada_join)) => panic!("Better URL returned Err {e:?} while Ada returned Ok {ada_join}"),
                            (Ok (burl_join), Err(e       )) => panic!("Better URL returned Ok {burl_join} while Ada returned Err {e:?}"),
                            (Err(_        ), Err(_       )) => {},
                        }
                    }
                },
                (Err(e        ), Ok (ada_base)) => panic!("Better URL returned Err {e:?} while Ada returned Ok {ada_base}"),
                (Ok (burl_base), Err(e       )) => panic!("Better URL returned Ok {burl_base} while Ada returned Err {e:?}"),
                (Err(_        ), Err(_       )) => println!(),
            }
        }
    }
}
