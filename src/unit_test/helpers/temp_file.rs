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
        let _ = fs::remove_file(&path);
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn path_str(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
