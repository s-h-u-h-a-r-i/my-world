mod normal_impact;
mod restitution;

pub use normal_impact::{ImpactError, ImpactResponse, resolve_normal_impact};
pub use restitution::{InvalidRestitution, Restitution};
