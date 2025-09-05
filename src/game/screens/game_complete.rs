use ash::vk;
use glm::{vec2, vec3, Mat4, Vec2, Vec3};
use lazy_static::lazy_static;

use crate::geometry::{rect, Rectangle, X, Y};
use crate::vulkan::text_pipeline;
use crate::vulkan::texture_pipeline;
use crate::MtsdfAtlas;
use crate::SpritesAtlas;
use crate::TextLayout;
use crate::Vulkan;

use super::super::entities::{MenuBack, MenuTitle, TransitionCircle, TransitionDirection};
use super::super::{Event, Input};
use super::main_menu::MenuOption;
use super::screen::Screen;

lazy_static! {
    static ref TEXT_COLOR: Vec3 = vec3(1., 1., 1.);
    static ref NAVIGATION_TEXT_RECT_SIZE: Vec2 = vec2(200., 14.);
}

const TEXT_TOP_LNE_OFFSET_TOP: f32 = 132.;
const TEXT_OTHER_TEXT_OFFSET_TOP: f32 = 132. + 96.;
const TEXT_SIZE: f32 = 18.;

const NAVIGATION_TEXT_SIZE: f32 = 10.;

#[derive(Debug, Eq, PartialEq)]
enum State {
    Transition,
    Idle,
}

pub struct GameComplete {
    state: State,

    background_nvertices: u32,
    background_vertex_buffer: vk::Buffer,
    background_vertex_buffer_memory: vk::DeviceMemory,

    text_nvertices: u32,
    text_vertex_buffer: vk::Buffer,
    text_vertex_buffer_memory: vk::DeviceMemory,

    transition: TransitionCircle,
    transition_on_finish: Event,
    transition_vertex_buffer: vk::Buffer,
    transition_vertex_buffer_memory: vk::DeviceMemory,
    transition_vertex_buffer_mapped: *mut std::ffi::c_void,
}

impl GameComplete {
    pub fn new(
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

        // Text
        let text_vertices = vec![
            TextLayout::get_vertices(
                mtsdf_atlas,
                "Congratulations!",
                TEXT_SIZE,
                rect(
                    screen.pos(X::Center, Y::TopOffset(TEXT_TOP_LNE_OFFSET_TOP)),
                    screen.size,
                ),
            ),
            TextLayout::get_vertices(
                mtsdf_atlas,
                "Now go and finish YOUR game in RUST!",
                TEXT_SIZE,
                rect(
                    screen.pos(X::Center, Y::TopOffset(TEXT_OTHER_TEXT_OFFSET_TOP)),
                    screen.size,
                ),
            ),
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
                "[ESC] Main Menu",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::LeftOffset(53.), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
            TextLayout::get_vertices(
                mtsdf_atlas,
                "Main Menu [ENTER]",
                NAVIGATION_TEXT_SIZE,
                rect(
                    screen.pos(X::RightOffset(57.), Y::BottomOffset(5.)),
                    *NAVIGATION_TEXT_RECT_SIZE,
                ),
            ),
        ]
        .concat();
        let (text_vertex_buffer, text_vertex_buffer_memory) =
            vulkan.create_const_vertex_buffer(&text_vertices);

        let transition = TransitionCircle::new(TransitionDirection::Shrinking);
        let transition_on_finish = Event::NoOp;
        let transition_vertices = transition.get_vertices();
        let (
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,
        ) = vulkan.create_mut_vertex_buffer(&transition_vertices);

        return Self {
            state: State::Transition,

            background_nvertices: background_vertices.len() as u32,
            background_vertex_buffer,
            background_vertex_buffer_memory,

            text_nvertices: text_vertices.len() as u32,
            text_vertex_buffer,
            text_vertex_buffer_memory,

            transition,
            transition_on_finish,
            transition_vertex_buffer,
            transition_vertex_buffer_memory,
            transition_vertex_buffer_mapped,
        };
    }
}

impl Screen for GameComplete {
    fn update(&mut self, vulkan: &Vulkan, _screen: Rectangle) -> Event {
        match self.state {
            State::Transition => {
                self.transition.update();
                if self.transition.is_complete() {
                    if self.transition_on_finish == Event::NoOp {
                        self.state = State::Idle;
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
            State::Idle => return Event::NoOp,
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
            State::Idle => {
                return match input {
                    Input::Back | Input::SelectPress => Event::ShowMainMenu(MenuOption::StartGame),
                    _ => Event::NoOp,
                }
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
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.texture_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                texture_pipeline::pushc(world_to_screen).as_bytes(),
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
            // text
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
                &[self.text_vertex_buffer],
                &[0],
            );
            vulkan.virtual_device.cmd_push_constants(
                vulkan.command_buffer,
                vulkan.text_pipeline_layout,
                vk::ShaderStageFlags::VERTEX,
                0,
                text_pipeline::pushc(world_to_screen, *TEXT_COLOR).as_bytes(),
            );
            vulkan
                .virtual_device
                .cmd_draw(vulkan.command_buffer, self.text_nvertices, 1, 0, 0);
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
