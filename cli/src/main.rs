//! URL Cleaner CLI.
//!
//! Licensed under the Affero GNU Public License version 3.0 or later.
//!
//! <https://www.gnu.org/licenses/agpl-3.0.html>
//!
//! <https://github.com/Scripter17/url-cleaner>

use std::num::NonZero;
use std::path::PathBuf;
use std::io::IsTerminal;
use std::fmt::Debug;
use std::sync::OnceLock;
use std::borrow::Cow;

use clap::Parser;
use thiserror::Error;
use bytes::Bytes;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use url_cleaner_engine::prelude::*;

/// The enabled features.
const ENABLED: &str = const_str::join!(&[
    #[cfg(feature = "bundled-cleaner")] "bundled-cleaner",
    #[cfg(feature = "http"           )] "http"           ,
    #[cfg(feature = "cache"          )] "cache"          ,
], ", ");

/// The disabled features.
const DISABLED: &str = const_str::join!(&[
    #[cfg(not(feature = "bundled-cleaner"))] "bundled-cleaner",
    #[cfg(not(feature = "http"           ))] "http"           ,
    #[cfg(not(feature = "cache"          ))] "cache"          ,
], ", ");

/// The lines of help text.
const HELP_LINES: &[&str] = &[
    const_str::format!("URL Cleaner CLI - v{}", env!("CARGO_PKG_VERSION")),
    "A CLI frontend for URL Cleaner",
    "Licensed under the Affero General Public License V3 or later",
    "https://www.gnu.org/licenses/agpl-3.0.html",
    env!("CARGO_PKG_REPOSITORY"),
    const_str::format!("Enabled features: {ENABLED}"),
    const_str::format!("Disabled features: {DISABLED}"),
];

/// The args.
#[derive(Debug, Parser)]
#[command(about = HELP_LINES[0], long_about = const_str::join!(HELP_LINES, "\n\n"))]
struct Args {
    /// Task lines to do before STDIN.
    tasks: Vec<String>,

    /// The Cleaner to use.
    #[cfg(feature = "bundled-cleaner")]
    #[arg(long, short = 'c', value_name = "PATH")]
    cleaner: Option<PathBuf>,
    /// The Cleaner to use.
    #[cfg(not(feature = "bundled-cleaner"))]
    #[arg(long, short = 'c', value_name = "PATH")]
    cleaner: PathBuf,

    /// The ProfilesConfig to use.
    #[arg(long, value_name = "PATH")]
    profiles: Option<PathBuf>,
    /// The profile to use.
    #[arg(long, value_name = "NAME", requires = "profiles")]
    profile: Option<String>,

    /// The ParamsDiff to apply on top of the profile.
    #[arg(long, value_name = "PATH")]
    params_diff: Option<PathBuf>,

    /// Print the Bundled Cleaner and exit.
    #[cfg(feature = "bundled-cleaner")]
    #[arg(long)]
    export_bundled_cleaner: bool,

    /// Flags to apply on top of the ParamsDiff.
    #[arg(long, short = 'f')]
    flag: Vec<String>,
    /// Vars to apply on top of the ParamsDiff.
    #[arg(long, short = 'v', value_names = ["NAME", "VALUE"], num_args = 2)]
    var: Vec<Vec<String>>,

    /// The JobContext.
    #[arg(long, value_name = "PATH")]
    job_context: Option<PathBuf>,

    /// The Secrets to use.
    #[arg(long, value_name = "PATH")]
    secrets: Option<PathBuf>,

    /// Replace unchanged lines with =.
    #[arg(long, short = 'u')]
    brief_unchanged: bool,
    /// Replace error lines with -.
    #[arg(long, short = 'e')]
    brief_error: bool,

    /// The number of worker threads to use.
    #[arg(long, short = 't')]
    threads: Option<NonZero<usize>>,
    /// Hide the thread count.
    #[arg(long, short = 'T')]
    hide_threads: bool,

