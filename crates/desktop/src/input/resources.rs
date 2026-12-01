use bevy::prelude::*;

#[derive(Resource, Default)]
pub(super) struct PointerCapture {
    pub(super) active: bool,
    pub(super) just_activated: bool,
}
