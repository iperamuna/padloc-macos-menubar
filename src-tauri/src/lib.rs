use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, PhysicalPosition, WindowEvent,
};

fn hide_and_lock(window: &tauri::WebviewWindow) {
    if tauri_plugin_biometric_keystore::is_prompt_active() {
        return;
    }
    let _ = window.eval("window.__padlocAutoLock && window.__padlocAutoLock()");
    let _ = window.hide();
}

fn toggle_window(app: &tauri::AppHandle, tray_rect: Option<tauri::Rect>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    if window.is_visible().unwrap_or(false) {
        hide_and_lock(&window);
        return;
    }

    if let Some(rect) = tray_rect {
        if let Ok(win_size) = window.outer_size() {
            let monitors = window.available_monitors().unwrap_or_default();

            // Determine the monitor containing the clicked tray icon.
            let target_monitor = monitors.iter().find(|m| {
                let s = m.scale_factor();
                let tp = rect.position.to_physical::<f64>(s);
                let mp = m.position();
                let ms = m.size();
                tp.x >= mp.x as f64
                    && tp.x < (mp.x + ms.width as i32) as f64
                    && tp.y >= mp.y as f64
                    && tp.y < (mp.y + ms.height as i32) as f64
            });

            let scale = target_monitor
                .map(|m| m.scale_factor())
                .unwrap_or_else(|| window.scale_factor().unwrap_or(1.0));
            let tray_pos = rect.position.to_physical::<f64>(scale);
            let tray_size = rect.size.to_physical::<f64>(scale);

            let mut x = tray_pos.x + (tray_size.width / 2.0) - (win_size.width as f64 / 2.0);
            let y = tray_pos.y + tray_size.height + (6.0 * scale);

            if let Some(monitor) = target_monitor {
                let mon_pos = monitor.position();
                let mon_size = monitor.size();
                let min_x = mon_pos.x as f64 + (8.0 * scale);
                let max_x =
                    (mon_pos.x + mon_size.width as i32) as f64 - win_size.width as f64 - (8.0 * scale);
                if x < min_x {
                    x = min_x;
                } else if x > max_x {
                    x = max_x;
                }
            }

            let _ = window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
        }
    }

    let _ = window.show();
    let _ = window.set_focus();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_privacy_cover::init())
        .plugin(tauri_plugin_biometric_keystore::init())
        .plugin(tauri_plugin_file_sharing::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let toggle_i = MenuItem::with_id(app, "toggle", "Show / Hide Siyalude Vault", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit Siyalude Vault", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_i, &quit_i])?;

            let tray_icon = Image::from_bytes(include_bytes!("../icons/32x32.png"))?;

            TrayIconBuilder::with_id("siyalude-vault-tray")
                .icon(tray_icon)
                .tooltip("Siyalude Vault")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle_window(app, None),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        rect,
                        ..
                    } = event
                    {
                        toggle_window(tray.app_handle(), Some(rect));
                    }
                })
                .build(app)?;

            if let Some(window) = app.get_webview_window("main") {
                let win_clone = window.clone();
                window.on_window_event(move |event| match event {
                    WindowEvent::Focused(false) => {
                        hide_and_lock(&win_clone);
                    }
                    WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        hide_and_lock(&win_clone);
                    }
                    _ => {}
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Siyalude Vault menubar application");
}
