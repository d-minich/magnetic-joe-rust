use std::mem::replace;
use std::time::Instant;

use glm::{scale, vec3, Mat4};

use crate::geometry::Rectangle;
use crate::CpalPlayer;
use crate::FileBasedRegistryProvider;
use crate::FilesBasedResourcesProvider;
use crate::InputsConverter;
use crate::MtsdfAtlas;
use crate::SpritesAtlas;
use crate::Vulkan;

use super::audio;
use super::level::{Layout as LevelLayout, LAYOUT_FILENAME};
use super::screens::{
    Game as GameScreen, GameComplete, LevelLose, LevelWin, MainMenu, Options, Pause, PickLevel,
    Screen, Splash,
};
use super::Event;
use super::UserProfile;

const FRAMERATE: u32 = 9;
const LEVELS_COUNT: u32 = 50;
const SPRITE_ATLAS_IMAGE_FILENAME: &str = "data/sprites/sprites.png";
const SPRITE_ATLAS_METADATA_FILENAME: &str = "data/sprites/sprites.json";
const MTSDF_ATLAS_IMAGE_FILENAME: &str = "data/text/opensans-semibold.mtsdf.png";
const MTSDF_ATLAS_METADATA_FILENAME: &str = "data/text/opensans-semibold.mtsdf.json";

pub struct Game<'app> {
    // game state
    should_close: bool,
    active_screen: Box<dyn Screen>,
    paused_screen: Option<Box<dyn Screen>>,
    // global services
    screen: Rectangle,
    vulkan: &'app Vulkan,
    resources_provider: FilesBasedResourcesProvider,
    registry_provider: FileBasedRegistryProvider,
    inputs_provider: InputsConverter<'app>,
    user_profile: UserProfile,
    audio_player: CpalPlayer,
    // local resources
    world_to_screen_matrix: Mat4,
    sprites_atlas: SpritesAtlas,
    mtsdf_atlas: MtsdfAtlas,
}

impl<'app> Game<'app> {
    pub fn new(
        vulkan: &'app Vulkan,
        screen: Rectangle,
        resources_provider: FilesBasedResourcesProvider,
        registry_provider: FileBasedRegistryProvider,
        inputs_provider: InputsConverter<'app>,
        mut audio_player: CpalPlayer,
    ) -> Self {
        // transformation matrix
        let world_to_screen_matrix = scale(
            &Mat4::identity(),
            &vec3(2. / screen.size.x, 2. / screen.size.y, 1.0),
        );
        // user profile
        let user_profile = UserProfile::load(&registry_provider);
        // update audio player
        audio_player.add(
            audio::Track::MainTheme as usize,
            resources_provider.get_reader(audio::MAIN_THEME_FILE_PATH),
        );
        audio_player.add(
            audio::Track::LevelWin as usize,
            resources_provider.get_reader(audio::LEVEL_WIN_FILE_PATH),
        );
        audio_player.add(
            audio::Track::LevelLose as usize,
            resources_provider.get_reader(audio::LEVEL_LOSE_FILE_PATH),
        );
        audio_player.set_volume(user_profile.volume as f32 / 100.0);
        // local resources
        let sprites_atlas = SpritesAtlas::new(
            vulkan,
            resources_provider.get_reader(SPRITE_ATLAS_IMAGE_FILENAME),
            resources_provider.get_reader(SPRITE_ATLAS_METADATA_FILENAME),
        );
        let mtsdf_atlas = MtsdfAtlas::new(
            vulkan,
            resources_provider.get_reader(MTSDF_ATLAS_IMAGE_FILENAME),
            resources_provider.get_reader(MTSDF_ATLAS_METADATA_FILENAME),
        );
        // game state
        let active_screen: Box<dyn Screen> = Box::new(Splash::new(vulkan, screen, &sprites_atlas));
        let paused_screen: Option<Box<dyn Screen>> = None;
        // build
        return Self {
            should_close: false,
            active_screen,
            paused_screen,
            screen,
            vulkan,
            resources_provider,
            registry_provider,
            inputs_provider,
            user_profile,
            audio_player,
            world_to_screen_matrix,
            sprites_atlas,
            mtsdf_atlas,
        };
    }

    pub fn run(&mut self) {
        while !self.should_close {
            // frame start
            let start = Instant::now();
            let mut event = Event::NoOp;
            // handle input
            for input in self.inputs_provider.get_inputs() {
                event = event.or(self.active_screen.process_input(
                    self.vulkan,
                    self.screen,
                    &self.mtsdf_atlas,
                    input,
                ))
            }
            // update the screen
            event = event.or(self.active_screen.update(self.vulkan, self.screen));
            // handle event
            self.handle_event(event);
            // draw the frame
            let frame = self.vulkan.start_drawing_frame();
            self.active_screen.write_commands(
                self.vulkan,
                self.screen,
                self.world_to_screen_matrix,
                self.sprites_atlas.vulkan_resources.descriptor_set,
                self.mtsdf_atlas.vulkan_resources.descriptor_set,
            );
            self.vulkan.end_drawing_frame(frame);
            // limit the frame rate
            Self::frame_limit(start.elapsed());
        }
    }

