use tauri::{
    App, Manager, WebviewWindowBuilder,
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

/// Handles a [`TrayIconEvent`].
fn handle_event(tray_icon: &TrayIcon, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        let app_handle = tray_icon.app_handle();

        if let Some(window) = app_handle.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        } else if let Some(window_config) = app_handle
            .config()
            .app
            .windows
            .iter()
            .find(|w| w.label == "main")
            .or_else(|| app_handle.config().app.windows.first())
        {
            if let Ok(builder) = WebviewWindowBuilder::from_config(app_handle, window_config) {
                let _ = builder.build();
            }
        }
    }
}

/// Registers the [App]'s [`TrayIcon`].
pub fn register_tray_icon(app: &App) -> Result<TrayIcon, tauri::Error> {
    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("oxide-imp")
        .on_tray_icon_event(handle_event)
        .build(app)
}
