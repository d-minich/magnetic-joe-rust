use std::fs::File;
use std::path::PathBuf;

pub struct FileBasedRegistryProvider {
    path: PathBuf,
}

impl FileBasedRegistryProvider {
    pub fn new(path: PathBuf) -> Self {
        Self { path: path }
    }

    pub fn get_reader(&self, name: &str) -> Option<File> {
        let mut path = self.path.clone();
        path.push(name);
        if path.exists() {
            return Some(File::open(&path).expect("Failed to open profile file"));
        } else {
            return None;
        }
    }

    pub fn get_writer(&self, name: &str) -> File {
        let mut path = self.path.clone();
        path.push(name);
        return std::fs::File::create(path).expect("Failed to create file");
    }
}
