use super::screens::MenuOption;

#[derive(Eq, PartialEq, Debug, Clone, Copy)]
pub enum Event {
    ShowMainMenu(MenuOption),
    ShowPickLevel,
    ShowOptions,
    StartLevel(usize),
    ContinueLevel,
    ShowPause(usize),
    ShowLevelWin(usize),
    ShowLevelLose(usize),
    CloseApplication,
    VolumeSet(usize),
    NoOp,
}

impl Event {
    pub fn or(self, other: Self) -> Self {
        return match (self, other) {
            (Self::NoOp, x) => x,
            (x, Self::NoOp) => x,
            (x, y) if x == y => x,
            (x, y) => panic!("Cannot combine {:?} and {:?}", x, y),
        };
    }
}
