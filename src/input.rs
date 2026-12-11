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
    pub left_held: bool,
    pub right_held: bool,
    pub selected_slot: Option<i32>,
    pub scroll: i32,
}