//! A headset with one central button. Some send separate next, previous
//! and stop keys. Others send only play or pause, so the shell times the
//! press: one tap is next, two are previous, a hold is stop.

use gh0st_core::player::Verb;

/// A second press within this makes a double tap.
pub const DOUBLE_MS: u64 = 350;
/// A press held this long is stop.
pub const LONG_MS: u64 = 700;

#[derive(Default)]
pub struct MediaGesture {
    /// When the button went down.
    down: Option<u64>,
    /// When a short release becomes next.
    single: Option<u64>,
    /// A double or a long already ran: its release means nothing.
    handled: bool,
}

impl MediaGesture {
    /// A press or release. `Some` is what to ask of the player now.
    pub fn key(&mut self, value: i32, now: u64) -> Option<Verb> {
        match value {
            1 => {
                if self.down.is_some() {
                    return None;
                }
                if self.single.take().is_some() {
                    self.handled = true;
                    return Some(Verb::Previous);
                }
                self.down = Some(now);
                self.handled = false;
                None
            }
            0 => {
                if self.handled {
                    self.handled = false;
                    return None;
                }
                let t = self.down.take()?;
                if now.saturating_sub(t) >= LONG_MS {
                    return None;
                }
                self.single = Some(now + DOUBLE_MS);
                None
            }
            _ => None,
        }
    }

    /// A timer: a held press becomes stop, a short one becomes next.
    pub fn tick(&mut self, now: u64) -> Option<Verb> {
        if let Some(t) = self.down
            && now >= t + LONG_MS
        {
            self.down = None;
            self.handled = true;
            return Some(Verb::Stop);
        }
        if self.single.is_some_and(|at| now >= at) {
            self.single = None;
            return Some(Verb::Next);
        }
        None
    }

    /// When the next tick is due, while a press waits.
    pub fn next_at(&self) -> Option<u64> {
        match (self.down, self.single) {
            (Some(t), _) => Some(t + LONG_MS),
            (None, Some(at)) => Some(at),
            _ => None,
        }
    }

    pub fn reset(&mut self) {
        *self = MediaGesture::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_is_next_two_are_previous_and_a_hold_is_stop() {
        let mut g = MediaGesture::default();
        assert_eq!(g.key(1, 1000), None);
        assert_eq!(g.key(0, 1100), None);
        assert_eq!(g.next_at(), Some(1450));
        assert_eq!(g.tick(1449), None);
        assert_eq!(g.tick(1450), Some(Verb::Next));
        assert_eq!(g.next_at(), None);

        assert_eq!(g.key(1, 2000), None);
        assert_eq!(g.key(0, 2050), None);
        assert_eq!(g.key(1, 2100), Some(Verb::Previous));
        assert_eq!(g.key(0, 2150), None);
        assert_eq!(g.next_at(), None);

        assert_eq!(g.key(1, 3000), None);
        assert_eq!(g.next_at(), Some(3700));
        assert_eq!(g.tick(3699), None);
        assert_eq!(g.tick(3700), Some(Verb::Stop));
        assert_eq!(g.key(0, 3800), None);
        assert_eq!(g.next_at(), None);
    }

    #[test]
    fn a_press_that_ends_after_the_long_time_is_stop_once() {
        let mut g = MediaGesture::default();
        assert_eq!(g.key(1, 1000), None);
        assert_eq!(g.tick(1700), Some(Verb::Stop));
        assert_eq!(g.tick(2000), None);
        assert_eq!(g.key(0, 2000), None);
    }
}
