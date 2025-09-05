use std::io::Read;

pub const LAYOUT_FILENAME: &str = "data/levels/levels.dat";

#[derive(Clone, Copy)]
pub enum Setting {
    Summer,
    City,
    Winter,
}

pub struct Layout {
    pub layout: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub spawn_x: usize,
    pub spawn_y: usize,
}

impl Layout {
    pub fn new<R: Read>(index: usize, mut levels_reader: R) -> Self {
        let levels_offsets = [
            3, 4, 35, 6, 2, 8, 9, 20, 36, 11, 12, 19, 14, 31, 34, 21, 33, 7, 37, 15, 1, 29, 13, 18,
            16, 10, 25, 22, 24, 17, 0, 26, 23, 27, 5, 28, 30, 32, 40, 43, 41, 39, 38, 44, 45, 46,
            42, 49, 48, 47, 0,
        ];

        let mut levels_data = Vec::<u8>::new();
        levels_reader
            .read_to_end(&mut levels_data)
            .expect("Failed to read levels data");

        let level_position = levels_offsets[index];

        let width = levels_data[level_position * 4 + 2] as usize;
        let height = levels_data[level_position * 4 + 3] as usize;

        let level_layout_offset = (128 * ((levels_data[level_position * 4] as usize + 100) % 256))
            + levels_data[level_position * 4 + 1] as usize;

        let mut layout = vec![0; width * height];
        let mut spawn_x = 0;
        let mut spawn_y = 0;

        for i in 0..(width * height) {
            layout[i] = levels_data[i + level_layout_offset as usize];
            if layout[i] == 62 {
                spawn_x = i % width;
                spawn_y = i / width;
            }
        }

        return Self {
            layout,
            width,
            height,
            spawn_x,
            spawn_y,
        };
    }
}
