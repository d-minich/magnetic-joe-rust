pub const MAIN_THEME_FILE_PATH: &str = "data/audio/mj.wav";
pub const LEVEL_WIN_FILE_PATH: &str = "data/audio/mj_win.wav";
pub const LEVEL_LOSE_FILE_PATH: &str = "data/audio/mj_lose.wav";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Track {
    MainTheme,
    LevelWin,
    LevelLose,
}
