//! Track total drag distance separately from per-event scroll deltas.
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

/// The finger that owns the launcher's touch gesture. A second finger that lands while one is
/// already down is ignored until the owner lifts, so an extra finger cannot jump the scroll,
/// grab a slider or tap the button under it by accident.
#[derive(Default)]
pub(super) struct TouchOwner(Option<u64>);

impl TouchOwner {
    /// A finger touched down: whether it takes the gesture (no finger owned it).
    pub(super) fn start(&mut self, id: u64) -> bool {
        if self.0.is_none() {
            self.0 = Some(id);
            true
        } else {
            false
        }
    }

    /// Whether `id` is the finger the current gesture belongs to.
    pub(super) fn owns(&self, id: u64) -> bool {
        self.0 == Some(id)
    }

    /// The owner lifted, or its touch was cancelled: the next finger starts a new gesture.
    pub(super) fn release(&mut self, id: u64) {
        if self.0 == Some(id) {
            self.0 = None;
        }
    }

    /// The gesture is over whatever finger it belonged to (the window lost focus, an editor opened).
    pub(super) fn clear(&mut self) {
        self.0 = None;
    }
}

pub(super) struct Drag {
    origin: [f64; 2],
    previous_y: f64,
    pub(super) moved: bool,
}

impl Drag {
    pub(super) fn new(x: f64, y: f64) -> Self {
        Self {
            origin: [x, y],
            previous_y: y,
            moved: false,
        }
    }

    pub(super) fn origin_y(&self) -> f64 {
        self.origin[1]
    }

    pub(super) fn update(&mut self, x: f64, y: f64, density: f64) -> f32 {
        let density = density.max(0.01);
        self.moved |= (x - self.origin[0]).hypot(y - self.origin[1]) > 12.0 * density;
        let delta = if self.moved {
            ((self.previous_y - y) / density) as f32
        } else {
            0.0
        };
        self.previous_y = y;
        delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn slow_vertical_drag_crosses_the_total_threshold() {
        let mut drag = Drag::new(100.0, 300.0);
        for y in [297.0, 294.0, 291.0, 288.0] {
            assert_eq!(drag.update(100.0, y, 1.0), 0.0);
        }
        assert_eq!(drag.update(100.0, 285.0, 1.0), 3.0);
        assert!(drag.moved);
        assert_eq!(drag.origin_y(), 300.0);
        assert_eq!(drag.update(100.0, 290.0, 1.0), -5.0);
    }

    #[test]
    fn density_scales_threshold_and_scroll_together() {
        let mut drag = Drag::new(200.0, 600.0);
        assert_eq!(drag.update(200.0, 580.0, 2.0), 0.0);
        assert_eq!(drag.update(200.0, 570.0, 2.0), 5.0);
        assert!(drag.moved);
    }

    #[test]
    fn only_the_first_finger_owns_a_gesture_until_it_lifts() {
        let mut owner = TouchOwner::default();
        assert!(owner.start(7));
        // A second finger down while the first still drags takes nothing.
        assert!(!owner.start(8));
        assert!(owner.owns(7));
        assert!(!owner.owns(8));
        // The second finger lifting leaves the first one's gesture alone.
        owner.release(8);
        assert!(owner.owns(7));
        // The owner lifting ends the gesture; a new finger starts the next one.
        owner.release(7);
        assert!(!owner.owns(7));
        assert!(owner.start(8));
        assert!(owner.owns(8));
        // Losing the window ends the gesture whatever finger held it.
        owner.clear();
        assert!(!owner.owns(8));
    }
}
