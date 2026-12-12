//! Touch scrolling uses dp for both the drag threshold and release velocity.
use std::time::Instant;

/// The foremost visible target owns a point. Adjacent edges belong to one target.
pub(super) fn target_at<T: Copy>(
    targets: &[([f32; 4], T)],
    [x, y]: [f32; 2],
) -> Option<([f32; 4], T)> {
    targets
        .iter()
        .rev()
        .copied()
        .find(|([left, top, w, h], _)| {
            (*left..*left + *w).contains(&x) && (*top..*top + *h).contains(&y)
        })
}

/// Scroll only enough to reveal the selected row, retaining the current offset.
pub(super) fn reveal(scroll: f32, row: [f32; 4], view: [f32; 3]) -> f32 {
    let [top, bottom, maximum] = view;
    let adjustment = if row[1] < top {
        row[1] - top
    } else if row[1] + row[3] > bottom {
        row[1] + row[3] - bottom
    } else {
        0.0
    };
    (scroll + adjustment).clamp(0.0, maximum.max(0.0))
}
pub(super) struct Drag {
    origin: [f64; 2],
    previous_y: f64,
    sampled_at: Instant,
    velocity: f32,
    pub(super) moved: bool,
    pub(super) horizontal: bool,
}

impl Drag {
    pub(super) fn new(x: f64, y: f64) -> Self {
        Self {
            origin: [x, y],
            previous_y: y,
            sampled_at: Instant::now(),
            velocity: 0.0,
            moved: false,
            horizontal: false,
        }
    }

    /// Keep a drag bound to where it started, even after the finger crosses the rail or footer.
    pub(super) fn in_list(
        &self,
        view: Option<[f32; 3]>,
        [left, right]: [f32; 2],
        density: f32,
    ) -> bool {
        let [x, y] = self.origin.map(|p| p as f32 / density);
        view.is_some_and(|[top, bottom, max]| {
            max > 0.0 && (left..right).contains(&x) && (top..bottom).contains(&y)
        })
    }

    pub(super) fn update(&mut self, x: f64, y: f64, density: f64) -> f32 {
        self.update_at(x, y, density, Instant::now())
    }

    fn update_at(&mut self, x: f64, y: f64, density: f64, now: Instant) -> f32 {
        let density = density.max(0.01);
        // Lock the first intentional movement. A vertical swipe starting on
        // a slider must not change its value, even if the finger later veers.
        let dx = x - self.origin[0];
        let dy = y - self.origin[1];
        if !self.moved && dx.hypot(dy) > 12.0 * density {
            self.moved = true;
            self.horizontal = dx.abs() > dy.abs();
        }
        let delta = if self.moved {
            ((self.previous_y - y) / density) as f32
        } else {
            0.0
        };
        let dt = now.duration_since(self.sampled_at).as_secs_f32().max(0.001);
        self.sampled_at = now;
        self.previous_y = y;
        // Smooth short, unevenly spaced samples without keeping old momentum after a pause.
        self.velocity += (delta / dt - self.velocity) * (1.0 - (-32.0 * dt).exp());
        delta
    }

    pub(super) fn release(self, now: Instant) -> Option<Fling> {
        (self.moved
            && self.velocity.abs() > 100.0
            && now.duration_since(self.sampled_at).as_millis() < 80)
            .then_some(Fling {
                velocity: self.velocity.clamp(-3600.0, 3600.0),
                last: now,
            })
    }
}

/// Integrating friction over the frame keeps the distance consistent across refresh rates.
pub(super) struct Fling {
    velocity: f32,
    last: Instant,
}

