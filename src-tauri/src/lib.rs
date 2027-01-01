use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    Manager, Url, WebviewUrl,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .menu(|handle| {
            let app_name = &handle.package_info().name;
            let about = format!("About {app_name}");
            let hide = format!("Hide {app_name}");
            let quit = format!("Quit {app_name}");
            Menu::with_items(
                handle,
                &[
                    &Submenu::with_items(
                        handle,
                        "File",
                        true,
                        &[
                            &PredefinedMenuItem::about(handle, Some(&about), Default::default())?,
                            &PredefinedMenuItem::separator(handle)?,
                            &PredefinedMenuItem::hide(handle, Some(&hide))?,
                            &PredefinedMenuItem::hide_others(handle, None)?,
                            &PredefinedMenuItem::separator(handle)?,
                            &MenuItem::with_id(handle, "signOut", "Sign Out", true, None::<&str>)?,
                            &PredefinedMenuItem::quit(handle, Some(&quit))?,
                        ],
                    )?,
                    &Submenu::with_items(
                        handle,
                        "Edit",
                        true,
                        &[
                            &PredefinedMenuItem::undo(handle, None)?,
                            &PredefinedMenuItem::redo(handle, None)?,
                            &PredefinedMenuItem::separator(handle)?,
                            &PredefinedMenuItem::cut(handle, None)?,
                            &PredefinedMenuItem::copy(handle, None)?,
                            &PredefinedMenuItem::paste(handle, None)?,
                            &PredefinedMenuItem::select_all(handle, None)?,
                        ],
                    )?,
                    &Submenu::with_items(
                        handle,
                        "View",
                        true,
                        &[
                            &MenuItem::with_id(
                                handle,
                                "singleList",
                                "Single List",
                                true,
                                None::<&str>,
                            )?,
                            &MenuItem::with_id(handle, "board", "Board", true, None::<&str>)?,
                        ],
                    )?,
                    &Submenu::with_items(
                        handle,
                        "Window",
                        true,
                        &[
                            &PredefinedMenuItem::minimize(handle, None)?,
                            &PredefinedMenuItem::fullscreen(handle, None)?,
                            &PredefinedMenuItem::separator(handle)?,
                            &PredefinedMenuItem::close_window(handle, None)?,
                        ],
                    )?,
                ],
            )
        })
        .on_menu_event(|app, event| {
            let Some(window) = app.get_webview_window("main") else {
                return;
            };
            let Some(tasks_url) = app
                .config()
                .app
                .windows
                .iter()
                .find_map(|config| match &config.url {
                    WebviewUrl::External(url) if config.label == window.label() => Some(url),
                    _ => None,
                })
            else {
                return;
            };

            let destination = match event.id().as_ref() {
                "singleList" => tasks_url.clone(),
                "board" => {
                    let mut url = tasks_url.clone();
                    url.set_path("/");
                    url.set_query(None);
                    if let Some((_, account)) =
                        tasks_url.query_pairs().find(|(key, _)| key == "authuser")
                    {
                        url.query_pairs_mut().append_pair("authuser", &account);
                    }
                    url
                }
                "signOut" => {
                    let mut url = Url::parse("https://accounts.google.com/Logout")
                        .expect("valid Google logout URL");
                    url.query_pairs_mut()
                        .append_pair("continue", tasks_url.as_str());
                    url
                }
                _ => return,
            };

            if let Err(error) = window.navigate(destination) {
                eprintln!("Could not navigate Google Tasks: {error}");
            }
        })
        .plugin(tauri_plugin_shell::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
