use ash::vk;
use glm::{translate, vec2, vec3, Mat4, Vec3};
use lazy_static::lazy_static;

use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::color_pipeline;
use crate::vulkan::line_pipeline;
use crate::vulkan::text_pipeline;
use crate::vulkan::texture_pipeline;
use crate::MtsdfAtlas;
use crate::SpritesAtlas;
use crate::TextLayout;
use crate::Vulkan;

use super::super::entities::{
    Aura, Joe, LevelBack, LevelBlocks, Lightning, TransitionCircle, TransitionDirection,
};
use super::super::level::{Layout as LevelLayout, Setting as LevelSetting};
use super::super::{Event, Input};
use super::screen::Screen;

lazy_static! {
    static ref TEXT_COLOR_ACTIVE: Vec3 = vec3(1., 1., 1.);
    static ref TEXT_COLOR_INACTIVE: Vec3 = vec3(0.75, 0.75, 0.75);
}

const MAGNETISM_RADIUS: i32 = 5;
const MAX_VELOCITY: i32 = 20;
const BLOCK_SIZE: i32 = 24;
const TEXT_SIZE: f32 = 18.;

const HINTS: [&str; 5] = [
    "Press SPACE to magnetize Joe!",
    "Avoid touching the spikes!",
    "Pay attention for the bouncing also!",
    "Magnets can attract Joe to any direction!",
    "Attention! Magnets can attract in the wrong direction as well!",
];

#[derive(Debug, Eq, PartialEq)]
enum State {
    Transition,
    StartLevelPause(usize),
    StartLevelHint(usize),
    Playing,
}

pub struct Game {
    // state
    level: usize,
    layout: LevelLayout,
    state: State,

    tick: u8,
    is_joe_active: bool,
    joe_block_x: i32,
    joe_block_y: i32,
    velocity_x: i32,
    velocity_y: i32,
    coll_movement: usize,
    check_coll_circle_x: [i32; 16],
    check_coll_circle_y: [i32; 16],
    coll_x_factor: [i32; 16],
    coll_y_factor: [i32; 16],
    coll_found: [i32; 16],
    potential_movements_x: [i32; 4],
    potential_movements_y: [i32; 4],
    rotation: i32,
    joe_angle: i32,
    joe_position_x: i32,
    joe_position_y: i32,
    empty_neighbours_info: Vec<i8>,

    // visuals
    transition: TransitionCircle,
    transition_on_finish: Event,
    transition_nvertices: u32,
    transition_vertex_buffer: vk::Buffer,
    transition_vertex_buffer_memory: vk::DeviceMemory,
    transition_vertex_buffer_mapped: *mut std::ffi::c_void,

    background_nvertices: u32,
    background_vertex_buffer: vk::Buffer,
    background_vertex_buffer_memory: vk::DeviceMemory,

    tiles_nvertices: u32,
    tiles_vertex_buffer: vk::Buffer,
    tiles_vertex_buffer_memory: vk::DeviceMemory,

    joe_nvertices: usize,
    joe_vertex_buffer: vk::Buffer,
    joe_vertex_buffer_memory: vk::DeviceMemory,

    aura_nvertices: usize,
    aura_vertex_buffer: vk::Buffer,
    aura_vertex_buffer_memory: vk::DeviceMemory,

    lightnings_nvertices: usize,
    lightnings_vertex_buffer: vk::Buffer,
    lightnings_vertex_buffer_memory: vk::DeviceMemory,
    lightnings_vertex_buffer_mapped: *mut std::ffi::c_void,

    text_level_nvertices: u32,
    text_level_offset: u32,
    text_hint_nvertices: u32,
    text_hint_offset: u32,
    text_vertex_buffer: vk::Buffer,
    text_vertex_buffer_memory: vk::DeviceMemory,
}