impl Fling {
    pub(super) fn next(&mut self, now: Instant) -> Option<f32> {
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if dt > 0.2 || self.velocity.abs() < 12.0 {
            return None;
        }
        let previous = self.velocity;
        self.velocity *= (-7.0 * dt).exp();
        Some((previous - self.velocity) / 7.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_overlay_changes_the_pressed_target_even_at_the_same_position() {
        let controls = [
            ([8.0, 10.0, 32.0, 40.0], "back"),
            ([40.0, 10.0, 32.0, 40.0], "details"),
            ([16.0, 16.0, 50.0, 30.0], "close"),
        ];
        let point = [40.0, 24.0];
        assert_eq!(target_at(&controls[..1], point), None);
        assert_eq!(target_at(&controls[..2], point).unwrap().1, "details");
        assert_eq!(target_at(&controls, point).unwrap().1, "close");
    }

    #[test]
    fn slider_direction_locks_only_after_passing_the_threshold() {
        let mut drag = Drag::new(200.0, 600.0);
        drag.update(210.0, 600.0, 2.0);
        assert!(!drag.moved);
        drag.update(211.0, 560.0, 2.0);
        drag.update(300.0, 540.0, 2.0);
        assert!(drag.moved && !drag.horizontal);
        let mut drag = Drag::new(200.0, 600.0);
        drag.update(235.0, 595.0, 2.0);
        drag.update(240.0, 505.0, 2.0);
        assert!(drag.moved && drag.horizontal);
    }

    #[test]
    fn focus_scroll_reveals_rows_in_both_directions_and_stops_at_bounds() {
        assert_eq!(
            reveal(0.0, [0.0, 350.0, 100.0, 60.0], [100.0, 400.0, 500.0]),
            10.0
        );
        assert_eq!(
            reveal(200.0, [0.0, 80.0, 100.0, 60.0], [100.0, 400.0, 500.0]),
            180.0
        );
        assert_eq!(
            reveal(20.0, [0.0, 150.0, 100.0, 60.0], [100.0, 400.0, 500.0]),
            20.0
        );
        assert_eq!(
            reveal(490.0, [0.0, 700.0, 100.0, 60.0], [100.0, 400.0, 500.0]),
            500.0
        );
    }

    #[test]
    fn fast_swipes_coast_then_stop_but_a_held_swipe_does_not() {
        use std::time::Duration;
        let swipe = |hold_ms: u64| {
            let mut drag = Drag::new(0.0, 400.0);
            let start = drag.sampled_at;
            drag.update_at(0.0, 340.0, 2.0, start + Duration::from_millis(20));
            drag.release(start + Duration::from_millis(20 + hold_ms))
        };
        assert!(swipe(120).is_none());
        let distance = |ms: u64| {
            let mut fling = swipe(0).unwrap();
            let start = fling.last;
            let mut sum = 0.0;
            for frame in 1..=100 / ms {
                sum += fling
                    .next(start + Duration::from_millis(frame * ms))
                    .unwrap();
            }
            assert!(fling.next(start + Duration::from_secs(2)).is_none());
            sum
        };
        let slow = distance(20);
        assert!(slow > 0.0 && (slow - distance(5)).abs() < 0.001);
    }

    #[test]
    fn slow_vertical_drag_crosses_the_total_threshold() {
        let mut drag = Drag::new(100.0, 300.0);
        for y in [297.0, 294.0, 291.0, 288.0] {
            assert_eq!(drag.update(100.0, y, 1.0), 0.0);
        }
        assert_eq!(drag.update(100.0, 285.0, 1.0), 3.0);
        assert!(drag.moved);
        assert!(drag.in_list(Some([300.0, 330.0, 50.0]), [90.0, 200.0], 1.0));
        assert_eq!(drag.update(100.0, 290.0, 1.0), -5.0);
    }

    #[test]
    fn swiping_across_the_navigation_does_not_redirect_a_drag() {
        let view = Some([95.0, 380.0, 600.0]);
        let span = [178.0, 742.0];
        let mut rail = Drag::new(120.0, 480.0);
        rail.update(600.0, 400.0, 2.0);
        assert!(!rail.in_list(view, span, 2.0));
        let mut list = Drag::new(600.0, 440.0);
        list.update(120.0, 320.0, 2.0);
        assert!(list.in_list(view, span, 2.0));
        assert!(!Drag::new(600.0, 780.0).in_list(view, span, 2.0));
        assert!(!list.in_list(None, span, 2.0));
    }

    #[test]
    fn density_scales_threshold_and_scroll_together() {
        let mut drag = Drag::new(200.0, 600.0);
        assert_eq!(drag.update(200.0, 580.0, 2.0), 0.0);
        assert_eq!(drag.update(200.0, 570.0, 2.0), 5.0);
        assert!(drag.moved);
    }
}
