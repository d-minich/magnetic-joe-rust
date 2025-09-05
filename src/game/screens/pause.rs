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
    Aura, Joe, Lightning, MenuBack, MenuTitle, TransitionCircle, TransitionDirection,
};
use super::super::{Event, Input};
use super::main_menu::MenuOption;
use super::screen::Screen;

lazy_static! {
    static ref PAUSE_TEXT_COLOR: Vec3 = vec3(1., 1., 1.);
    static ref OPTION_ACTIVE_TEXT_COLOR: Vec3 = vec3(1., 1., 1.);
    static ref OPTION_INACTIVE_TEXT_COLOR: Vec3 = vec3(0.5, 0.5, 0.5);
    static ref NAVIGATION_TEXT_COLOR: Vec3 = vec3(1., 1., 1.);
    static ref NAVIGATION_TEXT_RECT_SIZE: Vec2 = vec2(200., 14.);
}

const TEXT_OFFSET_TOP: f32 = 120.;
const TEXT_LINE_HEIGHT: f32 = 24.;
const TEXT_SIZE: f32 = 18.;
const NAVIGATION_TEXT_SIZE: f32 = 10.;

#[derive(Debug, Eq, PartialEq)]
enum State {
    Transition,
    Idle,
}

pub struct Pause {
    active_option: usize,
    is_sound_enabled: bool,
    state: State,

    // background images
    background_nvertices: u32,
    background_vertex_buffer: vk::Buffer,
    background_vertex_buffer_memory: vk::DeviceMemory,

    // text
    pause_text_nvertices: u32,
    pause_text_offset: u32,
    continue_text_nvertices: u32,
    continue_text_offset: u32,
    sound_enabled_text_nvertices: u32,
    sound_enabled_text_offset: u32,
    sound_disabled_text_nvertices: u32,
    sound_disabled_text_offset: u32,
    restart_text_nvertices: u32,
    restart_text_offset: u32,
    navigation_text_nvertices: u32,
    navigation_text_offset: u32,
    text_vertex_buffer: vk::Buffer,
    text_vertex_buffer_memory: vk::DeviceMemory,

    // highlight
    joe_nvertices: u32,
    joe_vertex_buffer: vk::Buffer,
    joe_vertex_buffer_memory: vk::DeviceMemory,
    aura_nvertices: u32,
    aura_vertex_buffer: vk::Buffer,
    aura_vertex_buffer_memory: vk::DeviceMemory,
    lightning_nvertices: u32,
    lightning_vertex_buffer: vk::Buffer,
    lightning_vertex_buffer_memory: vk::DeviceMemory,
    lightning_vertex_buffer_mapped: *mut std::ffi::c_void,

    // transition circle
    transition: TransitionCircle,
    transition_on_finish: Event,
    transition_vertex_buffer: vk::Buffer,
    transition_vertex_buffer_memory: vk::DeviceMemory,
    transition_vertex_buffer_mapped: *mut std::ffi::c_void,
}

