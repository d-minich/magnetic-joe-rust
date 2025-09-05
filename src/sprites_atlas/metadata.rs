//! This module defines a Rust strcut which represents metadata for a sprite atlas and provides a
//! function to load sprite data from a JSON file.
use std::io::Read;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SpriteInfo {
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub fn load_metadata<R: Read>(metaadata_reader: R) -> Vec<SpriteInfo> {
    let sprites: Vec<SpriteInfo> =
        serde_json::from_reader(metaadata_reader).expect("Failed to parse sprites JSON");
    return sprites;
}