impl Game {
    pub fn new(
        level: usize,
        layout: LevelLayout,
        vulkan: &Vulkan,
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        sprites_atlas: &SpritesAtlas,
    ) -> Self {
        let setting = match level {
            0..=4 => LevelSetting::Summer,
            5..=19 => LevelSetting::City,
            20..=34 => LevelSetting::Winter,
            _ => LevelSetting::Summer,
        };

        let is_joe_active = false;
        let coll_movement = 0;
        let empty_neighbours_info = Self::fill_empty_neighbours_info(&layout);
        let check_coll_circle_x = Self::get_check_coll_circle_x();
        let check_coll_circle_y = Self::get_check_coll_circle_y();
        let coll_x_factor = Self::get_coll_x_factor();
        let coll_y_factor = Self::get_coll_y_factor();
        let coll_found = [0i32; 16];
        let joe_position_x = layout.spawn_x as i32 * BLOCK_SIZE + 12;
        let joe_position_y = layout.spawn_y as i32 * BLOCK_SIZE + 12;
        let velocity_x = 0;
        let velocity_y = 0;
        let joe_angle = 0;
        let rotation = 0;
        let joe_block_x = joe_position_x / BLOCK_SIZE;
        let joe_block_y = joe_position_y / BLOCK_SIZE;
        let state = State::Transition;

        let transition = TransitionCircle::new(TransitionDirection::Shrinking);
        let transition_on_finish = Event::NoOp;
        let transition_vertices = transition.get_vertices();
        let transition_nvertices = transition_vertices.len() as u32;
        let (
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&transition_vertices);

        let background_vertices = LevelBack::get_vertices(setting, screen, sprites_atlas);
        let background_nvertices = background_vertices.len() as u32;
        let (vertex_buffer, vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&background_vertices);

        let tiles_vertices = LevelBlocks::get_vertices(setting, screen, &layout, sprites_atlas);
        let tiles_nvertices = tiles_vertices.len() as u32;
        let (tiles_vertex_buffer, tiles_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&tiles_vertices);

        let joe_vertices = Joe::get_vertices(vec2(0., 0.), sprites_atlas);
        let joe_nvertices = Joe::get_nvertices();
        let (joe_vertex_buffer, joe_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&joe_vertices);

        let aura_vertices = Aura::get_vertices(vec2(0., 0.));
        let aura_nvertices = aura_vertices.len();
        let (aura_vertex_buffer, aura_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&aura_vertices);

        // Max lightning count is 20
        let max_lightnings = 20;
        let lightnings_max_nvertices = Lightning::get_nvertices() * max_lightnings;
        let mut lightnings_vertices = Vec::with_capacity(lightnings_max_nvertices);
        for _ in 0..lightnings_max_nvertices {
            lightnings_vertices.push(line_pipeline::Vertex::zero());
        }
        let (
            lightnings_vertex_buffer,
            lightnings_vertex_buffer_memory,
            lightnings_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&lightnings_vertices);

        let text_level_offset = 0;
        let text_level_vertices = TextLayout::get_vertices(
            mtsdf_atlas,
            &format!("Level {}", level + 1),
            TEXT_SIZE,
            rect(
                screen.pos(X::Center, Y::TopOffset(screen.size.y / 4.)),
                vec2(screen.size.x - 10., screen.size.y / 2.),
            ),
        );
        let text_level_nvertices = text_level_vertices.len() as u32;
        let text_hint_offset = text_level_nvertices;
        let text_hint_vertices = if level < 5 {
            TextLayout::get_vertices(
                mtsdf_atlas,
                &HINTS[level],
                TEXT_SIZE,
                rect(
                    screen.pos(X::Center, Y::TopOffset(screen.size.y / 4.)),
                    vec2(screen.size.x - 10., screen.size.y),
                ),
            )
        } else {
            Vec::new()
        };
        let text_hint_nvertices = text_hint_vertices.len() as u32;
        let text_vertices = vec![text_level_vertices, text_hint_vertices].concat();
        let (text_vertex_buffer, text_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&text_vertices);

        return Self {
            level,
            layout,

            tick: 0,
            is_joe_active,
            joe_block_x,
            joe_block_y,
            velocity_x,
            velocity_y,
            rotation,
            check_coll_circle_x,
            check_coll_circle_y,
            coll_movement,
            coll_x_factor,
            coll_y_factor,
            coll_found,
            potential_movements_x: [0; 4],
            potential_movements_y: [0; 4],
            empty_neighbours_info,
            joe_position_x,
            joe_position_y,
            joe_angle,
            state,

            transition,
            transition_on_finish,
            transition_nvertices,
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,

            background_nvertices,
            background_vertex_buffer: vertex_buffer,
            background_vertex_buffer_memory: vertex_buffer_memory,

            tiles_nvertices,
            tiles_vertex_buffer,
            tiles_vertex_buffer_memory,

            joe_nvertices,
            joe_vertex_buffer,
            joe_vertex_buffer_memory,

            aura_nvertices,
            aura_vertex_buffer,
            aura_vertex_buffer_memory,

            lightnings_nvertices: 0,
            lightnings_vertex_buffer,
            lightnings_vertex_buffer_memory,
            lightnings_vertex_buffer_mapped,

            text_level_nvertices,
            text_level_offset,
            text_hint_nvertices,
            text_hint_offset,
            text_vertex_buffer,
            text_vertex_buffer_memory,
        };
    }

    fn create_lightnings(&mut self, vulkan: &Vulkan) {
        if !self.is_joe_active {
            return;
        }
        let mut vertices = Vec::new();
        for x in -1 - MAGNETISM_RADIUS..2 + MAGNETISM_RADIUS {
            for y in -2 - MAGNETISM_RADIUS..2 + MAGNETISM_RADIUS {
                let block_x = self.joe_block_x + x;
                let block_y = self.joe_block_y + y;
                if block_x < 0
                    || block_x >= self.layout.width as i32
                    || block_y < 0
                    || block_y >= self.layout.height as i32
                {
                    continue;
                }
                let block_index = self.layout.width as i32 * block_y + block_x;
                let block_type = self.layout.layout[block_index as usize];
                if block_type <= 23 || block_type >= 36 || x.abs() + y.abs() > MAGNETISM_RADIUS {
                    continue;
                }
                vertices.extend(Lightning::get_vertices(
                    vec2(
                        self.joe_position_x as f32 - 12.,
                        self.joe_position_y as f32 - 12.,
                    ),
                    vec2((block_x * BLOCK_SIZE) as f32, (block_y * BLOCK_SIZE) as f32),
                ));
            }
        }
        self.lightnings_nvertices = vertices.len();
        if self.lightnings_nvertices == 0 {
            return;
        }
        vulkan.update_vertex_buffer(self.lightnings_vertex_buffer_mapped, &vertices);
    }