    fn handle_event(&mut self, event: Event) {
        match event {
            Event::ShowMainMenu(option) => {
                if let Some(mut paused_screen) = self.paused_screen.take() {
                    paused_screen.destroy(self.vulkan);
                }
                self.active_screen.destroy(self.vulkan);
                self.active_screen = Box::new(MainMenu::new(
                    option,
                    self.vulkan,
                    self.screen,
                    &self.mtsdf_atlas,
                    &self.sprites_atlas,
                ));
                self.audio_player.rewind();
            }
            Event::ShowPickLevel => {
                self.active_screen.destroy(self.vulkan);
                self.active_screen = Box::new(PickLevel::new(
                    self.user_profile.current_level,
                    self.user_profile.last_open_level,
                    self.vulkan,
                    self.screen,
                    &self.mtsdf_atlas,
                    &self.sprites_atlas,
                ));
            }
            Event::StartLevel(level) => {
                if let Some(mut paused_screen) = self.paused_screen.take() {
                    paused_screen.destroy(self.vulkan);
                }
                self.active_screen.destroy(self.vulkan);
                let level_layout =
                    LevelLayout::new(level, self.resources_provider.get_reader(LAYOUT_FILENAME));
                self.active_screen = Box::new(GameScreen::new(
                    level,
                    level_layout,
                    self.vulkan,
                    self.screen,
                    &self.mtsdf_atlas,
                    &self.sprites_atlas,
                ));
                self.audio_player.play(audio::Track::MainTheme as usize);
                self.audio_player.rewind();
            }
            Event::ShowLevelLose(level) => {
                self.active_screen.destroy(self.vulkan);
                self.active_screen = Box::new(LevelLose::new(
                    level,
                    self.vulkan,
                    self.screen,
                    &self.mtsdf_atlas,
                    &self.sprites_atlas,
                ));
                self.audio_player.play(audio::Track::LevelLose as usize);
            }
            Event::ShowLevelWin(level) => {
                self.active_screen.destroy(self.vulkan);
                if level == (LEVELS_COUNT - 1) as usize {
                    self.active_screen = Box::new(GameComplete::new(
                        self.vulkan,
                        self.screen,
                        &self.mtsdf_atlas,
                        &self.sprites_atlas,
                    ));
                    self.audio_player.play(audio::Track::LevelWin as usize);
                } else {
                    if self.user_profile.last_open_level < level + 1 {
                        self.user_profile.last_open_level = level + 1;
                    }
                    self.active_screen = Box::new(LevelWin::new(
                        level,
                        self.vulkan,
                        self.screen,
                        &self.mtsdf_atlas,
                        &self.sprites_atlas,
                    ));
                }
                self.audio_player.play(audio::Track::LevelWin as usize);
            }
            Event::ShowPause(level) => {
                self.paused_screen = Some(replace(
                    &mut self.active_screen,
                    Box::new(Pause::new(
                        level,
                        self.audio_player.volume() > 0.,
                        self.vulkan,
                        self.screen,
                        &self.mtsdf_atlas,
                        &self.sprites_atlas,
                    )),
                ));
                self.audio_player.stop();
            }
            Event::ContinueLevel => {
                self.active_screen.destroy(self.vulkan);
                self.active_screen = self.paused_screen.take().unwrap();
                self.audio_player.play(audio::Track::MainTheme as usize);
            }
            Event::ShowOptions => {
                self.active_screen.destroy(self.vulkan);
                self.active_screen = Box::new(Options::new(
                    self.user_profile.volume,
                    self.vulkan,
                    self.screen,
                    &self.mtsdf_atlas,
                    &self.sprites_atlas,
                ));
            }
            Event::VolumeSet(volume) => {
                self.user_profile.volume = volume;
                self.audio_player.set_volume(volume as f32 / 100.0);
            }
            Event::CloseApplication => {
                self.user_profile.save(&self.registry_provider);
                self.should_close = true;
            }
            _ => {}
        }
    }

    pub fn destroy(&mut self) {
        self.active_screen.destroy(self.vulkan);
        if let Some(mut paused_screen) = self.paused_screen.take() {
            paused_screen.destroy(self.vulkan);
        }
        self.sprites_atlas.destroy(self.vulkan);
        self.mtsdf_atlas.destroy(self.vulkan);
    }

    fn frame_limit(elapsed: std::time::Duration) {
        let sleep = std::time::Duration::from_millis(1000 / FRAMERATE as u64);
        if elapsed < sleep {
            std::thread::sleep(std::time::Duration::from_millis(
                (sleep - elapsed).as_millis() as u64,
            ));
        }
    }
}
