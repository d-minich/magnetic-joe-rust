use std::io::Read;

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct Atlas {
    pub r#type: String,
    pub distance_range: u32,
    pub distance_range_middle: u32,
    pub size: f32,
    pub width: u32,
    pub height: u32,
    pub y_origin: String,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Bounds {
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
    pub top: f32,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct Metrics {
    pub em_size: u32,
    pub line_height: f32,
    pub ascender: f32,
    pub descender: f32,
    pub underline_y: f32,
    pub underline_thickness: f32,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct Glyph {
    pub unicode: u32,
    pub advance: f32,
    pub plane_bounds: Option<Bounds>,
    pub atlas_bounds: Option<Bounds>,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct Metadata {
    pub atlas: Atlas,
    pub metrics: Metrics,
    pub glyphs: Vec<Glyph>,
}

pub fn load_metadata<R: Read>(metaadata_reader: R) -> Metadata {
    return serde_json::from_reader(metaadata_reader).expect("Failed to parse sprites JSON");
}
