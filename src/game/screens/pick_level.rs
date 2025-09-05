use std::cmp::max;

use ash::vk;
use glm::{translate, vec2, vec3, Mat4, Vec2, Vec3};
use lazy_static::lazy_static;

use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::color_pipeline;
use crate::vulkan::text_pipeline;
use crate::vulkan::texture_pipeline;
use crate::MtsdfAtlas;
use crate::SpritesAtlas;
use crate::TextLayout;
use crate::Vulkan;

use super::super::entities::{
    Arrows, Aura, Joe, Lightning, MenuBack, MenuTitle, TransitionCircle, TransitionDirection,
};
use super::super::{Event, Input};
use super::main_menu::MenuOption;
use super::screen::Screen;

lazy_static! {
    static ref LEVEL_COLOR_ACTIVE: Vec3 = vec3(1., 1., 1.);
    static ref LEVEL_COLOR_INACTIVE: Vec3 = vec3(0.5, 0.5, 0.5);
    static ref LEVEL_RECT_SIZE: Vec2 = vec2(240., 24.);
    static ref NAVIGATION_TEXT_COLOR: Vec3 = vec3(1., 1., 1.);
    static ref NAVIGATION_TEXT_RECT_SIZE: Vec2 = vec2(200., 14.);
}

const LEVELS_COUNT: usize = 50;
const LEVELS_SHOWN: usize = 4;
const ARROW_UP_TOP_OFFSET: f32 = 110.;
const ARROW_DOWN_TOP_OFFSET: f32 = 220.;
const FIRST_LEVEL_TOP_OFFSET: f32 = 132.;
const LEVEL_TEXT_SIZE: f32 = 18.;
const NAVIGATION_TEXT_SIZE: f32 = 10.;

#[derive(Debug, Eq, PartialEq)]
enum State {
    Transition,
    Idle,
}

pub struct PickLevel {
    state: State,
    tick: usize,
    current_level: usize,
    last_open_level: usize,
    scroll: usize,

    background_nvertices: u32,
    background_vertex_buffer: vk::Buffer,
    background_vertex_buffer_memory: vk::DeviceMemory,

    joes_nvertices: u32,
    joes_vertex_buffer: vk::Buffer,
    joes_vertex_buffer_memory: vk::DeviceMemory,

    auras_nvertices: u32,
    auras_vertex_buffer: vk::Buffer,
    auras_vertex_buffer_memory: vk::DeviceMemory,

    lightning_nvertices: u32,
    lightning_vertex_buffer: vk::Buffer,
    lightning_vertex_buffer_memory: vk::DeviceMemory,
    lightning_vertex_buffer_mapped: *mut std::ffi::c_void,

    levels_offests: Vec<u32>,
    levels_vertices_number: Vec<u32>,
    levels_vertex_buffer: vk::Buffer,
    levels_vertex_buffer_memory: vk::DeviceMemory,

    navigation_vertices_number: u32,
    navigation_vertex_buffer: vk::Buffer,
    navigation_vertex_buffer_memory: vk::DeviceMemory,

    arrows_vertex_buffer: vk::Buffer,
    arrows_vertex_buffer_memory: vk::DeviceMemory,

    transition: TransitionCircle,
    transition_vertex_buffer: vk::Buffer,
    transition_vertex_buffer_memory: vk::DeviceMemory,
    transition_vertex_buffer_mapped: *mut std::ffi::c_void,
}

