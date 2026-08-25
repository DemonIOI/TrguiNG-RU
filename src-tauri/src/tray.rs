// TrguiNG - next gen remote GUI for transmission torrent daemon
// Copyright (C) 2023  qu1ck (mail at qu1ck.org)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published
// by the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use std::sync::{Arc, Mutex, OnceLock};

use tauri::{
    async_runtime,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Listener, Manager, State, WebviewWindow, WebviewWindowBuilder,
};
use tokio::sync::oneshot;

use crate::ListenerHandle;

pub const TRAY_ID: &str = "tray";

pub struct TrayText {
    pub show: String,
    pub hide: String,
    pub quit: String,
}

impl Default for TrayText {
    fn default() -> Self {
        TrayText {
            show: "Show".into(),
            hide: "Hide".into(),
            quit: "Quit".into(),
        }
    }
}

static TRAY_TEXT: OnceLock<Mutex<TrayText>> = OnceLock::new();

pub fn set_tray_text(text: TrayText) {
    let lock = TRAY_TEXT.get_or_init(|| Mutex::new(TrayText::default()));
    if let Ok(mut current) = lock.lock() {
        *current = text;
    }
}

fn tray_text() -> TrayText {
    let lock = TRAY_TEXT.get_or_init(|| Mutex::new(TrayText::default()));
    match lock.lock() {
        Ok(current) => current.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

impl Clone for TrayText {
    fn clone(&self) -> Self {
        TrayText {
            show: self.show.clone(),
            hide: self.hide.clone(),
            quit: self.quit.clone(),
        }
    }
}

pub fn create_tray(app: AppHandle) {
    let text = tray_text();
    let menu = create_menu(&app, &text.hide, &text.quit);

    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event);

    #[allow(clippy::single_match)]
    let builder = builder.on_tray_icon_event(|tray, event| {
        match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => {
                #[cfg(not(target_os = "macos"))]
                toggle_main_window(
                    tray.app_handle(),
                    tray.app_handle().get_webview_window("main"),
                );
            }
            _ => {}
        };
        let _ = tray;
    });

    #[cfg(target_os = "linux")]
    let builder = builder.temp_dir_path(dirs::runtime_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("tray-icon")
            .join(&app.config().identifier));

    builder.build(&app).ok();
}

fn create_menu<R>(app: &AppHandle<R>, showhide_text: &str, quit_text: &str) -> tauri::menu::Menu<R>
where
    R: tauri::Runtime,
{
    let hide = MenuItem::with_id(app, "showhide", showhide_text, true, None::<&str>).unwrap();
    let quit = MenuItem::with_id(app, "quit", quit_text, true, None::<&str>).unwrap();
    let separator = PredefinedMenuItem::separator(app).unwrap();
    Menu::with_items(app, &[&hide, &separator, &quit]).unwrap()
}

pub fn set_tray_showhide_text(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let quit_text = tray_text().quit;
        tray.set_menu(Some(create_menu(app, text, &quit_text))).ok();
    }
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id.as_ref() {
        "quit" => {
            exit(app.clone());
        }
        "showhide" => {
            toggle_main_window(app, app.get_webview_window("main"));
        }
        _ => {}
    }
}

pub fn toggle_main_window(app: &AppHandle, window: Option<WebviewWindow>) {
    let text = tray_text();
    match window {
        Some(window) => {
            if !window.is_visible().unwrap() {
                window.show().ok();
                window.unminimize().ok();
                window.set_focus().ok();
                window.emit("window-shown", "").ok();
                set_tray_showhide_text(app, &text.hide);
                return;
            }
            set_tray_showhide_text(app, &text.show);
            async_runtime::spawn(async move {
                close_main(window).await;
            });
        }
        None => {
            let window =
                WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
                    .title("Transmission GUI")
                    .inner_size(1024., 800.)
                    .build()
                    .unwrap();
            set_tray_showhide_text(app, &text.hide);
            window.set_focus().ok();
        }
    }
}

pub fn exit(app: AppHandle) {
    async_runtime::spawn(async move {
        if let Some(window) = app.get_webview_window("main") {
            close_main(window).await;
        }

        let listener_state: State<ListenerHandle> = app.state();
        let mut listener = listener_state.0.write().await;
        listener.stop();
        let appc = app.clone();
        let _ = app.run_on_main_thread(move || {
            appc.cleanup_before_exit();
            std::process::exit(0);
        });
    });
}

async fn close_main(window: WebviewWindow) {
    let (tx, rx) = oneshot::channel::<()>();
    let tx = Arc::new(Mutex::new(Some(tx)));
    window.listen("frontend-done", move |_| {
        if let Some(tx) = tx.lock().unwrap().take() {
            tx.send(()).ok();
        }
    });
    window.emit("exit-requested", ()).ok();
    rx.await.ok();
    window.destroy().ok();
}