    fn apply_physics(&mut self) {
        for x in -1 - MAGNETISM_RADIUS..2 + MAGNETISM_RADIUS {
            for y in -2 - MAGNETISM_RADIUS..2 + MAGNETISM_RADIUS {
                let block_index: i32 = if self.joe_block_x + x > -1
                    && self.joe_block_x + x < self.layout.width as i32
                    && self.joe_block_y + y > -1
                    && self.joe_block_y + y < self.layout.height as i32
                {
                    self.layout.width as i32 * (self.joe_block_y as i32 + y)
                        + self.joe_block_x as i32
                        + x
                } else {
                    continue;
                };
                let block_id = self.layout.layout[block_index as usize];
                if self.is_joe_active
                    && block_id > 23
                    && block_id < 36
                    && x.abs() + y.abs() < MAGNETISM_RADIUS
                {
                    self.apply_magnetism(block_id as i8, x, y);
                }
            }
        }
        for i in 1..self.potential_movements_x.len() + 1 {
            self.potential_movements_x[i - 1] =
                self.velocity_x * i as i32 / 256 / self.potential_movements_x.len() as i32;
            self.potential_movements_y[i - 1] =
                self.velocity_y * i as i32 / 256 / self.potential_movements_x.len() as i32;
        }
        self.coll_movement = 0;
        let mut coll_detected: bool = false;
        while self.coll_movement < self.potential_movements_x.len() && !coll_detected {
            coll_detected = false;
            for i in 0..16 {
                self.coll_found[i] = self.check_collisions(
                    self.potential_movements_x[self.coll_movement as usize]
                        + self.check_coll_circle_x[i],
                    -self.potential_movements_y[self.coll_movement as usize]
                        + self.check_coll_circle_y[i],
                );
                if self.coll_found[i] != 16 {
                    coll_detected = true;
                }
            }
            if !coll_detected {
                self.coll_movement += 1;
            }
        }
        self.joe_angle += self.rotation;
        if self.joe_angle < 0 {
            self.joe_angle += 64;
        }
        self.joe_angle %= 64;
        if coll_detected {
            self.process_collision();
        }
        self.velocity_y += 96;
        if self.velocity_x > MAX_VELOCITY * 128 {
            self.velocity_x = MAX_VELOCITY * 128;
        }
        if self.velocity_x < -MAX_VELOCITY * 128 {
            self.velocity_x = -MAX_VELOCITY * 128;
        }
        if self.velocity_y > MAX_VELOCITY * 128 {
            self.velocity_y = MAX_VELOCITY * 128;
        }
        if self.velocity_y < -MAX_VELOCITY * 128 {
            self.velocity_y = -MAX_VELOCITY * 128;
        }
        if self.coll_movement > 0 {
            self.joe_position_x += self.potential_movements_x[self.coll_movement - 1];
            self.joe_position_y += self.potential_movements_y[self.coll_movement - 1];
        }
        if self.joe_position_y > 5000 {
            self.lose()
        }
        self.joe_block_x = self.joe_position_x / BLOCK_SIZE;
        self.joe_block_y = self.joe_position_y / BLOCK_SIZE;
    }

    fn win(&mut self) {
        self.state = State::Transition;
        self.transition = TransitionCircle::new(TransitionDirection::Expanding);
        self.transition_on_finish = Event::ShowLevelWin(self.level);
    }

    fn lose(&mut self) {
        self.state = State::Transition;
        self.transition = TransitionCircle::new(TransitionDirection::Expanding);
        self.transition_on_finish = Event::ShowLevelLose(self.level);
    }

    fn apply_magnetism(&mut self, block_id: i8, x: i32, y: i32) {
        match block_id {
            24 => {
                self.velocity_x += 128;
                if y <= 0 {
                    self.velocity_y -= 192;
                } else {
                    self.velocity_y += 64;
                }
            }
            25 => {
                self.velocity_x -= 128;
                if y <= 0 {
                    self.velocity_y -= 192;
                } else {
                    self.velocity_y += 64;
                }
            }
            26 => {
                self.velocity_y -= 192;
                if x < 0 {
                    self.velocity_x -= 128;
                } else {
                    self.velocity_x += 128;
                }
            }
            27 => {
                self.velocity_y += 64;
                if x < 0 {
                    self.velocity_x -= 128;
                } else {
                    self.velocity_x += 128;
                }
            }
            28 | 35 => {
                self.velocity_x += 128;
                self.velocity_y -= 192;
            }
            29 | 34 => {
                self.velocity_x -= 128;
                self.velocity_y -= 192;
            }
            30 | 33 => {
                self.velocity_x -= 128;
                self.velocity_y += 64;
            }
            31 | 32 => {
                self.velocity_x += 128;
                self.velocity_y += 64;
            }
            _ => (),
        }
    }

