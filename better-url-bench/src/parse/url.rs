//! Benchmark URL parsing.

use crate::prelude::*;

// mod curl {
//     #![allow(warnings)]
//     include!(concat!(env!("OUT_DIR"), "/curl.rs"));
// }

/// Benchmark URL parsing and compare against other implementations.
///
/// The columns are:
///
///  1. The line number starting at 1.
///
///  2. BetterUrl::new.
///
///  3. (if --servo) url::Url::parse.
///
///  4. (if --servo) The current row's column 3 divided by the current row's column 2.
///
///  5. (if --servo) The current sum of column 3 divided by the current sum of column 2.
///
///  6. (if --servo-plus) url::Url::parse + DomainHostDetails::parse_unchecked.
///
///  7. (if --servo-plus) The current row's column 6 divided by the current row's column 2.
///
///  8. (if --servo-plus) The current sum of column 6 divided by the current sum of column 2.
///
///  9. (if --ada) ada_url::Url::parse.
///
/// 10. (if --ada) The current row's column 9 divided by the current row's column 2.
///
/// 11. (if --ada) The current sum of column 9 divided by the current sum of column 2.
///
/// 12. (if --ada-plus) ada_url::Url::parse + DomainHostDetails::parse_unchecked.
///
/// 13. (if --ada-plus) The current row's column 12 divided by the current row's column 2.
///
/// 14. (if --ada-plus) The current sum of column 12 divided by the current sum of column 2.
///
/// 15. (if --http-crate) http::uri::Uri::parse.
///
/// 16. (if --http-crate) The current row's column 15 divided by the current row's column 2.
///
/// 17. (if --http-crate) The current sum of column 15 divided by the current sum of column 2.
///
/// Because Better URL Bench enables Better URL's `psl` feature, comparisons 2 and 4 are going to be closer (but probably a bit above) the "actual" performance factor.
#[derive(Debug, Parser)]
pub struct Args {
    /** Compare to all parsers. Even the pointless ones. Implies --all and --extra,     */ #[arg(long)] pub all       : bool,
    /** Compare to main parsers. Implies --servo, --servo-plus, --ada, and --ada-plus.  */ #[arg(long)] pub main      : bool,
    /** Compare to Servo's URL crate.                                                   */ #[arg(long)] pub servo     : bool,
    /** Compare to Servo's URL crate plus DomainHostDetails::parse_unchecked.           */ #[arg(long)] pub servo_plus: bool,
    /** Compare to Ada's URL crate.                                                     */ #[arg(long)] pub ada       : bool,
    /** Compare to Ada's URL crate plus DomainHostDetails::parse_unchecked.             */ #[arg(long)] pub ada_plus  : bool,
    /** Compare to extra parsers. Implies --curl and --http-crate.                      */ #[arg(long)] pub extra     : bool,
    // /** Compare to libcurl.                                                             */ #[arg(long)] pub curl      : bool,
    /** Compare to the http crate.                                                      */ #[arg(long)] pub http_crate: bool,

    /** The [`BasicBenchThing`]. */ #[command(flatten)] pub bbt: BasicBenchThing,
}

impl Args {
    /// Do the command.
    pub fn r#do(mut self) {
        let mut burl_total       = MyDuration::default();
        let mut servo_total      = MyDuration::default();
        let mut servo_plus_total = MyDuration::default();
        let mut ada_total        = MyDuration::default();
        let mut ada_plus_total   = MyDuration::default();
        // let mut curl_total       = MyDuration::default();
        let mut http_crate_total = MyDuration::default();

        self.main  |= self.all;
        self.extra |= self.all;

        self.servo      |= self.main;
        self.servo_plus |= self.main;
        self.ada        |= self.main;
        self.ada_plus   |= self.main;

        // self.curl       |= self.extra;
        self.http_crate |= self.extra;

