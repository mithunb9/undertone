use objc2_app_kit::{NSAnimatablePropertyContainer, NSAnimationContext, NSPanel, NSScreen};
use objc2_foundation::{MainThreadMarker, NSPoint};
use tauri::{AppHandle, LogicalSize};
use tauri_nspanel::{CollectionBehavior, ManagerExt, PanelBuilder, PanelLevel, StyleMask};

const LABEL: &str = "overlay";
const WIDTH: f64 = 160.0;
const HEIGHT: f64 = 48.0;
const CENTER_FROM_TOP: f64 = 0.8;
const FADE_SECONDS: f64 = 0.14;

// In its own module because the macro imports names that clash with ours.
mod panel {
    tauri_nspanel::tauri_panel! {
        panel!(OverlayPanel {
            config: {
                can_become_key_window: false,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let panel = PanelBuilder::<_, panel::OverlayPanel>::new(app, LABEL)
        .size(LogicalSize::new(WIDTH, HEIGHT).into())
        .level(PanelLevel::Status)
        .style_mask(StyleMask::empty().borderless().nonactivating_panel())
        .collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .full_screen_auxiliary()
                .stationary()
                .ignores_cycle(),
        )
        .alpha_value(0.0)
        .transparent(true)
        .has_shadow(false)
        .hides_on_deactivate(false)
        .ignores_mouse_events(true)
        .with_window(|window| {
            window
                .decorations(false)
                .transparent(true)
                .resizable(false)
                .focused(false)
                .visible(false)
        })
        .build()?;
    panel.order_front_regardless();
    Ok(())
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    let handle = app.clone();
    let result = app.run_on_main_thread(move || {
        let Ok(panel) = handle.get_webview_panel(LABEL) else {
            return;
        };
        let panel = panel.as_panel();
        if visible {
            move_to_active_screen(panel);
        }
        fade(panel, if visible { 1.0 } else { 0.0 });
    });
    if let Err(error) = result {
        eprintln!("overlay: {error}");
    }
}

fn move_to_active_screen(panel: &NSPanel) {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    // Despite the name, `mainScreen` is the screen with the focused window.
    let Some(screen) = NSScreen::mainScreen(main_thread) else {
        return;
    };
    let screen = screen.frame();
    let size = panel.frame().size;
    // AppKit measures y from the bottom of the screen.
    panel.setFrameOrigin(NSPoint::new(
        screen.origin.x + (screen.size.width - size.width) / 2.0,
        screen.origin.y + screen.size.height * (1.0 - CENTER_FROM_TOP) - size.height / 2.0,
    ));
}

fn fade(panel: &NSPanel, alpha: f64) {
    NSAnimationContext::beginGrouping();
    NSAnimationContext::currentContext().setDuration(FADE_SECONDS);
    panel.animator().setAlphaValue(alpha);
    NSAnimationContext::endGrouping();
}
