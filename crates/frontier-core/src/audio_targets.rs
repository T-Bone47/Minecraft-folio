use serde::{Deserialize, Serialize};

#[inline]
fn unit(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DrivingSoundTargets {
    pub frequency: f64,
    pub cutoff: f64,
    pub gain: f64,
}

/// Speed-driven sound synthesis targets; values do not represent drivetrain RPM.
pub fn driving_sound_targets(speed_ratio: f64, throttle: f64) -> DrivingSoundTargets {
    let speed = unit(speed_ratio);
    let power = unit(throttle.abs());
    DrivingSoundTargets {
        frequency: 65.0 + speed * 320.0,
        cutoff: 300.0 + power * 1200.0 + speed * 800.0,
        gain: 0.18 + power * 0.18,
    }
}