    fn check_collisions(&mut self, x: i32, y: i32) -> i32 {
        let coll_block_x = (self.joe_position_x + x) / BLOCK_SIZE;
        let coll_block_x_depth = (self.joe_position_x + x) % BLOCK_SIZE;
        let coll_block_y = (self.joe_position_y - y) / BLOCK_SIZE;
        let coll_block_y_depth = (self.joe_position_y - y) % BLOCK_SIZE;
        let coll_block_index = if coll_block_x > -1
            && coll_block_x < self.layout.width as i32
            && coll_block_y > -1
            && coll_block_y < self.layout.height as i32
        {
            self.layout.width as i32 * coll_block_y + coll_block_x
        } else {
            (self.layout.layout.len() + 1) as i32
        };
        let empty_neigh_info =
            if coll_block_index > -1 && coll_block_index < self.layout.layout.len() as i32 {
                self.empty_neighbours_info[coll_block_index as usize]
            } else {
                64
            };
        let coll_block =
            if coll_block_index > -1 && coll_block_index < self.layout.layout.len() as i32 {
                self.layout.layout[coll_block_index as usize]
            } else {
                64
            };
        match coll_block {
            0 => {
                if coll_block_y_depth < BLOCK_SIZE - 2 * coll_block_x_depth {
                    return 7;
                }
                return 16;
            }
            1 => {
                if coll_block_y_depth < coll_block_x_depth * 2 - BLOCK_SIZE {
                    return 1;
                }
                return 16;
            }
            2 => {
                if coll_block_y_depth < 2 * BLOCK_SIZE - 2 * coll_block_x_depth {
                    return 7;
                }
                return 16;
            }
            3 => {
                if coll_block_y_depth < coll_block_x_depth * 2 {
                    return 1;
                }
                return 16;
            }
            4 => {
                if coll_block_y_depth > coll_block_x_depth * 2 - BLOCK_SIZE {
                    return 9;
                }
                return 16;
            }
            5 => {
                if coll_block_y_depth > BLOCK_SIZE - 2 * coll_block_x_depth {
                    return 15;
                }
                return 16;
            }
            6 => {
                if coll_block_y_depth > coll_block_x_depth * 2 {
                    return 9;
                }
                return 16;
            }
            7 => {
                if coll_block_y_depth > 2 * BLOCK_SIZE - 2 * coll_block_x_depth {
                    return 15;
                }
                return 16;
            }
            8 => {
                if coll_block_y_depth < BLOCK_SIZE - coll_block_x_depth / 2 {
                    return 5;
                }
                return 16;
            }
            9 => {
                if coll_block_y_depth < BLOCK_SIZE / 2 - coll_block_x_depth / 2 {
                    return 5;
                }
                return 16;
            }
            10 => {
                if coll_block_y_depth < coll_block_x_depth / 2 {
                    return 3;
                }
                return 16;
            }
            11 => {
                if coll_block_y_depth < BLOCK_SIZE / 2 + coll_block_x_depth / 2 {
                    return 3;
                }
                return 16;
            }
            12 | 28 | 30 => {
                if coll_block_y_depth < BLOCK_SIZE - coll_block_x_depth {
                    self.rotation = 4;
                    return 6;
                }
                return 16;
            }
            13 | 29 | 31 => {
                if coll_block_y_depth < coll_block_x_depth {
                    self.rotation = -4;
                    return 2;
                }
                return 16;
            }
            14 | 15 | 22 | 23 | 24 | 25 | 26 | 27 | 36 | 37 | 38 | 39 | 54 | 55 => {
                match empty_neigh_info {
                    -43 => {
                        // left and bottom nghbrs are empty
                        if self.joe_position_x < coll_block_x * BLOCK_SIZE {
                            return 0;
                        }
                        return 4;
                    }
                    -41 => {
                        // right and bottom nghbrs are empty
                        if self.joe_position_x > (coll_block_x + 1) * BLOCK_SIZE {
                            return 8;
                        }
                        return 4;
                    }
                    -23 => {
                        // left and up nghbrs are empty
                        if self.joe_position_x < coll_block_x * BLOCK_SIZE {
                            return 0;
                        }
                        return 12;
                    }
                    -21 => {
                        // right and up nghbrs are empty
                        if self.joe_position_x > (coll_block_x + 1) * BLOCK_SIZE {
                            return 8;
                        }
                        return 12;
                    }
                    -4 => {
                        // bottom nghbr is empty
                        if self.velocity_x > 0 && self.velocity_x < 256 {
                            self.rotation = 1;
                        }
                        if self.velocity_x >= 256 && self.velocity_x < 512 {
                            self.rotation = 2;
                        }
                        if self.velocity_x >= 512 {
                            self.rotation = 4;
                        }
                        if self.velocity_x < 0 && self.velocity_x > -256 {
                            self.rotation = -1;
                        }
                        if self.velocity_x <= -256 && self.velocity_x > -512 {
                            self.rotation = -2;
                        }
                        if self.velocity_x <= -512 {
                            self.rotation = -4;
                        }
                        return 4;
                    }
                    -3 => {
                        // left nghbr is empty
                        self.rotation = -1 * self.rotation;
                        return 0;
                    }
                    -2 => {
                        // up nghbr is empty
                        if 0 < self.velocity_x && self.velocity_x < 256 {
                            self.rotation = 1;
                        }
                        if 256 <= self.velocity_x && self.velocity_x < 512 {
                            self.rotation = 2;
                        }
                        if 512 <= self.velocity_x {
                            self.rotation = 4;
                        }
                        if -256 < self.velocity_x && self.velocity_x < 0 {
                            self.rotation = -1;
                        }
                        if -512 < self.velocity_x && self.velocity_x <= -256 {
                            self.rotation = -2;
                        }
                        if self.velocity_x <= -512 {
                            self.rotation = -4;
                        }
                        return 12;
                    }
                    -1 => {
                        // right nghbr is empty
                        self.rotation = -1 * self.rotation;
                        return 8;
                    }
                    _ => return 16,
                }
            }
            16 => {
                if coll_block_y_depth > coll_block_x_depth / 2 {
                    return 11;
                }
                return 16;
            }
            17 => {
                if coll_block_y_depth > coll_block_x_depth / 2 + BLOCK_SIZE / 2 {
                    return 11;
                }
                return 16;
            }
            18 => {
                if coll_block_y_depth > BLOCK_SIZE - coll_block_x_depth / 2 {
                    return 13;
                }
                return 16;
            }
            19 => {
                if coll_block_y_depth > BLOCK_SIZE / 2 - coll_block_x_depth / 2 {
                    return 13;
                }
                return 16;
            }
            20 | 32 | 34 => {
                if coll_block_y_depth > coll_block_x_depth {
                    self.rotation = 4;
                    return 10;
                }
                return 16;
            }
            21 | 33 | 35 => {
                if coll_block_y_depth > BLOCK_SIZE - coll_block_x_depth {
                    self.rotation = -4;
                    return 14;
                }
                return 16;
            }
            40 | 41 | 42 | 43 => {
                self.lose();
                return 16;
            }
            44 => {
                if coll_block_y_depth < BLOCK_SIZE - coll_block_x_depth {
                    self.lose();
                }
                return 16;
            }
            45 => {
                if coll_block_y_depth < coll_block_x_depth {
                    self.lose();
                }
                return 16;
            }
            46 => {
                if coll_block_y_depth > coll_block_x_depth {
                    self.lose();
                }
                return 16;
            }
            47 => {
                if coll_block_y_depth > BLOCK_SIZE - coll_block_x_depth {
                    self.lose();
                }
                return 16;
            }
            63 => {
                self.win();
                return 16;
            }
            48 | 49 | 50 | 51 | 52 | 53 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | _ => return 16,
        }
    }

