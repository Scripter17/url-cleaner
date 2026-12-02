//! STDIN stuff.

use crate::prelude::*;

/// The path used to store STDIN.
pub const STDIN: &str = "urlc-tool/tmp/bench/stdin.txt";

/// Deletes [`STDIN`] on [`std::ops::Drop`].
#[must_use = "Has a drop impl that deletes the stdin."]
#[derive(Debug)]
pub struct StdinDeleter;

impl std::ops::Drop for StdinDeleter {
    fn drop(&mut self) {
        match std::fs::remove_file(STDIN) {
            Ok(()) => {},
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
            Err(e) => panic!("{e:?}"),
        }
    }
}

/// Write the job to `urlc-tool/tmp/stdin.txt`.
pub fn write_stdin(task: &str, num: u64) -> StdinDeleter {
    let mut file = new_file(STDIN);

    for _ in 0..num {
        file.write_all(task.as_bytes()).unwrap();
        file.write_all(b"\n").unwrap();
    }

    StdinDeleter
}
