use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Instant,
};

use tauri::AppHandle;

use crate::{
    hotkey::{Action, Hotkey, KeyEvent},
    overlay,
};

pub fn run(app: &AppHandle, events: Receiver<(KeyEvent, Instant)>) {
    let mut hotkey = Hotkey::default();
    while let Some((event, now)) = next_event(&events, hotkey.wake_at()) {
        let action = hotkey.step(event, now);
        match action {
            Action::None => continue,
            Action::Start => overlay::set_visible(app, true),
            Action::Stop => overlay::set_visible(app, false),
        }
        eprintln!("hotkey: {action:?}");
    }
}

/// Waits for a key event, or returns a `Tick` at `wake_at`. `None` means the sender is gone.
fn next_event(
    events: &Receiver<(KeyEvent, Instant)>,
    wake_at: Option<Instant>,
) -> Option<(KeyEvent, Instant)> {
    let Some(wake_at) = wake_at else {
        return events.recv().ok();
    };
    match events.recv_timeout(wake_at.saturating_duration_since(Instant::now())) {
        Ok(event) => Some(event),
        Err(RecvTimeoutError::Timeout) => Some((KeyEvent::Tick, Instant::now())),
        Err(RecvTimeoutError::Disconnected) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn ticks_at_the_wake_time() {
        let (_sender, events) = mpsc::channel();
        let wake_at = Instant::now() + Duration::from_millis(20);
        let (event, now) = next_event(&events, Some(wake_at)).unwrap();
        assert_eq!(event, KeyEvent::Tick);
        assert!(now >= wake_at);
    }

    #[test]
    fn key_events_come_before_the_tick() {
        let (sender, events) = mpsc::channel();
        let sent = (KeyEvent::OtherKeyDown, Instant::now());
        sender.send(sent).unwrap();
        let wake_at = Instant::now() + Duration::from_secs(5);
        assert_eq!(next_event(&events, Some(wake_at)), Some(sent));
    }
}
