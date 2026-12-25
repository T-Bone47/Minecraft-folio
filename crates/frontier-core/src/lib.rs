use frontier_data::SITE_IDENTITY;
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub mod audio_targets;
pub mod digital_twin;
pub mod drive;
pub mod fast_f1;
pub mod garage;
pub mod ghost_lap;
mod js_math;
pub mod silicon;
pub mod strategy;
pub mod terrain;
pub mod world_bridge;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WorldAnchor {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl From<WorldAnchor> for Vec3 {
    fn from(value: WorldAnchor) -> Self {
        Vec3::new(value.x, value.y, value.z)
    }
}

pub fn spawn_anchor() -> WorldAnchor {
    WorldAnchor {
        x: 0.0,
        y: 1.6,
        z: 10.0,
    }
}

pub fn summary_banner() -> String {
    format!(
        "{} — {} systems across {} campus facilities",
        SITE_IDENTITY.title, SITE_IDENTITY.systems_count, SITE_IDENTITY.facilities_count
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_anchor_converts_to_glam_vec3() {
        let vec: Vec3 = spawn_anchor().into();
        assert_eq!(vec, Vec3::new(0.0, 1.6, 10.0));
    }

    #[test]
    fn summary_banner_reflects_canonical_counts() {
        let banner = summary_banner();
        assert!(banner.contains("9 systems"));
        assert!(banner.contains("7 campus facilities"));
    }
}
