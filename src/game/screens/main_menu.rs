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

use super::super::entities::{Aura, Joe, Lightning, MenuBack, MenuTitle};
use super::super::{Event, Input};
use super::screen::Screen;

lazy_static! {
    static ref OPTION_COLOR_ACTIVE: Vec3 = vec3(1., 1., 1.);
    static ref OPTION_COLOR_INACTIVE: Vec3 = vec3(0.5, 0.5, 0.5);
    static ref OPTION_RECT_SIZE: Vec2 = vec2(240., 24.);
    static ref NAVIGATION_TEXT_COLOR: Vec3 = vec3(1., 1., 1.);
    static ref NAVIGATION_TEXT_RECT_SIZE: Vec2 = vec2(150., 14.);
}

const FIRST_OPTION_TOP_OFFSET: f32 = 132.;
const OPTION_TEXT_SIZE: f32 = 18.;
const NAVIGATION_TEXT_SIZE: f32 = 10.;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuOption {
    StartGame = 0,
    Options,
    Exit,
}

impl MenuOption {
    pub fn all() -> Vec<Self> {
        return vec![Self::StartGame, Self::Options, Self::Exit];
    }

    pub fn len() -> usize {
        return Self::all().len();
    }

    pub fn text(&self) -> &'static str {
        match self {
            Self::StartGame => "Start Game",
            Self::Options => "Options",
            Self::Exit => "Exit",
        }
    }
}

impl std::convert::TryFrom<usize> for MenuOption {
    type Error = ();

    fn try_from(v: usize) -> Result<Self, Self::Error> {
        match v {
            x if x == Self::StartGame as usize => Ok(Self::StartGame),
            x if x == Self::Options as usize => Ok(Self::Options),
            x if x == Self::Exit as usize => Ok(Self::Exit),
            _ => Err(()),
        }
    }
}

impl std::ops::Sub<usize> for MenuOption {
    type Output = Self;

    fn sub(self, other: usize) -> Self {
        return Self::try_from(self as usize - other).unwrap();
    }
}

impl std::ops::Add<usize> for MenuOption {
    type Output = Self;

    fn add(self, other: usize) -> Self {
        return Self::try_from(self as usize + other).unwrap();
    }
}

pub struct MainMenu {
    active_option: MenuOption,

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

    options_offests: Vec<u32>,
    options_vertices_number: Vec<u32>,
    options_vertex_buffer: vk::Buffer,
    options_vertex_buffer_memory: vk::DeviceMemory,

    navigation_vertices_number: u32,
    navigation_vertex_buffer: vk::Buffer,
    navigation_vertex_buffer_memory: vk::DeviceMemory,
}