    fn fill_empty_neighbours_info(layout: &LevelLayout) -> Vec<i8> {
        // 1 - right
        // 2 - up
        // 3 - left
        // 4 - bottom
        let level_layout_tiles_count = layout.layout.len();
        let mut empty_neighbours_info = vec![0; level_layout_tiles_count];
        for i in 0..level_layout_tiles_count {
            empty_neighbours_info[i] = layout.layout[i] as i8;
        }
        for i in 0..level_layout_tiles_count {
            if Self::is_collide_block(layout.layout[i]) {
                // if not the last (right bottom) block
                if i < layout.layout.len() - 1 {
                    if !Self::is_collide_block(layout.layout[i + 1]) {
                        empty_neighbours_info[i] = -1; // right nghbr is empty
                    }
                    // if not the top row
                    if i > layout.width
                        && !Self::is_collide_block(layout.layout[i + 1])
                        && !Self::is_collide_block(layout.layout[i - layout.width])
                    {
                        empty_neighbours_info[i] = -12; // right and up nghbrs are empty
                    }
                    // if not bottom
                    if i < layout.layout.len() - layout.width
                        && !Self::is_collide_block(layout.layout[i + 1])
                        && !Self::is_collide_block(layout.layout[i + layout.width])
                    {
                        empty_neighbours_info[i] = -14; // right and bottom nghbrs are empty
                    }
                }
                // if not the first (left top) block
                if i > 0 {
                    if !Self::is_collide_block(layout.layout[i - 1]) {
                        empty_neighbours_info[i] = -3; // left nghbr is empty
                    }
                    if i > layout.width
                        && !Self::is_collide_block(layout.layout[i - 1])
                        && !Self::is_collide_block(layout.layout[i - layout.width])
                    {
                        empty_neighbours_info[i] = -32; // left and up nghbrs are empty
                    }
                    if i < layout.layout.len() - layout.width
                        && !Self::is_collide_block(layout.layout[i - 1])
                        && !Self::is_collide_block(layout.layout[i + layout.width])
                    {
                        empty_neighbours_info[i] = -34; // left and bottom nghbrs are empty
                    }
                }
                // if not the first row (top) block
                if i > layout.width {
                    if !Self::is_collide_block(layout.layout[i - layout.width]) {
                        empty_neighbours_info[i] = -2; // up nghbr is empty
                    }
                    if i > 0
                        && !Self::is_collide_block(layout.layout[i - layout.width])
                        && !Self::is_collide_block(layout.layout[i - 1])
                    {
                        empty_neighbours_info[i] = -23; // left and up nghbrs are empty
                    }
                    if i < layout.layout.len() - 1
                        && !Self::is_collide_block(layout.layout[i - layout.width])
                        && !Self::is_collide_block(layout.layout[i + 1])
                    {
                        empty_neighbours_info[i] = -21; // right and up nghbrs are empty
                    }
                }
                // if not the last row (bottom) block
                if i < layout.layout.len() - 1 - layout.width {
                    if !Self::is_collide_block(layout.layout[i + layout.width]) {
                        empty_neighbours_info[i] = -4; // bottom nghbr is empty
                    }
                    if i > 0
                        && !Self::is_collide_block(layout.layout[i + layout.width])
                        && !Self::is_collide_block(layout.layout[i - 1])
                    {
                        empty_neighbours_info[i] = -43; // left and bottom nghbrs are empty
                    }
                    if i < layout.layout.len() - 1
                        && !Self::is_collide_block(layout.layout[i + layout.width])
                        && !Self::is_collide_block(layout.layout[i + 1])
                    {
                        empty_neighbours_info[i] = -41; // right and bottom nghbrs are empty
                    }
                }
                if empty_neighbours_info[i] > 0 {
                    empty_neighbours_info[i] = -2; // up block is empty
                }
            }
        }
        return empty_neighbours_info;
    }

