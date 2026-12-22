use std::{
    fs,
    path::{Path, PathBuf},
};

/// A path in the system temp directory, unique per test and process, deleted on drop.
pub struct TempFile(PathBuf);

impl TempFile {
    pub fn new(test_name: &str, extension: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "mini_agend_{}_{}.{}",
            std::process::id(),
            test_name,
            extension
        ));
        let file = Self(path);
        file.remove_all();
        file
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn path_str(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl TempFile {
    /// Removes the file and the companions the stores create next to it: the temporary file
    /// of the JSON store and the `-wal` / `-shm` files of SQLite in WAL mode.
    fn remove_all(&self) {
        for suffix in ["", ".tmp", "-wal", "-shm"] {
            let mut name = self.0.clone().into_os_string();
            name.push(suffix);
            let _ = fs::remove_file(PathBuf::from(name));
        }
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        self.remove_all();
    }
}