impl MainMenu {
    pub fn new(
        active_option: MenuOption,
        vulkan: &Vulkan,
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        sprites_atlas: &SpritesAtlas,
    ) -> Self {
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
            screen.pos(X::LeftOffset(24.), Y::TopOffset(FIRST_OPTION_TOP_OFFSET));
        let highlight_right_pivot =
            screen.pos(X::RightOffset(24.), Y::TopOffset(FIRST_OPTION_TOP_OFFSET));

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

        // Options
        let mut options_vertices: Vec<text_pipeline::Vertex> = Vec::new();
        let mut options_offests = Vec::new();
        let mut offset = 0;
        let mut options_vertices_number = Vec::new();
        for (i, option) in MenuOption::all().iter().enumerate() {
            let option_vertices = TextLayout::get_vertices(
                mtsdf_atlas,
                option.text(),
                OPTION_TEXT_SIZE,
                Self::get_option_rect(screen, i),
            );
            options_offests.push(offset as u32);
            options_vertices_number.push(option_vertices.len() as u32);
            offset += option_vertices.len() as u32;
            options_vertices.extend(option_vertices);
        }
        let (options_vertex_buffer, options_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&options_vertices);

        // Navigation
        let navigation_vertices = vec![
            TextLayout::get_vertices(
                mtsdf_atlas,
                "[ESC] Exit",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::LeftOffset(35.), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
            TextLayout::get_vertices(
                mtsdf_atlas,
                "Select [ENTER]",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::RightOffset(45.), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
        ]
        .concat();
        let (navigation_vertex_buffer, navigation_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&navigation_vertices);

        return Self {
            active_option,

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

            options_offests,
            options_vertices_number,
            options_vertex_buffer,
            options_vertex_buffer_memory,

            navigation_vertices_number: navigation_vertices.len() as u32,
            navigation_vertex_buffer,
            navigation_vertex_buffer_memory,
        };
    }

    fn get_option_rect(screen: Rectangle, i: usize) -> Rectangle {
        return rect(
            screen.pos(
                X::Center,
                Y::TopOffset(FIRST_OPTION_TOP_OFFSET + OPTION_RECT_SIZE.y * i as f32),
            ),
            *OPTION_RECT_SIZE,
        );
    }
}

impl Screen for MainMenu {
    fn update(&mut self, vulkan: &Vulkan, screen: Rectangle) -> Event {
        let highlight_left_pivot =
            screen.pos(X::LeftOffset(24.), Y::TopOffset(FIRST_OPTION_TOP_OFFSET));
        let highlight_right_pivot =
            screen.pos(X::RightOffset(24.), Y::TopOffset(FIRST_OPTION_TOP_OFFSET));
        let lightning_vertices =
            Lightning::get_vertices(highlight_left_pivot, highlight_right_pivot);
        vulkan.update_vertex_buffer(self.lightning_vertex_buffer_mapped, &lightning_vertices);
        return Event::NoOp;
    }

    fn process_input(
        &mut self,
        _vulkan: &Vulkan,
        _screen: Rectangle,
        _mtsdf_atlas: &MtsdfAtlas,
        input: Input,
    ) -> Event {
        return match input {
            Input::Up => {
                if self.active_option as usize > 0 {
                    self.active_option = self.active_option - 1;
                };
                Event::NoOp
            }
            Input::Down => {
                if (self.active_option as usize) < MenuOption::len() - 1 {
                    self.active_option = self.active_option + 1;
                };
                Event::NoOp
            }
            Input::SelectPress => match self.active_option {
                MenuOption::StartGame => Event::ShowPickLevel,
                MenuOption::Options => Event::ShowOptions,
                MenuOption::Exit => Event::CloseApplication,
            },
            Input::Back => Event::CloseApplication,
            _ => Event::NoOp,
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
                Self::get_option_rect(screen, self.active_option as usize + 1)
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
            // options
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
                &[self.options_vertex_buffer],
                &[0],
            );
            let options_push_constants_active =
                text_pipeline::pushc(world_to_screen, *OPTION_COLOR_ACTIVE);
            let options_push_constants_inactive =
                text_pipeline::pushc(world_to_screen, *OPTION_COLOR_INACTIVE);
            for i in 0..MenuOption::len() {
                let push_constants = if i == self.active_option as usize {
                    options_push_constants_active
                } else {
                    options_push_constants_inactive
                };
                vulkan.virtual_device.cmd_push_constants(
                    vulkan.command_buffer,
                    vulkan.text_pipeline_layout,
                    vk::ShaderStageFlags::VERTEX,
                    0,
                    push_constants.as_bytes(),
                );
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.options_vertices_number[i],
                    1,
                    self.options_offests[i],
                    0,
                );
            }
            // navigation
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.navigation_vertex_buffer],
                &[0],
            );
            let navigation_push_constants =
                text_pipeline::pushc(world_to_screen, *NAVIGATION_TEXT_COLOR);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                navigation_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.navigation_vertices_number,
                1,
                0,
                0,
            );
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
                .destroy_buffer(self.options_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.options_vertex_buffer_memory, None);
            vulkan
                .virtual_device
                .destroy_buffer(self.navigation_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.navigation_vertex_buffer_memory, None);
        }
    }
}