    pub fn is_collide_block(tile_id: u8) -> bool {
        if tile_id < 48 {
            return true;
        } else if tile_id != 54 && tile_id != 55 {
            if tile_id == 63 {
                return true;
            } else {
                return false;
            }
        } else {
            return true;
        }
    }

    fn get_check_coll_circle_x() -> [i32; 16] {
        let mut check_coll_circle_x = [0; 16];
        check_coll_circle_x[0] = 128 * MAX_VELOCITY >> 8;
        check_coll_circle_x[1] = 118 * MAX_VELOCITY >> 8;
        check_coll_circle_x[2] = 90 * MAX_VELOCITY >> 8;
        check_coll_circle_x[3] = 49 * MAX_VELOCITY >> 8;
        check_coll_circle_x[4] = 0 * MAX_VELOCITY >> 8;
        check_coll_circle_x[5] = -49 * MAX_VELOCITY >> 8;
        check_coll_circle_x[6] = -90 * MAX_VELOCITY >> 8;
        check_coll_circle_x[7] = -118 * MAX_VELOCITY >> 8;
        check_coll_circle_x[8] = -128 * MAX_VELOCITY >> 8;
        check_coll_circle_x[9] = -118 * MAX_VELOCITY >> 8;
        check_coll_circle_x[10] = -90 * MAX_VELOCITY >> 8;
        check_coll_circle_x[11] = -49 * MAX_VELOCITY >> 8;
        check_coll_circle_x[12] = -0 * MAX_VELOCITY >> 8;
        check_coll_circle_x[13] = 49 * MAX_VELOCITY >> 8;
        check_coll_circle_x[14] = 90 * MAX_VELOCITY >> 8;
        check_coll_circle_x[15] = 118 * MAX_VELOCITY >> 8;
        return check_coll_circle_x;
    }

    fn get_check_coll_circle_y() -> [i32; 16] {
        let mut check_coll_circle_y = [0; 16];
        check_coll_circle_y[0] = 0 * MAX_VELOCITY >> 8;
        check_coll_circle_y[1] = 49 * MAX_VELOCITY >> 8;
        check_coll_circle_y[2] = 90 * MAX_VELOCITY >> 8;
        check_coll_circle_y[3] = 118 * MAX_VELOCITY >> 8;
        check_coll_circle_y[4] = 128 * MAX_VELOCITY >> 8;
        check_coll_circle_y[5] = 118 * MAX_VELOCITY >> 8;
        check_coll_circle_y[6] = 90 * MAX_VELOCITY >> 8;
        check_coll_circle_y[7] = 49 * MAX_VELOCITY >> 8;
        check_coll_circle_y[8] = 0 * MAX_VELOCITY >> 8;
        check_coll_circle_y[9] = -49 * MAX_VELOCITY >> 8;
        check_coll_circle_y[10] = -90 * MAX_VELOCITY >> 8;
        check_coll_circle_y[11] = -118 * MAX_VELOCITY >> 8;
        check_coll_circle_y[12] = -128 * MAX_VELOCITY >> 8;
        check_coll_circle_y[13] = -118 * MAX_VELOCITY >> 8;
        check_coll_circle_y[14] = -90 * MAX_VELOCITY >> 8;
        check_coll_circle_y[15] = -49 * MAX_VELOCITY >> 8;
        return check_coll_circle_y;
    }

    fn get_coll_x_factor() -> [i32; 16] {
        let mut coll_x_factor = [0; 16];
        coll_x_factor[0] = -256;
        coll_x_factor[1] = -236;
        coll_x_factor[2] = -181;
        coll_x_factor[3] = -98;
        coll_x_factor[4] = 0;
        coll_x_factor[5] = 98;
        coll_x_factor[6] = 181;
        coll_x_factor[7] = 236;
        coll_x_factor[8] = 256;
        coll_x_factor[9] = 236;
        coll_x_factor[10] = 181;
        coll_x_factor[11] = 98;
        coll_x_factor[12] = 0;
        coll_x_factor[13] = -98;
        coll_x_factor[14] = -181;
        coll_x_factor[15] = -236;
        return coll_x_factor;
    }