impl PickLevel {
    pub fn new(
        current_level: usize,
        last_open_level: usize,
        vulkan: &Vulkan,
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        sprites_atlas: &SpritesAtlas,
    ) -> Self {
        let state = State::Idle;
        let tick = 0;
        let scroll = max(0i32, current_level as i32 - LEVELS_SHOWN as i32) as usize;

        // Static background
        let background_vertices = vec![
            MenuBack::get_vertices(screen, sprites_atlas),
            MenuTitle::get_vertices(screen, sprites_atlas),
        ]
        .concat();
        let (background_vertex_buffer, background_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&background_vertices);

        // Highlight
        let highlight_left_pivot =
            screen.pos(X::LeftOffset(24.), Y::TopOffset(FIRST_LEVEL_TOP_OFFSET));
        let highlight_right_pivot =
            screen.pos(X::RightOffset(24.), Y::TopOffset(FIRST_LEVEL_TOP_OFFSET));

        let mut joe_left_vertices = Joe::get_vertices(highlight_left_pivot, sprites_atlas);
        joe_left_vertices.truncate(Joe::get_nvertices());
        let mut joe_right_vertices = Joe::get_vertices(highlight_right_pivot, sprites_atlas);
        joe_right_vertices.truncate(Joe::get_nvertices());
        let joes_vertices = vec![joe_left_vertices, joe_right_vertices].concat();
        let (joes_vertex_buffer, joes_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&joes_vertices);

        let aura_left_vertices = Aura::get_vertices(highlight_left_pivot);
        let aura_right_vertices = Aura::get_vertices(highlight_right_pivot);
        let auras_vertices = vec![aura_left_vertices, aura_right_vertices].concat();
        let (auras_vertex_buffer, auras_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&auras_vertices);

        let lightning_vertices =
            Lightning::get_vertices(highlight_left_pivot, highlight_right_pivot);
        let (
            lightning_vertex_buffer,
            lightning_vertex_buffer_memory,
            lightning_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&lightning_vertices);

        // Levels
        let mut levels_vertices: Vec<text_pipeline::Vertex> = Vec::new();
        let mut levels_offests = Vec::new();
        let mut offset = 0;
        let mut levels_vertices_number = Vec::new();
        for i in 0..LEVELS_COUNT {
            let level_vertices = TextLayout::get_vertices(
                mtsdf_atlas,
                &format!("Level {}", i + 1),
                LEVEL_TEXT_SIZE,
                Self::get_level_rect(screen, i),
            );
            levels_offests.push(offset as u32);
            levels_vertices_number.push(level_vertices.len() as u32);
            offset += level_vertices.len() as u32;
            levels_vertices.extend(level_vertices);
        }
        let (levels_vertex_buffer, levels_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&levels_vertices);

        // Navigation text
        let navigation_vertices = vec![
            TextLayout::get_vertices(
                mtsdf_atlas,
                "[ESC] Main Menu",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::LeftOffset(53.), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
            TextLayout::get_vertices(
                mtsdf_atlas,
                "Start [ENTER]",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::RightOffset(41.5), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
        ]
        .concat();
        let (navigation_vertex_buffer, navigation_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&navigation_vertices);

        // Arrows
        let arrows_vertices = Arrows::get_vertices(
            screen.pos(X::Center, Y::TopOffset(ARROW_UP_TOP_OFFSET)),
            screen.pos(X::Center, Y::TopOffset(ARROW_DOWN_TOP_OFFSET)),
            sprites_atlas,
        );
        let (arrows_vertex_buffer, arrows_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&arrows_vertices);

        // Transition circle
        let transition = TransitionCircle::new(TransitionDirection::Expanding);
        let transition_vertices = transition.get_vertices();
        let (
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&transition_vertices);

        return Self {
            state,
            tick,
            current_level,
            last_open_level,
            scroll,

            background_nvertices: background_vertices.len() as u32,
            background_vertex_buffer,
            background_vertex_buffer_memory,

            joes_nvertices: joes_vertices.len() as u32,
            joes_vertex_buffer,
            joes_vertex_buffer_memory,

            auras_nvertices: auras_vertices.len() as u32,
            auras_vertex_buffer,
            auras_vertex_buffer_memory,

            lightning_nvertices: lightning_vertices.len() as u32,
            lightning_vertex_buffer,
            lightning_vertex_buffer_memory,
            lightning_vertex_buffer_mapped,

            levels_offests,
            levels_vertices_number,
            levels_vertex_buffer,
            levels_vertex_buffer_memory,

            navigation_vertices_number: navigation_vertices.len() as u32,
            navigation_vertex_buffer,
            navigation_vertex_buffer_memory,

            arrows_vertex_buffer,
            arrows_vertex_buffer_memory,

            transition,
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,
        };
    }

    pub fn can_scroll_up(&self) -> bool {
        return self.scroll > 0;
    }

    pub fn can_scroll_down(&self) -> bool {
        return self.scroll + LEVELS_SHOWN < self.last_open_level + 1;
    }

    fn get_level_rect(screen: Rectangle, i: usize) -> Rectangle {
        return rect(
            screen.pos(
                X::Center,
                Y::TopOffset(FIRST_LEVEL_TOP_OFFSET + LEVEL_RECT_SIZE.y * i as f32),
            ),
            *LEVEL_RECT_SIZE,
        );
    }
}

impl Screen for PickLevel {
    fn update(&mut self, vulkan: &Vulkan, screen: Rectangle) -> Event {
        self.tick = (self.tick + 1) % 2;
        // highlight
        let highlight_left_pivot =
            screen.pos(X::LeftOffset(24.), Y::TopOffset(FIRST_LEVEL_TOP_OFFSET));
        let highlight_right_pivot =
            screen.pos(X::RightOffset(24.), Y::TopOffset(FIRST_LEVEL_TOP_OFFSET));
        let lightning_vertices =
            Lightning::get_vertices(highlight_left_pivot, highlight_right_pivot);
        vulkan.update_vertex_buffer(self.lightning_vertex_buffer_mapped, &lightning_vertices);
        // transition
        if let State::Transition = self.state {
            self.transition.update();
            if self.transition.is_complete() {
                return Event::StartLevel(self.current_level);
            } else {
                vulkan.update_vertex_buffer(
                    self.transition_vertex_buffer_mapped,
                    &self.transition.get_vertices(),
                );
            }
            return Event::NoOp;
        }
        return Event::NoOp;
    }

    fn process_input(
        &mut self,
        _vulkan: &Vulkan,
        _screen: Rectangle,
        _mtsdf_atlas: &MtsdfAtlas,
        input: Input,
    ) -> Event {
        return match self.state {
            State::Transition => Event::NoOp,
            State::Idle => match input {
                Input::Up => {
                    if self.current_level > 0 {
                        self.current_level -= 1;
                        if self.current_level < self.scroll {
                            self.scroll -= 1;
                        }
                    }
                    Event::NoOp
                }
                Input::Down => {
                    if self.current_level < self.last_open_level {
                        self.current_level += 1;
                        if self.current_level >= self.scroll + LEVELS_SHOWN {
                            self.scroll += 1;
                        }
                    }
                    Event::NoOp
                }
                Input::SelectPress => {
                    self.state = State::Transition;
                    Event::NoOp
                }
                Input::Back => Event::ShowMainMenu(MenuOption::StartGame),
                _ => Event::NoOp,
            },
        };
    }

    fn write_commands(
        &self,
        vulkan: &Vulkan,
        screen: Rectangle,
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
            let sprites_push_constants = texture_pipeline::pushc(world_to_screen);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.texture_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                sprites_push_constants.as_bytes(),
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
            // highlight
            let highlight_top_offset =
                Self::get_level_rect(screen, self.current_level as usize + 1 - self.scroll)
                    .pos
                    .y
                    + 3.;
            let highlight_push_constants = color_pipeline::pushc(translate(
                &world_to_screen,
                &vec3(0., highlight_top_offset, 0.),
            ));
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.line_pipeline,
            );
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.line_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                highlight_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.lightning_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.lightning_nvertices as u32,
                1,
                0,
                0,
            );
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.color_pipeline,
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.auras_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.auras_nvertices as u32,
                1,
                0,
                0,
            );
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
            );
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.joes_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.joes_nvertices as u32,
                1,
                0,
                0,
            );
            // arrows
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.arrows_vertex_buffer],
                &[0],
            );
            let arrows_push_constants = texture_pipeline::pushc(translate(
                &world_to_screen,
                &vec3(0., self.tick as f32 * 2., 0.),
            ));
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.texture_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                arrows_push_constants.as_bytes(),
            );
            if self.can_scroll_up() {
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    Arrows::get_nvertices() as u32,
                    1,
                    0,
                    0,
                );
            }
            if self.can_scroll_down() {
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    Arrows::get_nvertices() as u32,
                    1,
                    Arrows::get_nvertices() as u32,
                    0,
                );
            }
            // levels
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
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.levels_vertex_buffer],
                &[0],
            );
            let levels_translation_matrix = &vec3(0., -24. * self.scroll as f32, 0.);
            for i in self.scroll..(self.scroll + LEVELS_SHOWN) {
                let levels_push_constants = text_pipeline::pushc(
                    translate(&world_to_screen, &levels_translation_matrix),
                    if i == self.current_level {
                        *LEVEL_COLOR_ACTIVE
                    } else {
                        *LEVEL_COLOR_INACTIVE
                    },
                );
                vulkan.virtual_device.cmd_push_constants(
                    vulkan.command_buffer,
                    vulkan.text_pipeline_layout,
                    vk::ShaderStageFlags::VERTEX,
                    0,
                    levels_push_constants.as_bytes(),
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.levels_vertices_number[i],
                    1,
                    self.levels_offests[i],
                    0,
                );
            }
            // navigation text
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.navigation_vertex_buffer],
                &[0],
            );
            let navigation_text_push_constants =
                text_pipeline::pushc(world_to_screen, *NAVIGATION_TEXT_COLOR);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                navigation_text_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.navigation_vertices_number,
                1,
                0,
                0,
            );
            // transition
            if self.state == State::Transition {
                vulkan.virtual_device.cmd_bind_pipeline(
                    vulkan.command_buffer,
                    vk::PipelineBindPoint::GRAPHICS,
                    vulkan.color_pipeline,
                );
                let transition_push_constants = color_pipeline::pushc(world_to_screen);
                vulkan.virtual_device.cmd_push_constants(
                    vulkan.command_buffer,
                    vulkan.texture_pipeline_layout,
                    vk::ShaderStageFlags::VERTEX,
                    0,
                    transition_push_constants.as_bytes(),
                );
                vulkan.virtual_device.cmd_bind_vertex_buffers(
                    vulkan.command_buffer,
                    0,
                    &[self.transition_vertex_buffer],
                    &[0],
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.transition.get_nvertices(),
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
                .destroy_buffer(self.joes_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.joes_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.auras_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.auras_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.lightning_vertex_buffer, None);
            vulkan
                .virtual_device
                .unmap_memory(self.lightning_vertex_buffer_memory);
            vulkan
                .virtual_device
                .free_memory(self.lightning_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.levels_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.levels_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.navigation_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.navigation_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.arrows_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.arrows_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.transition_vertex_buffer, None);
            vulkan
                .virtual_device
                .unmap_memory(self.transition_vertex_buffer_memory);
            vulkan
                .virtual_device
                .free_memory(self.transition_vertex_buffer_memory, None);
        }
    }
}
