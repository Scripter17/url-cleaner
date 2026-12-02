//! FS stuff.

use crate::prelude::*;

/// An [`std::fs::OpenOptions`] that can create, read, write, and truncate files.
pub static OO: LazyLock<std::fs::OpenOptions> = LazyLock::new(|| {
    let mut oo = std::fs::OpenOptions::new();
    oo.create(true).read(true).write(true).truncate(true);
    oo
});

/// Create and clear a directory.
pub fn fresh_dir<P: AsRef<Path>>(dir: P) {
    std::fs::create_dir_all(&dir).unwrap();

    for entry in std::fs::read_dir(&dir).unwrap().map(Result::unwrap) {
        if entry.file_type().unwrap().is_dir() {
            std::fs::remove_dir_all(entry.path()).unwrap();
        } else {
            std::fs::remove_file(entry.path()).unwrap();
        }
    }
}

/// Make a new writable [`File`] and its directory if needed.
pub fn new_file<P: AsRef<Path>>(path: P) -> File {
    if let Some(dir) = path.as_ref().parent() {
        std::fs::create_dir_all(dir).unwrap();
    }

    OO.open(path).unwrap()
}