    /// Disable the HTTP client.
    #[cfg(feature = "http")]
    #[arg(long, short = 'H')]
    no_http: bool,

    /// The CacheTarget to use.
    #[cfg(feature = "cache")]
    #[arg(long, default_value = "url-cleaner.sqlite")]
    cache: CacheTarget,
    /// Disable reading from the cache.
    #[cfg(feature = "cache")]
    #[arg(long, short = 'R')]
    no_read_cache: bool,
    /// Disable writing to the cache.
    #[cfg(feature = "cache")]
    #[arg(long, short = 'W')]
    no_write_cache: bool,
    /// Hide cache reads.
    #[cfg(feature = "cache")]
    #[arg(long, short = 'C')]
    hide_cache: bool,
}

/// The enum of errors [`main`] can return.
#[derive(Debug, Error)]
pub enum CliError {
    /** [`LoadCleanerError`].        */ #[error(transparent)] LoadCleanerError       (#[from] LoadCleanerError       ),
    /** [`LoadParamsDiffError`].     */ #[error(transparent)] LoadParamsDiffError    (#[from] LoadParamsDiffError    ),
    /** [`LoadProfilesConfigError`]. */ #[error(transparent)] LoadProfilesConfigError(#[from] LoadProfilesConfigError),
    /** [`LoadJobContextError`].     */ #[error(transparent)] LoadJobContextError    (#[from] LoadJobContextError    ),
    /** [`LoadSecretsError`].        */ #[error(transparent)] LoadSecretsError       (#[from] LoadSecretsError       ),
    /// Returned when the requested profile isn't found.
    #[error("The requested profile wasn't found.")]
    ProfileNotFound
}

/** The [`Job`].         */ static JOB       : OnceLock<Job    > = OnceLock::new();
/** The [`Secrets`].     */ static SECRETS   : OnceLock<Secrets> = OnceLock::new();
/** The [`CacheClient`]. */ #[cfg(feature = "cache")] static CACHE_CLIENT: OnceLock<CacheClient> = OnceLock::new();
/** The [`HttpClient`].  */ #[cfg(feature = "http" )] static HTTP_CLIENT : OnceLock<HttpClient > = OnceLock::new();

