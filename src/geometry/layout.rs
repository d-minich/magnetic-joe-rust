#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum X {
    Left,
    LeftOffset(f32),
    LeftOffsetPercent(f32),
    Center,
    CenterOffset(f32),
    CenterOffsetPercent(f32),
    Right,
    RightOffset(f32),
    RightOffsetPercent(f32),
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum Y {
    Top,
    TopOffset(f32),
    TopOffsetPercent(f32),
    Middle,
    MiddleOffset(f32),
    MiddleOffsetPercent(f32),
    Bottom,
    BottomOffset(f32),
    BottomOffsetPercent(f32),
}