        for (i, line) in (1..).zip(std::io::stdin().lock().lines().map(Result::unwrap)) {
            print!("{i}");

            let burl = self.bbt.bench(|| BetterUrl::new(&*line));
            burl_total += burl;
            print!("\t{burl:.2}");



            if self.servo {
                let servo = self.bbt.bench(|| url::Url::parse(&line));

                servo_total += servo;

                let servo_factor       = servo       / burl      ;
                let servo_total_factor = servo_total / burl_total;

                print!("\t{servo:.2}\t{servo_factor:.2}\t{servo_total_factor:.2}");
            }



            if self.servo_plus {
                let servo_plus = self.bbt.bench(|| url::Url::parse(&line).map(|url| {
                    let domain_details = if url.is_special() && let Some(url::Host::Domain(domain)) = url.host() && !domain.is_empty() {
                        Some(DomainHostDetails::parse_unchecked(domain))
                    } else {
                        None
                    };

                    (url, domain_details)
                }));

                servo_plus_total += servo_plus;

                let servo_plus_factor       = servo_plus       / burl      ;
                let servo_plus_total_factor = servo_plus_total / burl_total;

                print!("\t{servo_plus:.2}\t{servo_plus_factor:.2}\t{servo_plus_total_factor:.2}");
            }



            if self.ada {
                let ada = self.bbt.bench(|| ada_url::Url::parse(&line, None));

                ada_total += ada;

                let ada_factor       = ada       / burl      ;
                let ada_total_factor = ada_total / burl_total;

                print!("\t{ada:.2}\t{ada_factor:.2}\t{ada_total_factor:.2}");
            }



            if self.ada_plus {
                let ada_plus = self.bbt.bench(|| ada_url::Url::parse(&line, None).map(|url| {
                    let domain_details = if url.scheme_type() != ada_url::SchemeType::NotSpecial && !url.hostname().is_empty() {
                        Some(DomainHostDetails::parse_unchecked(url.hostname()))
                    } else {
                        None
                    };

                    (url, domain_details)
                }));

                ada_plus_total += ada_plus;

                let ada_plus_factor       = ada_plus       / burl      ;
                let ada_plus_total_factor = ada_plus_total / burl_total;

                print!("\t{ada_plus:.2}\t{ada_plus_factor:.2}\t{ada_plus_total_factor:.2}");
            }



            // if self.curl {
            //     // Based on <https://curl.se/libcurl/c/parseurl.html> and <https://github.com/ada-url/ada/blob/main/benchmarks/benchmark_template.cpp>.
            //     // I thought maybe curl being absurdly slow was me using it wrong but it seems not?

            //     // What? This is how C does it.
            //     let cline = match line.split_once('\0') {
            //         Some((line, _)) => std::ffi::CString::new(  line).expect("???"),
            //         None            => std::ffi::CString::new(&*line).expect("???"),
            //     };

            //     let curl_handle = std::ptr::NonNull::new(unsafe {curl::curl_url()}).unwrap();

            //     let curl = self.bbt.bench(|| {
            //         let mut curl_out = std::ptr::null_mut();

            //         unsafe {
            //             if curl::curl_url_set(curl_handle.as_ptr(), curl::CURLUPart_CURLUPART_URL, cline.as_ptr(), 0) == 0 {
            //                 curl::curl_url_get(curl_handle.as_ptr(), curl::CURLUPart_CURLUPART_URL, &raw mut curl_out, 0);
            //                 curl::curl_free(curl_out as _);
            //             }
            //         }
            //     });

            //     unsafe {
            //         curl::curl_url_cleanup(curl_handle.as_ptr());
            //     }

            //     curl_total += curl;

            //     let curl_factor       = curl       / burl      ;
            //     let curl_total_factor = curl_total / burl_total;

            //     print!("\t{curl:.2}\t{curl_factor:.2}\t{curl_total_factor:.2}");
            // }



            if self.http_crate {
                let http_crate = self.bbt.bench(|| line.parse::<http::uri::Uri>());

                http_crate_total += http_crate;

                let http_crate_factor       = http_crate       / burl      ;
                let http_crate_total_factor = http_crate_total / burl_total;

                print!("\t{http_crate:.2}\t{http_crate_factor:.2}\t{http_crate_total_factor:.2}");
            }



            println!();
        }
    }
}