#[tokio::main]
async fn main() -> Result<(), CliError> {
    let args = Args::parse();

    #[cfg(feature = "bundled-cleaner")]
    if args.export_bundled_cleaner {
        println!("{}", url_cleaner_engine::cleaner::BUNDLED_CLEANER_STR);

        return Ok(());
    }

    let (_, mut cleaner) = cfg_select! {
        feature = "bundled-cleaner" => Cleaner::load_or_new_bundled(args.cleaner)?,
        _                           => Cleaner::load               (args.cleaner)?,
    };

    let secrets = Secrets::load_or_default(args.secrets)?;

    if let Some(profiles) = args.profiles {
        let (_, mut profiles_config) = ProfilesConfig::load(profiles)?;

        profiles_config.base.apply(&mut cleaner.params);

        if let Some(profile) = args.profile {
            let diff = profiles_config.named.remove(&profile).ok_or(CliError::ProfileNotFound)?;
            diff.apply(&mut cleaner.params);
        }
    }

    if let Some(path) = args.params_diff {
        let (_, params_diff) = ParamsDiff::load(path)?;
        params_diff.apply(&mut cleaner.params);
    }

    if !args.flag.is_empty() {
        cleaner.params.flags.to_mut().extend(args.flag);
    }
    for mut x in args.var {
        cleaner.params.vars.to_mut().insert(x.remove(0), x.remove(0));
    }

    let (_, context) = JobContext::load_or_default(args.job_context)?;

    #[cfg(any(feature = "http", feature = "cache"))] let runtime_handle = tokio::runtime::Handle::current();
    #[cfg(feature = "http" )] let http_client  = HttpClient::default();
    #[cfg(feature = "cache")] let cache_client = CacheClient::new(args.cache).await;

    let job = JOB.get_or_init(|| Job {
        context,
        cleaner,
        secrets: SECRETS.get_or_init(|| secrets),
        thread_hider: args.hide_threads.then(Default::default),
        #[cfg(any(feature = "http", feature = "cache"))]
        runtime_handle,
        #[cfg(feature = "http")]
        http_client: (!args.no_http).then(|| HTTP_CLIENT.get_or_init(|| http_client)),
        #[cfg(feature = "cache")]
        cache_client: CACHE_CLIENT.get_or_init(|| cache_client),
        #[cfg(feature = "cache")]
        cache_config: CacheConfig {
            read : !args.no_read_cache ,
            write: !args.no_write_cache,
            hide :  args.hide_cache    ,
        },
    });

    let threads = args.threads.unwrap_or_else(|| std::thread::available_parallelism().expect("To be able to get the available parallelism."));

    let (iss,     irs) = (0..threads.get()).map(|_| tokio::sync::mpsc::channel::<Bytes            >(512)).collect::<(Vec<_>, Vec<_>)>();
    let (oss, mut ors) = (0..threads.get()).map(|_| tokio::sync::mpsc::channel::<Cow<'static, str>>(512)).collect::<(Vec<_>, Vec<_>)>();

    let input = tokio::spawn(async move {
        let mut isi = 0;

        for task in args.tasks.into_iter() {
            iss[isi].send(task.into()).await.expect("The in receiver to still exist.");
            isi = (isi + 1) % iss.len();
        }

        if !std::io::stdin().is_terminal() {
            let mut stdin = tokio::io::stdin();
            let mut buf   = Vec::new();
            let mut timer = std::time::Instant::now();

            loop {
                let read = stdin.read_buf(&mut buf).await.expect("???");

                if (read == 0 || buf.len() >= 65_536 || timer.elapsed() >= std::time::Duration::from_millis(1)) && let Some(i) = better_url::util::memrchr(&buf, b'\n') {
                    let bytes = Bytes::copy_from_slice(unsafe {buf.get_unchecked(..i)});
                    buf.drain(..=i);

                    let lines = better_url::util::MemchrLines {remainder: Some(&bytes)};

                    for line in lines {
                        if !line.is_empty() {
                            iss[isi].send(bytes.slice_ref(line)).await.expect("The in receiver to still exist.");
                            isi = (isi + 1) % iss.len();
                        }
                    }

                    timer = std::time::Instant::now();
                }

                if read == 0 {
                    if !buf.is_empty() {
                        iss[isi].send(Bytes::copy_from_slice(&buf)).await.expect("The in receiver to still exist");
                    }

                    break;
                }
            }
        }
    });

    for (mut ir, os) in irs.into_iter().zip(oss) {
        std::thread::spawn(move || {
            while let Some(task) = ir.blocking_recv() {
                os.blocking_send(match job.r#do(&*task) {
                    Ok((false, _  )) if args.brief_unchanged => "=".into(),
                    Ok((_    , url))                         => url.into(),

                    Err(_) if args.brief_error => "-"              .into(),
                    Err(e)                     => format!("-{e:?}").into(),
                }).expect("The out receiver to still exist.");
            }
        });
    }

    let output = tokio::spawn(async move {
        let mut buf = String::new();
        let mut stdout = tokio::io::stdout();
        let mut i = 0;

        loop {
            if ors[i].is_empty() && !buf.is_empty() {
                stdout.write_all(buf.as_bytes()).await.expect("???");
                buf.clear();
            }

            match ors[i].recv().await {
                Some(x) => {
                    buf.push_str(&x);
                    buf.push('\n');

                    if buf.len() >= 65_536 {
                        stdout.write_all(buf.as_bytes()).await.expect("???");
                        buf.clear();
                    }

                    i = (i + 1) % ors.len();
                },
                None => break,
            }
        }
    });

    tokio::try_join!(input, output).expect("???");

    Ok(())
}
