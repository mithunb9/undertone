use std::time::{Duration, Instant};

const HOLD: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    /// Sent for every modifier, so Shift while holding both repeats `{ cmd: true, opt: true }`.
    Modifiers {
        cmd: bool,
        opt: bool,
    },
    OtherKeyDown,
    /// No key changed, but the time from `wake_at` has come.
    Tick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Start,
    Stop,
}

/// Holding ⌘ and ⌥ for `HOLD` starts dictation, and pressing them again stops it right away.
/// Another key during the hold cancels it.
#[derive(Debug, Default)]
pub struct Hotkey {
    recording: bool,
    press: Press,
}

#[derive(Debug, Default)]
enum Press {
    #[default]
    Idle,
    Since(Instant),
    /// Already acted on or cancelled. Ignored until both keys are up.
    Done,
}

impl Hotkey {
    pub fn step(&mut self, event: KeyEvent, now: Instant) -> Action {
        let mut action = Action::None;

        if self.wake_at().is_some_and(|at| now >= at) {
            self.recording = true;
            self.press = Press::Done;
            action = Action::Start;
        }

        match event {
            KeyEvent::Modifiers {
                cmd: true,
                opt: true,
            } => {
                if let Press::Idle = self.press {
                    if self.recording {
                        self.recording = false;
                        self.press = Press::Done;
                        action = Action::Stop;
                    } else {
                        self.press = Press::Since(now);
                    }
                }
            }
            KeyEvent::Modifiers {
                cmd: false,
                opt: false,
            } => self.press = Press::Idle,
            // exactly one is down
            KeyEvent::Modifiers { .. } => {
                if let Press::Since(_) = self.press {
                    self.press = Press::Idle;
                }
            }
            KeyEvent::OtherKeyDown => {
                if let Press::Since(_) = self.press {
                    self.press = Press::Done;
                }
            }
            KeyEvent::Tick => {}
        }

        action
    }

    /// When `step` needs a `Tick`, if no key event comes first.
    pub fn wake_at(&self) -> Option<Instant> {
        match self.press {
            Press::Since(start) => Some(start + HOLD),
            Press::Idle | Press::Done => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Action::{None, Start, Stop};
    use super::KeyEvent::{OtherKeyDown, Tick};
    use super::*;

    const NEITHER: KeyEvent = KeyEvent::Modifiers {
        cmd: false,
        opt: false,
    };
    const CMD: KeyEvent = KeyEvent::Modifiers {
        cmd: true,
        opt: false,
    };
    const BOTH: KeyEvent = KeyEvent::Modifiers {
        cmd: true,
        opt: true,
    };
    const HELD: u64 = HOLD.as_millis() as u64;

    fn run(events: &[(u64, KeyEvent)]) -> Vec<Action> {
        let start = Instant::now();
        let mut hotkey = Hotkey::default();
        events
            .iter()
            .map(|&(ms, event)| hotkey.step(event, start + Duration::from_millis(ms)))
            .collect()
    }

    #[test]
    fn hold_starts_before_release() {
        assert_eq!(
            run(&[(0, CMD), (10, BOTH), (10 + HELD, Tick), (2000, NEITHER)]),
            [None, None, Start, None]
        );
    }

    #[test]
    fn next_press_stops_immediately() {
        assert_eq!(
            run(&[(0, BOTH), (HELD, Tick), (2000, NEITHER), (5000, BOTH)]),
            [None, Start, None, Stop]
        );
    }

    #[test]
    fn holding_the_stop_press_does_not_restart() {
        assert_eq!(
            run(&[
                (0, BOTH),
                (HELD, Tick),
                (2000, NEITHER),
                (5000, BOTH),
                (9000, BOTH),
                (9100, Tick),
                (9200, NEITHER),
            ]),
            [None, Start, None, Stop, None, None, None]
        );
    }

    #[test]
    fn can_start_again_after_stopping() {
        assert_eq!(
            run(&[
                (0, BOTH),
                (HELD, Tick),
                (2000, NEITHER),
                (5000, BOTH),
                (5050, NEITHER),
                (6000, BOTH),
                (6000 + HELD, Tick),
            ]),
            [None, Start, None, Stop, None, None, Start]
        );
    }

    #[test]
    fn quick_tap_does_not_start() {
        assert_eq!(
            run(&[(0, BOTH), (HELD - 1, NEITHER), (2000, Tick)]),
            [None, None, None]
        );
    }

    #[test]
    fn early_tick_does_not_start() {
        assert_eq!(run(&[(0, BOTH), (HELD - 1, Tick)]), [None, None]);
    }

    #[test]
    fn release_can_arrive_before_the_tick() {
        assert_eq!(
            run(&[(0, BOTH), (HELD, NEITHER), (2000, BOTH)]),
            [None, Start, Stop]
        );
    }

    #[test]
    fn repeated_modifiers_keep_the_start_time() {
        assert_eq!(
            run(&[(0, BOTH), (HELD / 2, BOTH), (HELD, Tick), (HELD + 1, BOTH)]),
            [None, None, Start, None]
        );
    }

    #[test]
    fn releasing_one_key_ends_the_hold() {
        assert_eq!(
            run(&[(0, BOTH), (HELD / 2, CMD), (HELD, Tick)]),
            [None, None, None]
        );
    }

    #[test]
    fn slipping_off_one_key_after_start_does_not_stop() {
        assert_eq!(
            run(&[(0, BOTH), (HELD, Tick), (1000, CMD), (1100, BOTH)]),
            [None, Start, None, None]
        );
    }

    #[test]
    fn another_key_cancels_until_both_keys_are_up() {
        assert_eq!(
            run(&[
                (0, BOTH),
                (50, OtherKeyDown),
                (HELD, Tick),
                (1000, CMD),
                (1100, BOTH),
                (3000, Tick),
                (4000, NEITHER),
                (5000, BOTH),
                (5000 + HELD, Tick),
            ]),
            [None, None, None, None, None, None, None, None, Start]
        );
    }

    #[test]
    fn typing_never_starts_or_stops() {
        assert_eq!(
            run(&[
                (0, OtherKeyDown),
                (100, BOTH),
                (100 + HELD, Tick),
                (1000, OtherKeyDown),
                (2000, NEITHER),
                (3000, OtherKeyDown),
                (4000, BOTH),
            ]),
            [None, None, Start, None, None, None, Stop]
        );
    }

    #[test]
    fn one_modifier_does_nothing() {
        assert_eq!(run(&[(0, CMD), (2000, NEITHER)]), [None, None]);
    }

    #[test]
    fn wakes_only_during_a_hold() {
        let now = Instant::now();
        let mut hotkey = Hotkey::default();
        assert_eq!(hotkey.wake_at(), Option::None);
        hotkey.step(BOTH, now);
        assert_eq!(hotkey.wake_at(), Some(now + HOLD));
        hotkey.step(Tick, now + HOLD);
        assert_eq!(hotkey.wake_at(), Option::None);
    }
}
