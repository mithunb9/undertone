mod coordinator;
mod hotkey;
mod keys;
mod overlay;

use std::{sync::mpsc, thread};

pub fn run() {
    tauri::Builder::default()
        .activate_ignoring_other_apps(false)
        .plugin(tauri_nspanel::init())
        .setup(|app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            overlay::create(app.handle())?;

            let (sender, receiver) = mpsc::channel();
            keys::spawn(sender);
            let handle = app.handle().clone();
            thread::spawn(move || coordinator::run(&handle, receiver));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start undertone");
}
