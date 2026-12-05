/// The width and height of a viewport in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewportSize {
    pub width: u32,
    pub height: u32,
}

impl ViewportSize {
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }
}