impl Pause {
    pub fn new(
        level: usize,
        is_sound_enabled: bool,
        vulkan: &Vulkan,
        screen: Rectangle,
        mtsdf_atlas: &MtsdfAtlas,
        sprites_atlas: &SpritesAtlas,
    ) -> Self {
        let background_vertices = vec![
            MenuBack::get_vertices(screen, sprites_atlas),
            MenuTitle::get_vertices(screen, sprites_atlas),
        ]
        .concat();
        let (background_vertex_buffer, background_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&background_vertices);

        let pause_text_vertices = TextLayout::get_vertices(
            mtsdf_atlas,
            "Paused",
            TEXT_SIZE,
            rect(
                screen.pos(X::Center, Y::TopOffset(TEXT_OFFSET_TOP)),
                screen.size,
            ),
        );
        let pause_text_nvertices = pause_text_vertices.len() as u32;
        let pause_text_offset = 0;
        let continue_text_vertices = TextLayout::get_vertices(
            mtsdf_atlas,
            "Continue",
            TEXT_SIZE,
            rect(
                screen.pos(X::Center, Y::TopOffset(TEXT_OFFSET_TOP + TEXT_LINE_HEIGHT)),
                screen.size,
            ),
        );
        let continue_text_nvertices = continue_text_vertices.len() as u32;
        let continue_text_offset = pause_text_offset + pause_text_nvertices;
        let sound_enabled_text_vertices = TextLayout::get_vertices(
            mtsdf_atlas,
            "Sound On",
            TEXT_SIZE,
            rect(
                screen.pos(
                    X::Center,
                    Y::TopOffset(TEXT_OFFSET_TOP + 2. * TEXT_LINE_HEIGHT),
                ),
                screen.size,
            ),
        );
        let sound_enabled_text_nvertices = sound_enabled_text_vertices.len() as u32;
        let sound_enabled_text_offset = continue_text_offset + continue_text_nvertices;
        let sound_disabled_text_vertices = TextLayout::get_vertices(
            mtsdf_atlas,
            "Sound Off",
            TEXT_SIZE,
            rect(
                screen.pos(
                    X::Center,
                    Y::TopOffset(TEXT_OFFSET_TOP + 2. * TEXT_LINE_HEIGHT),
                ),
                screen.size,
            ),
        );
        let sound_disabled_text_nvertices = sound_disabled_text_vertices.len() as u32;
        let sound_disabled_text_offset = sound_enabled_text_offset + sound_enabled_text_nvertices;
        let restart_text_vertices = TextLayout::get_vertices(
            mtsdf_atlas,
            "Restart",
            TEXT_SIZE,
            rect(
                screen.pos(
                    X::Center,
                    Y::TopOffset(TEXT_OFFSET_TOP + 3. * TEXT_LINE_HEIGHT),
                ),
                screen.size,
            ),
        );
        let restart_text_nvertices = restart_text_vertices.len() as u32;
        let restart_text_offset = sound_disabled_text_offset + sound_disabled_text_nvertices;

        let navigation_text_vertices = vec![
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
                "Select [ENTER]",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::RightOffset(45.), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
        ]
        .concat();
        let navigation_text_nvertices = navigation_text_vertices.len() as u32;
        let navigation_text_offset = restart_text_offset + restart_text_nvertices;

        let text_vertices = vec![
            pause_text_vertices,
            continue_text_vertices,
            sound_enabled_text_vertices,
            sound_disabled_text_vertices,
            restart_text_vertices,
            navigation_text_vertices,
        ]
        .concat();
        let (text_vertex_buffer, text_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&text_vertices);

        // highlight
        let (highlight_left_pivot, highlight_right_pivot) = Self::get_highlight_pivots(screen);
        let mut joe_left_vertices = Joe::get_vertices(highlight_left_pivot, sprites_atlas);
        joe_left_vertices.truncate(Joe::get_nvertices());
        let mut joe_right_vertices = Joe::get_vertices(highlight_right_pivot, sprites_atlas);
        joe_right_vertices.truncate(Joe::get_nvertices());
        let joe_vertices = vec![joe_left_vertices, joe_right_vertices].concat();
        let (joe_vertex_buffer, joe_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&joe_vertices);
        let joe_nvertices = joe_vertices.len() as u32;
        let left_aura_vertices = Aura::get_vertices(highlight_left_pivot);
        let right_aura_vertices = Aura::get_vertices(highlight_right_pivot);
        let aura_vertices = vec![left_aura_vertices, right_aura_vertices].concat();
        let (aura_vertex_buffer, aura_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&aura_vertices);
        let aura_nvertices = aura_vertices.len() as u32;
        let lightning_vertices =
            Lightning::get_vertices(highlight_left_pivot, highlight_right_pivot);
        let lightning_nvertices = lightning_vertices.len() as u32;
        let (
            lightning_vertex_buffer,
            lightning_vertex_buffer_memory,
            lightning_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&lightning_vertices);

        // transition circle
        let transition = TransitionCircle::new(TransitionDirection::Expanding);
        let transition_on_finish = Event::StartLevel(level);
        let transition_vertices = transition.get_vertices();
        let (
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&transition_vertices);

        return Self {
            is_sound_enabled,
            active_option: 0,
            state: State::Idle,

            background_nvertices: background_vertices.len() as u32,
            background_vertex_buffer,
            background_vertex_buffer_memory,

            pause_text_nvertices,
            pause_text_offset,
            continue_text_nvertices,
            continue_text_offset,
            sound_enabled_text_nvertices,
            sound_enabled_text_offset,
            sound_disabled_text_nvertices,
            sound_disabled_text_offset,
            restart_text_nvertices,
            restart_text_offset,
            navigation_text_nvertices,
            navigation_text_offset,
            text_vertex_buffer,
            text_vertex_buffer_memory,

            joe_nvertices,
            joe_vertex_buffer,
            joe_vertex_buffer_memory,
            aura_nvertices,
            aura_vertex_buffer,
            aura_vertex_buffer_memory,
            lightning_nvertices,
            lightning_vertex_buffer,
            lightning_vertex_buffer_memory,
            lightning_vertex_buffer_mapped,

            transition,
            transition_on_finish,
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,
        };
    }

    fn get_highlight_pivots(screen: Rectangle) -> (Vec2, Vec2) {
        let left_pivot = screen.pos(
            X::LeftOffset(24.),
            Y::TopOffset(TEXT_OFFSET_TOP + TEXT_LINE_HEIGHT),
        );
        let right_pivot = screen.pos(
            X::RightOffset(24.),
            Y::TopOffset(TEXT_OFFSET_TOP + TEXT_LINE_HEIGHT),
        );
        return (left_pivot, right_pivot);
    }
}

