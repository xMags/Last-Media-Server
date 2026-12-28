use std::time::Duration;

/// The time in which a glide covers about two thirds of what is left.
const EASE_SECONDS: f32 = 0.055;
const CLOSE_ENOUGH: f32 = 0.5;
/// A stalled frame must not make the page jump.
const LONGEST_STEP: Duration = Duration::from_millis(50);

/// Scrolling that follows a mouse wheel smoothly instead of jumping by whole notches.
/// Positions grow downwards from 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glide {
    target: Option<f32>,
}

impl Glide {
    /// Adds a turn of the wheel to wherever the glide is already heading.
    pub fn push(&mut self, position: f32, distance: f32, furthest: f32) {
        let from = self.target.unwrap_or(position);
        self.target = Some((from + distance).clamp(0.0, furthest.max(0.0)));
    }

    pub fn stop(&mut self) {
        self.target = None;
    }

    pub fn is_moving(&self) -> bool {
        self.target.is_some()
    }

    /// The position after `elapsed`. The glide ends once it arrives.
    pub fn advance(&mut self, position: f32, elapsed: Duration) -> f32 {
        let Some(target) = self.target else {
            return position;
        };
        let elapsed = elapsed.min(LONGEST_STEP).as_secs_f32();
        let next = target + (position - target) * (-elapsed / EASE_SECONDS).exp();
        if (target - next).abs() > CLOSE_ENOUGH {
            return next;
        }
        self.target = None;
        target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(6);

    #[test]
    fn arrives_without_passing_the_target() {
        let mut glide = Glide::default();
        glide.push(0.0, 100.0, 1000.0);
        glide.push(0.0, 100.0, 1000.0);

        let mut position = 0.0;
        let mut frames = 0;
        while glide.is_moving() {
            let next = glide.advance(position, FRAME);
            assert!(next > position && next <= 200.0);
            position = next;
            frames += 1;
        }
        assert_eq!(position, 200.0);
        assert!(frames < 100, "took {frames} frames");
    }

    #[test]
    fn stays_inside_the_page() {
        let mut glide = Glide::default();
        glide.push(950.0, 400.0, 1000.0);
        while glide.is_moving() {
            assert!(glide.advance(999.8, FRAME) <= 1000.0);
        }
        glide.push(0.0, 100.0, -5.0);
        assert_eq!(glide.advance(0.0, FRAME), 0.0);
    }
}
