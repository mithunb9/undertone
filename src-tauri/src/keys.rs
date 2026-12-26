use std::{sync::mpsc::Sender, thread, time::Duration, time::Instant};

use core_foundation::runloop::CFRunLoop;
use core_graphics::event::{
    CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType, CallbackResult,
};
use objc2_core_graphics::{CGPreflightListenEventAccess, CGRequestListenEventAccess};

use crate::hotkey::KeyEvent;

const RETRY: Duration = Duration::from_secs(2);

pub fn spawn(events: Sender<(KeyEvent, Instant)>) {
    thread::spawn(move || {
        if !CGPreflightListenEventAccess() {
            eprintln!("keys: waiting for Input Monitoring permission");
            CGRequestListenEventAccess();
        }
        // `listen` returns when macOS refuses or disables the tap, so make a new one.
        loop {
            if listen(&events).is_err() {
                thread::sleep(RETRY);
            }
        }
    });
}

fn listen(events: &Sender<(KeyEvent, Instant)>) -> Result<(), ()> {
    let send = |event| {
        let _ = events.send((event, Instant::now()));
    };

    CGEventTap::with_enabled(
        CGEventTapLocation::Session,
        CGEventTapPlacement::TailAppendEventTap,
        CGEventTapOptions::ListenOnly,
        vec![CGEventType::FlagsChanged, CGEventType::KeyDown],
        |_, kind, event| {
            match kind {
                CGEventType::FlagsChanged => {
                    let flags = event.get_flags();
                    send(KeyEvent::Modifiers {
                        cmd: flags.contains(CGEventFlags::CGEventFlagCommand),
                        opt: flags.contains(CGEventFlags::CGEventFlagAlternate),
                    });
                }
                CGEventType::KeyDown => send(KeyEvent::OtherKeyDown),
                CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                    // A release may have been missed. Cancel any hold in progress, then report both
                    // keys up so the next press counts.
                    send(KeyEvent::OtherKeyDown);
                    send(KeyEvent::Modifiers {
                        cmd: false,
                        opt: false,
                    });
                    CFRunLoop::get_current().stop();
                }
                _ => {}
            }
            CallbackResult::Keep
        },
        CFRunLoop::run_current,
    )
}
