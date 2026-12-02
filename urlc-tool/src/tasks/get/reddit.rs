//! Reddit.

use super::prelude::*;

/// Get tasks from reddit.
///
/// Reads STDIN as lines of domains.
///
/// Writes raw JSON responses to urlc-tool/tmp/get/reddit.
///
/// Writes task lines to urlc-tool/out/get/reddit.
#[derive(Debug, Parser)]
pub struct Args {
    /// The number of pages to get.
    #[arg(long)]
    pub pages: usize,
    /// The cookie to bypass anti-bot stuff.
    #[arg(long)]
    pub cookie: String,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        let client = reqwest::blocking::Client::builder().default_headers([
		    ("user-agent".try_into().unwrap(), "Firefox"  .try_into().unwrap()),
		    ("sec-gpc"   .try_into().unwrap(), "1"        .try_into().unwrap()),
		    ("dnt"       .try_into().unwrap(), "1"        .try_into().unwrap()),
		    ("cookie"    .try_into().unwrap(), self.cookie.try_into().unwrap()),
        ].into_iter().collect())
            .redirect(reqwest::redirect::Policy::none())
            .referer(false).build().unwrap();

        for host in std::io::stdin().lock().lines().map(Result::unwrap) {
            let mut url = BetterUrl::new(format!("https://old.reddit.com/domain/{host}/.json?limit=100")).unwrap();

            for page in 1..=self.pages {
                match page {
                    1 => println!("\x1b[1A\x1b[1G\x1b[2K{host} - {page} / {}\x1b", self.pages),
                    _ => println!(       "\x1b[1G\x1b[2K{host} - {page} / {}\x1b", self.pages),
                }

                if let Ok(data) = get_data(&client, url.as_str()) {
                    let mut page_out = new_file(format!("urlc-tool/out/get/reddit/{host}/{page}.txt" ));
                    let mut page_raw = new_file(format!("urlc-tool/tmp/get/reddit/{host}/{page}.json"));

                    page_raw.write_all(&data).unwrap();

                    let response = serde_json::from_slice::<Response>(&data).unwrap();

                    for child in response.data.children {
                        writeln!(page_out, "{}", unescape_html(child.data.url).unwrap()).unwrap();
                    }

                    if let Some(after) = response.data.after {
                        url.set_query_param("after", 0, Some(Some(after))).unwrap();
                    } else {
                        break
                    }
                } else {
                    break
                }
            }
        }
    }
}

/// Get data.
fn get_data(client: &reqwest::blocking::Client, url: &str) -> Result<bytes::Bytes, ()> {
    for i in 1..=10 {
        if let Ok(res) = client.get(url).send() {
            match res.status().as_u16() {
                200 if let Ok(bytes) = res.bytes() => return Ok(bytes),
                404 => return Err(()),
                _   => std::thread::sleep(std::time::Duration::from_secs(10 * 2u64.pow(i))),
            }
        }
    }

    Err(())
}

/// A response.
#[derive(Debug, Deserialize)]
pub struct Response {
    /// The [`Data`].
    pub data: Data
}

/// A [`Response`]'s data.
#[derive(Debug, Deserialize)]
pub struct Data {
    /// The [`Child`]ren.
    pub children: Vec<Child>,
    /// The value to put in the `after` query param for the next page.
    pub after: Option<String>,
}

/// A child.
#[derive(Debug, Deserialize)]
pub struct Child {
    /// The [`ChildData`].
    pub data: ChildData,
}

/// A [`Child`]'s data.
#[derive(Debug, Deserialize)]
pub struct ChildData {
    /// The URL.
    pub url: String,
}
