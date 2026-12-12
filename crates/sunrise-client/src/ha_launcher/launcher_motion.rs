//! Springs for the launcher's immediate-mode UI. Positions are in logical units
//! (nav slots or dp), so a change of density never needs a new animation.
#[derive(Clone, Copy, Default)]
pub(super) struct Spring {
    pub(super) value: f32,
    velocity: f32,
}

impl Spring {
    pub(super) fn at(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    /// Exact solution for a damped oscillator over one frame. Changing the
    /// target preserves momentum, even if a tap interrupts a previous move.
    pub(super) fn advance(&mut self, target: f32, dt: f32, decay: f32, frequency: f32) {
        if dt >= 0.5 {
            *self = Self::at(target);
            return;
        }
        let offset = self.value - target;
        if offset == 0.0 && self.velocity == 0.0 {
            return;
        }
        let (sin, cos) = (frequency * dt).sin_cos();
        let envelope = (-decay * dt).exp();
        let b = (self.velocity + decay * offset) / frequency;
        let next = envelope * (offset * cos + b * sin);
        self.velocity = envelope * frequency * (b * cos - offset * sin) - decay * next;
        self.value = target + next;
        if next.abs() < 0.001 && self.velocity.abs() < 0.02 {
            *self = Self::at(target);
        }
    }

    pub(super) fn moving(&self, target: f32) -> bool {
        self.value != target || self.velocity != 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_follows_the_same_path_at_different_refresh_rates() {
        let run = |hz: usize| {
            let mut s = Spring::default();
            for _ in 0..hz / 10 {
                s.advance(6.0, 1.0 / hz as f32, 24.0, 16.0);
            }
            s
        };
        let mut s = run(30);
        assert!((s.value - run(120).value).abs() < 0.00001);
        let before = s.value;
        s.advance(1.0, 0.001, 24.0, 16.0);
        assert!(s.value > before, "retargeting keeps velocity");
        for _ in 0..60 {
            s.advance(1.0, 1.0 / 60.0, 24.0, 16.0);
        }
        assert!(!s.moving(1.0));
    }

    #[test]
    fn resume_settles_without_replaying_old_motion() {
        let mut s = Spring::at(12.0);
        s.advance(0.0, 0.033, 20.0, 18.0);
        assert!(s.moving(0.0));
        s.advance(0.0, 20.0, 20.0, 18.0);
        assert!(!s.moving(0.0));
    }
}
