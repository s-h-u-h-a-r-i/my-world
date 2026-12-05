use crate::Frame;

pub fn render_void(mut frame: Frame<'_>) {
    drop(frame.begin_scene_pass(None));
}
