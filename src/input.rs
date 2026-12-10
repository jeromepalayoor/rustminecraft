#[derive(Default)]
pub struct Input {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub mouse_dx: f32,
    pub mouse_dy: f32,
    pub sprint: bool,
    pub left_click: bool,
    pub right_click: bool,
}