//! [`Hyperfine`].

use crate::prelude::*;

use super::*;

/// Hyperfine.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Hyperfine {
    /** Mean wall clock time.       */ Time  , 
    /** Mean resident memory usage. */ Memory,
}

impl Hyperfine {
    /// Get a table entry.
    pub fn get_entry<P: AsRef<Path>>(self, path: P) -> String {
        match self {
            Self::Time   => format_f64_cell(serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(path).unwrap()).unwrap()["results"][0]["summary"]["time_wall_clock"     ]["mean"].as_f64().unwrap() * 1000.0),
            Self::Memory => format_u64_cell(serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(path).unwrap()).unwrap()["results"][0]["summary"]["memory_peak_resident"]["mean"].as_f64().unwrap() as u64  ),
        }
    }

    /// The name as title.
    pub fn title(self) -> &'static str {
        match self {
            Self::Time   => "Hyperfine Time"  ,
            Self::Memory => "Hyperfine Memory",
        }
    }

    /// The name as kebab case.
    pub fn kebab(self) -> &'static str {
        match self {
            Self::Time   => "hyperfine-time"  ,
            Self::Memory => "hyperfine-memory",
        }
    }

    /// The description.
    pub fn description(self) -> &'static str {
        match self {
            Self::Time   => "The average number of milliseconds.",
            Self::Memory => "The average peak resident memory usage.\n\nPlease note that, as far as I understand, most of this is \"Resident File-Backed Memory\", meaning it's shared libraries that are only loaded into RAM once, even if a hundred processes are using them",
        }
    }
}
