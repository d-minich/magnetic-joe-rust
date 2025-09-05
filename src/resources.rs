use std::fs::File;

pub struct FilesBasedResourcesProvider {}

impl FilesBasedResourcesProvider {
    pub fn new() -> Self {
        Self {}
    }
}

impl FilesBasedResourcesProvider {
    pub fn get_reader(&self, name: &str) -> File {
        let file = std::fs::File::open(name).expect("Failed to open resource file");
        return file;
    }
}
