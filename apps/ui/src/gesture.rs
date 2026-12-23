/// Drag precision for knobs and faders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPrecision {
    Normal,
    Fine,
}

/// Sensitivity of the continuous controls.
#[derive(Debug, Clone, Copy)]
pub struct GestureConfig {
    /// Pixels of travel for the full range. Must be above 1.
    pub drag_pixels: f32,
    pub fine_scale: f32,
    pub key_step: f32,
}

impl Default for GestureConfig {
    fn default() -> Self {
        Self { drag_pixels: 160.0, fine_scale: 0.15, key_step: 0.05 }
    }
}

impl GestureConfig {
    fn scale(&self, precision: DragPrecision) -> f32 {
        match precision {
            DragPrecision::Normal => 1.0,
            DragPrecision::Fine => self.fine_scale,
        }
    }
}

/// New value after a vertical drag; negative `dy` (upwards) increases it.
pub fn apply_vertical_drag(start: f32, dy: f32, precision: DragPrecision, cfg: &GestureConfig) -> f32 {
    let travel = cfg.drag_pixels.max(1.0);
    (start - dy / travel * cfg.scale(precision)).clamp(0.0, 1.0)
}

/// New value after `steps` wheel or keyboard steps.
pub fn apply_step(current: f32, steps: f32, precision: DragPrecision, cfg: &GestureConfig) -> f32 {
    (current + steps * cfg.key_step * cfg.scale(precision)).clamp(0.0, 1.0)
}

/// Meter ballistics: exponential attack and release, with a held peak.
#[derive(Debug, Clone, Copy)]
pub struct VuBallistics {
    pub level: f32,
    pub peak_hold: f32,
    hold_remaining_s: f32,
}

impl Default for VuBallistics {
    fn default() -> Self {
        Self::new()
    }
}

impl VuBallistics {
    const ATTACK_S: f32 = 0.012;
    const RELEASE_S: f32 = 0.280;
    const HOLD_S: f32 = 1.2;
    const PEAK_FALL_PER_S: f32 = 0.65;

    pub const fn new() -> Self {
        Self { level: 0.0, peak_hold: 0.0, hold_remaining_s: 0.0 }
    }

    /// Advance by `dt` seconds towards `target`, clamped to `0.0..=1.5`.
    pub fn step(&mut self, target: f32, dt: f32) -> f32 {
        let dt = if dt > 0.0 { dt } else { 0.016 };
        let target = target.clamp(0.0, 1.5);
        let tau = if target > self.level { Self::ATTACK_S } else { Self::RELEASE_S };
        self.level += (1.0 - (-dt / tau).exp()) * (target - self.level);
        if self.level >= self.peak_hold {
            self.peak_hold = self.level;
            self.hold_remaining_s = Self::HOLD_S;
        } else if self.hold_remaining_s > 0.0 {
            self.hold_remaining_s -= dt;
        } else {
            self.peak_hold = (self.peak_hold - Self::PEAK_FALL_PER_S * dt).max(self.level);
        }
        self.level
    }
}