impl Screen for Pause {
    fn update(&mut self, vulkan: &Vulkan, screen: Rectangle) -> Event {
        let (highlight_left_pivot, highlight_right_pivot) = Self::get_highlight_pivots(screen);
        let lightning_vertices =
            Lightning::get_vertices(highlight_left_pivot, highlight_right_pivot);
        vulkan.update_vertex_buffer(self.lightning_vertex_buffer_mapped, &lightning_vertices);
        return match self.state {
            State::Transition => {
                self.transition.update();
                if self.transition.is_complete() {
                    self.transition_on_finish
                } else {
                    vulkan.update_vertex_buffer(
                        self.transition_vertex_buffer_mapped,
                        &self.transition.get_vertices(),
                    );
                    Event::NoOp
                }
            }
            State::Idle => Event::NoOp,
        };
    }

    fn process_input(
        &mut self,
        _vulkan: &Vulkan,
        _screen: Rectangle,
        _mtsdf_atlas: &MtsdfAtlas,
        input: Input,
    ) -> Event {
        if self.state == State::Transition {
            return Event::NoOp;
        };
        return match input {
            Input::Up => {
                if self.active_option > 0 {
                    self.active_option -= 1;
                }
                Event::NoOp
            }
            Input::Down => {
                if self.active_option < 2 {
                    self.active_option += 1;
                }
                Event::NoOp
            }
            Input::SelectPress => match self.active_option {
                0 => Event::ContinueLevel,
                1 => {
                    self.is_sound_enabled = !self.is_sound_enabled;
                    if self.is_sound_enabled {
                        return Event::VolumeSet(100);
                    } else {
                        return Event::VolumeSet(0);
                    }
                }
                2 => {
                    self.state = State::Transition;
                    Event::NoOp
                }
                _ => Event::NoOp,
            },
            Input::Back => Event::ShowMainMenu(MenuOption::StartGame),
            _ => Event::NoOp,
        };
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
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.background_vertex_buffer],
                &[0],
            );
            let texture_push_constants = texture_pipeline::pushc(world_to_screen);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.color_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                texture_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.background_nvertices,
                1,
                0,
                0,
            );
            // highlight
            let highlight_push_constants = color_pipeline::pushc(translate(
                &world_to_screen,
                &vec3(0., TEXT_LINE_HEIGHT * self.active_option as f32, 0.),
            ));
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.color_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                highlight_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.line_pipeline,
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
            vulkan.virtual_device.cmd_bind_pipeline(
                vulkan.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                vulkan.texture_pipeline,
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
                0,
                0,
            );
            // paused text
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
            let text_push_constants = text_pipeline::pushc(world_to_screen, *PAUSE_TEXT_COLOR);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                text_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_bind_vertex_buffers(
                vulkan.command_buffer,
                0,
                &[self.text_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.pause_text_nvertices,
                1,
                self.pause_text_offset,
                0,
            );
            // continue text
            let color = if self.active_option == 0 {
                *OPTION_ACTIVE_TEXT_COLOR
            } else {
                *OPTION_INACTIVE_TEXT_COLOR
            };
            let continue_text_push_constants = text_pipeline::pushc(world_to_screen, color);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                continue_text_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.continue_text_nvertices,
                1,
                self.continue_text_offset,
                0,
            );
            // sound text
            let color = if self.active_option == 1 {
                *OPTION_ACTIVE_TEXT_COLOR
            } else {
                *OPTION_INACTIVE_TEXT_COLOR
            };
            let sound_text_push_constants = text_pipeline::pushc(world_to_screen, color);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                sound_text_push_constants.as_bytes(),
            );
            if self.is_sound_enabled {
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.sound_enabled_text_nvertices,
                    1,
                    self.sound_enabled_text_offset,
                    0,
                );
            } else {
                vulkan.virtual_device.cmd_draw(
                    vulkan.command_buffer,
                    self.sound_disabled_text_nvertices,
                    1,
                    self.sound_disabled_text_offset,
                    0,
                );
            }
            // restart text
            let color = if self.active_option == 2 {
                *OPTION_ACTIVE_TEXT_COLOR
            } else {
                *OPTION_INACTIVE_TEXT_COLOR
            };
            let restart_text_push_constants = text_pipeline::pushc(world_to_screen, color);
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                restart_text_push_constants.as_bytes(),
            );
            vulkan.virtual_device.cmd_draw(
                vulkan.command_buffer,
                self.restart_text_nvertices,
                1,
                self.restart_text_offset,
                0,
            );
            // navigation text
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
                self.navigation_text_nvertices,
                1,
                self.navigation_text_offset,
                0,
            );
            // transition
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
                .destroy_buffer(self.text_vertex_buffer, None);
            vulkan
                .virtual_device
                .free_memory(self.text_vertex_buffer_memory, None);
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
                .destroy_buffer(self.lightning_vertex_buffer, None);
            vulkan
                .virtual_device
                .unmap_memory(self.lightning_vertex_buffer_memory);
            vulkan
                .virtual_device
                .free_memory(self.lightning_vertex_buffer_memory, None);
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