    fn get_coll_y_factor() -> [i32; 16] {
        let mut coll_y_factor = [0; 16];
        coll_y_factor[0] = 0;
        coll_y_factor[1] = 98;
        coll_y_factor[2] = 181;
        coll_y_factor[3] = 236;
        coll_y_factor[4] = 256;
        coll_y_factor[5] = 236;
        coll_y_factor[6] = 181;
        coll_y_factor[7] = 98;
        coll_y_factor[8] = 0;
        coll_y_factor[9] = -98;
        coll_y_factor[10] = -181;
        coll_y_factor[11] = -236;
        coll_y_factor[12] = -256;
        coll_y_factor[13] = -236;
        coll_y_factor[14] = -181;
        coll_y_factor[15] = -98;
        return coll_y_factor;
    }

    fn process_collision(&mut self) {
        let mut processed_colls = [0; 16];
        let mut next_coll_index = 0;
        for i in 0..16 {
            let mut coll_found = false;
            if self.coll_found[i] < 16 {
                let mut j = 0;
                while j < next_coll_index && processed_colls[j] != self.coll_found[i] {
                    j += 1;
                }
                if j == next_coll_index {
                    coll_found = true;
                    processed_colls[next_coll_index] = self.coll_found[i];
                    next_coll_index += 1;
                }
            }
            if coll_found {
                let var6 = (self.velocity_x * self.coll_x_factor[self.coll_found[i] as usize]
                    + self.velocity_y * self.coll_y_factor[self.coll_found[i] as usize])
                    / 256;
                if var6 < 0 {
                    let var4 = var6 * self.coll_x_factor[self.coll_found[i] as usize];
                    let var5 = var6 * self.coll_y_factor[self.coll_found[i] as usize];
                    self.velocity_x -= 448 * var4 / 65536;
                    self.velocity_y -= 448 * var5 / 65536;
                } else {
                    self.joe_position_x -=
                        self.check_coll_circle_x[self.coll_found[i] as usize] / 3;
                    self.joe_position_y +=
                        self.check_coll_circle_y[self.coll_found[i] as usize] / 3;
                }
            }
        }
    }
}

impl Screen for Game {
    fn update(&mut self, vulkan: &Vulkan, _screen: Rectangle) -> Event {
        self.tick = (self.tick + 1) % 2;
        match self.state {
            State::Transition => {
                self.create_lightnings(vulkan);
                self.transition.update();
                if self.transition.is_complete() {
                    if self.transition_on_finish == Event::NoOp {
                        self.state = State::StartLevelPause(10);
                    }
                    return self.transition_on_finish;
                } else {
                    vulkan.update_vertex_buffer(
                        self.transition_vertex_buffer_mapped,
                        &self.transition.get_vertices(),
                    );
                }
                return Event::NoOp;
            }
            State::StartLevelPause(ticks) => {
                self.state = if ticks == 0 {
                    if self.level < 5 {
                        State::StartLevelHint(60)
                    } else {
                        State::Playing
                    }
                } else {
                    State::StartLevelPause(ticks - 1)
                };
                return Event::NoOp;
            }
            State::StartLevelHint(ticks) => {
                self.state = if ticks == 0 {
                    State::Playing
                } else {
                    State::StartLevelHint(ticks - 1)
                };
                self.apply_physics();
                self.create_lightnings(vulkan);
                return Event::NoOp;
            }
            State::Playing => {
                self.apply_physics();
                self.create_lightnings(vulkan);
                return Event::NoOp;
            }
        }
    }

    fn process_input(
        &mut self,
        _vulkan: &Vulkan,
        _screen: Rectangle,
        _mtsdf_atlas: &MtsdfAtlas,
        input: Input,
    ) -> Event {
        match self.state {
            State::Transition => {
                return Event::NoOp;
            }
            State::StartLevelPause(_) => {
                return Event::NoOp;
            }
            State::Playing | State::StartLevelHint(_) => {
                match input {
                    Input::SelectPress => {
                        self.is_joe_active = true;
                    }
                    Input::SelectRelease => {
                        self.is_joe_active = false;
                    }
                    Input::Back => {
                        return Event::ShowPause(self.level);
                    }
                    _ => {}
                }
                return Event::NoOp;
            }
        }
    }

