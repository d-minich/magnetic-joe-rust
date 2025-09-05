use std::env;

use glm::{vec2, Vec2};
use lazy_static::lazy_static;

mod audio;
mod game;
mod geometry;
mod inputs;
mod mtsdf_atlas;
mod registry;
mod resources;
mod sprites_atlas;
mod text_layout;
mod vulkan;

use audio::CpalPlayer;
use inputs::InputsConverter;
use mtsdf_atlas::MtsdfAtlas;
use registry::FileBasedRegistryProvider;
use resources::FilesBasedResourcesProvider;
use sprites_atlas::SpritesAtlas;
use text_layout::TextLayout;
use vulkan::Vulkan;

use geometry::rect;

lazy_static! {
    static ref SCREEN_SIZE: Vec2 = vec2(240., 320.);
}

fn main() {
    // logger
    env_logger::init();
    // resources provider
    let resources_provider = FilesBasedResourcesProvider::new();
    // window
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();
    glfw.window_hint(glfw::WindowHint::ClientApi(glfw::ClientApiHint::NoApi));
    glfw.window_hint(glfw::WindowHint::Resizable(false));
    glfw.window_hint(glfw::WindowHint::Visible(true));
    let (mut window, events) = glfw
        .create_window(
            SCREEN_SIZE.x as u32,
            SCREEN_SIZE.y as u32,
            "Magnetic Joe",
            glfw::WindowMode::Windowed,
        )
        .expect("Failed to create GLFW window.");
    window.set_key_polling(true);
    // screen abstraction
    let screen = rect(vec2(0., 0.), *SCREEN_SIZE);
    // vulkan resources (read only storage)
    let vulkan = Vulkan::create_static_resources(&mut glfw, &window, &resources_provider);
    // registry provider (read / write storage)
    let registry_provider = FileBasedRegistryProvider::new(env::temp_dir());
    // audio player
    let audio_player = CpalPlayer::new(1.0);
    // input converter
    let inputs_provider = InputsConverter::new(&mut glfw, &events);
    // application
    let mut game = game::Game::new(
        &vulkan,
        screen,
        resources_provider,
        registry_provider,
        inputs_provider,
        audio_player,
    );
    // start
    game.run();
    // destroy resources
    game.destroy();
    vulkan.destroy();
    window.set_should_close(true);
}