    fn write_commands(
        &self,
        vulkan: &Vulkan,
        _screen: Rectangle,
        world_to_screen: Mat4,
        sprites_descriptor_set: vk::DescriptorSet,
        mtsdf_descriptor_set: vk::DescriptorSet,
    ) {
        unsafe {
            // background
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
            );
            vulkan.virtual_device.cmd_bind_descriptor_sets(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline_layout,
                0,
                &[sprites_descriptor_set],
                &[],
            );
            let push_constants = texture_pipeline::pushc(translate(
                &world_to_screen,
                &vec3(
                    -self.joe_position_x as f32 / 4.,
                    -self.joe_position_y as f32 / 4.,
                    0.,
                ),
            ));
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.texture_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.background_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.background_nvertices,
                1,
                0,
                0,
            );
            // tiles
            let push_constants = texture_pipeline::pushc(translate(
                &world_to_screen,
                &vec3(
                    -self.joe_position_x as f32 + 12.,
                    -self.joe_position_y as f32 + 12.,
                    0.,
                ),
            ));
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.texture_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.tiles_vertex_buffer],
                &[0],
            );
            vulkan
                .virtual_device
                .cmd_draw(vulkan.command_buffer, self.tiles_nvertices, 1, 0, 0);
            //lightnings
            if self.is_joe_active {
                vulkan.virtual_device.cmd_bind_pipeline(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.line_pipeline,
                );
                vulkan.virtual_device.cmd_bind_vertex_buffers(
                    vulkan.command_buffer,
                    0,
                    &[self.lightnings_vertex_buffer],
                    &[0],
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.lightnings_nvertices as u32,
                    1,
                    0,
                    0,
                );
            }
            // aura
            let push_constants = color_pipeline::pushc(world_to_screen);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.color_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                push_constants.as_bytes(),
            );
            if self.is_joe_active {
                vulkan.virtual_device.cmd_bind_pipeline(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.color_pipeline,
                );
                vulkan.virtual_device.cmd_bind_vertex_buffers(
                    vulkan.command_buffer,
                    0,
                    &[self.aura_vertex_buffer],
                    &[0],
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.aura_nvertices as u32,
                    1,
                    0,
                    0,
                );
            }
            // joe
            // push constants are the same
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
            );
            vulkan.virtual_device.cmd_bind_descriptor_sets(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline_layout,
                0,
                &[sprites_descriptor_set],
                &[],
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.joe_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.joe_nvertices as u32,
                1,
                Joe::get_offset(self.joe_angle as u32),
                0,
            );
            // text with level number
            if let State::StartLevelPause(_) = self.state {
                vulkan.virtual_device.cmd_bind_pipeline(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.text_pipeline,
                );
                vulkan.virtual_device.cmd_bind_descriptor_sets(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.text_pipeline_layout,
                    0,
                    &[mtsdf_descriptor_set],
                    &[],
                );
                let push_constants = text_pipeline::pushc(
                    world_to_screen,
                    if self.tick % 2 == 0 {
                        *TEXT_COLOR_INACTIVE
                    } else {
                        *TEXT_COLOR_ACTIVE
                    },
                );
                vulkan.virtual_device.cmd_push_constants(
                    vulkan.command_buffer,
                    vulkan.text_pipeline_layout,
                    vk::ShaderStageFlags::VERTEX,
                    0,
                    push_constants.as_bytes(),
                );
                vulkan.virtual_device.cmd_bind_vertex_buffers(
                    vulkan.command_buffer,
                    0,
                    &[self.text_vertex_buffer],
                    &[0],
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.text_level_nvertices,
                    1,
                    self.text_level_offset,
                    0,
                );
            }
            // text with a hint
            if let State::StartLevelHint(_) = self.state {
                vulkan.virtual_device.cmd_bind_pipeline(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.text_pipeline,
                );
                vulkan.virtual_device.cmd_bind_descriptor_sets(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.text_pipeline_layout,
                    0,
                    &[mtsdf_descriptor_set],
                    &[],
                );
                let push_constants = text_pipeline::pushc(
                    world_to_screen,
                    if self.tick % 2 == 0 {
                        *TEXT_COLOR_INACTIVE
                    } else {
                        *TEXT_COLOR_ACTIVE
                    },
                );
                vulkan.virtual_device.cmd_push_constants(
                    vulkan.command_buffer,
                    vulkan.text_pipeline_layout,
                    vk::ShaderStageFlags::VERTEX,
                    0,
                    push_constants.as_bytes(),
                );
                vulkan.virtual_device.cmd_bind_vertex_buffers(
                    vulkan.command_buffer,
                    0,
                    &[self.text_vertex_buffer],
                    &[0],
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.text_hint_nvertices,
                    1,
                    self.text_hint_offset,
                    0,
                );
            }
            // transition
            // push constants are the same (kind of)
            if self.state == State::Transition {
                vulkan.virtual_device.cmd_bind_pipeline(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.color_pipeline,
                );
                vulkan.virtual_device.cmd_bind_vertex_buffers(
                    vulkan.command_buffer,
                    0,
                    &[self.transition_vertex_buffer],
                    &[0],
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.transition_nvertices,
                    1,
                    0,
                    0,
                );
            }
        }
    }

    fn destroy(&mut self, vulkan: &Vulkan) {
        unsafe {
            vulkan.virtual_device.device_wait_idle().unwrap();
            vulkan
                .virtual_device
                .destroy_buffer(self.background_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.background_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.tiles_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.tiles_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.joe_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.joe_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.aura_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.aura_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.lightnings_vertex_buffer, None);
            vulkan
                .virtual_device
                .unmap_memory(self.lightnings_vertex_buffer_memory);
            vulkan
                .virtual_device
                .free_memory(self.lightnings_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.transition_vertex_buffer, None);
            vulkan
                .virtual_device
                .unmap_memory(self.transition_vertex_buffer_memory);
            vulkan
                .virtual_device
                .free_memory(self.transition_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.text_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.text_vertex_buffer_memory, None);
        }
    }
}
