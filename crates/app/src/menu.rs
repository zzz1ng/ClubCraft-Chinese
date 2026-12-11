//! Native menu bar (macOS): ClubCraft ▸ About / Settings… (⌘,) / Quit, File, Edit, View,
//! Playback, Window and Help. Other platforms keep the in-window toolbar.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))] // only the macOS menu bar sends these
pub enum MenuCmd {
    Settings,
    NewMix,
    AddMusic,
    ImportDjStudio,
    ExportMix,
    ExportVirtualDj,
    SaveMix,
    ViewHome,
    ViewLibrary,
    ViewStudio,
    ViewLive,
    MashupFinder,
    Undo,
    Redo,
    PlayPause,
    OpenDataFolder,
    Help,
}

#[cfg(target_os = "macos")]
mod imp {
    use super::MenuCmd;
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

    pub struct AppMenu {
        _menu: Menu,
    }

    const ITEMS: &[(&str, MenuCmd)] = &[
        ("settings", MenuCmd::Settings),
        ("new-mix", MenuCmd::NewMix),
        ("add-music", MenuCmd::AddMusic),
        ("import-djs", MenuCmd::ImportDjStudio),
        ("export-mix", MenuCmd::ExportMix),
        ("export-vdj", MenuCmd::ExportVirtualDj),
        ("save-mix", MenuCmd::SaveMix),
        ("view-home", MenuCmd::ViewHome),
        ("view-library", MenuCmd::ViewLibrary),
        ("view-studio", MenuCmd::ViewStudio),
        ("view-live", MenuCmd::ViewLive),
        ("mashups", MenuCmd::MashupFinder),
        ("undo", MenuCmd::Undo),
        ("redo", MenuCmd::Redo),
        ("play-pause", MenuCmd::PlayPause),
        ("data-folder", MenuCmd::OpenDataFolder),
        ("help", MenuCmd::Help),
    ];

    fn item(id: &str, text: &str, acc: Option<(Modifiers, Code)>) -> MenuItem {
        MenuItem::with_id(id, text, true, acc.map(|(m, c)| Accelerator::new(m, c)))
    }

    impl AppMenu {
        /// Build and install the menu bar; menu clicks wake the UI through `ctx`.
        pub fn install(ctx: &eframe::egui::Context) -> Option<AppMenu> {
            let cmd = Modifiers::META;
            let about = AboutMetadata {
                name: Some("ClubCraft".into()),
                version: Some(env!("CARGO_PKG_VERSION").into()),
                comments: Some("Open-source DJ studio and live performance app with stem separation.".into()),
                ..Default::default()
            };
            let app_menu = Submenu::with_items(
                "ClubCraft",
                true,
                &[
                    &PredefinedMenuItem::about(Some("关于 ClubCraft"), Some(about)),
                    &PredefinedMenuItem::separator(),
                    &item("settings", "设置…", Some((cmd, Code::Comma))),
                    &PredefinedMenuItem::separator(),
                    &PredefinedMenuItem::services(None),
                    &PredefinedMenuItem::separator(),
                    &PredefinedMenuItem::hide(None),
                    &PredefinedMenuItem::hide_others(None),
                    &PredefinedMenuItem::show_all(None),
                    &PredefinedMenuItem::separator(),
                    &PredefinedMenuItem::quit(None),
                ],
            )
            .ok()?;
            let file = Submenu::with_items(
                "文件",
                true,
                &[
                    &item("new-mix", "新建混音", Some((cmd, Code::KeyN))),
                    &item("add-music", "添加音乐文件夹…", Some((cmd, Code::KeyO))),
                    &item("save-mix", "保存混音", Some((cmd, Code::KeyS))),
                    &PredefinedMenuItem::separator(),
                    &item("import-djs", "导入 DJ.Studio 项目", None),
                    &item("export-mix", "将混音导出为音频…", Some((cmd, Code::KeyE))),
                    &item("export-vdj", "将标记导出到 VirtualDJ…", None),
                    &PredefinedMenuItem::separator(),
                    &item("data-folder", "显示数据文件夹", None),
                    &PredefinedMenuItem::separator(),
                    &PredefinedMenuItem::close_window(None),
                ],
            )
            .ok()?;
            let edit = Submenu::with_items(
                "编辑",
                true,
                &[
                    // ClubCraft's own undo (the system items would swallow ⌘Z for the window's
                    // empty undo manager). No key equivalents: ⌘Z / ⇧⌘Z reach the app, so
                    // text fields keep their own undo too.
                    &item("undo", "撤销混音编辑  (⌘Z)", None),
                    &item("redo", "重做混音编辑  (⇧⌘Z)", None),
                    &PredefinedMenuItem::separator(),
                    &PredefinedMenuItem::cut(None),
                    &PredefinedMenuItem::copy(None),
                    &PredefinedMenuItem::paste(None),
                    &PredefinedMenuItem::select_all(None),
                ],
            )
            .ok()?;
            let view = Submenu::with_items(
                "视图",
                true,
                &[
                    &item("view-home", "首页", Some((cmd, Code::Digit1))),
                    &item("view-library", "音乐库", Some((cmd, Code::Digit2))),
                    &item("view-studio", "工具", Some((cmd, Code::Digit3))),
                    &item("view-live", "直播", Some((cmd, Code::Digit4))),
                    &PredefinedMenuItem::separator(),
                    &item("mashups", "混搭查找器…", Some((cmd | Modifiers::SHIFT, Code::KeyM))),
                    &PredefinedMenuItem::separator(),
                    &PredefinedMenuItem::fullscreen(None),
                ],
            )
            .ok()?;
            let playback = Submenu::with_items("播放", true, &[&item("play-pause", "播放 / 暂停混音", None)]).ok()?;
            let window = Submenu::with_items("窗口", true, &[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::fullscreen(None)]).ok()?;
            let help = Submenu::with_items("帮助", true, &[&item("help", "ClubCraft 帮助", None)]).ok()?;
            let menu = Menu::with_items(&[&app_menu, &file, &edit, &view, &playback, &window, &help]).ok()?;
            menu.init_for_nsapp();
            log::info!("native menu bar installed");
            window.set_as_windows_menu_for_nsapp();
            let ctx = ctx.clone();
            MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
                PENDING.lock().push(e.id.0.clone());
                ctx.request_repaint();
            }));
            Some(AppMenu { _menu: menu })
        }

        pub fn poll(&self) -> Vec<MenuCmd> {
            let ids: Vec<String> = std::mem::take(&mut *PENDING.lock());
            ids.iter().filter_map(|id| ITEMS.iter().find(|(k, _)| k == id).map(|(_, c)| *c)).collect()
        }
    }

    static PENDING: parking_lot::Mutex<Vec<String>> = parking_lot::const_mutex(Vec::new());
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::MenuCmd;
    pub struct AppMenu;
    impl AppMenu {
        pub fn install(_ctx: &eframe::egui::Context) -> Option<AppMenu> {
            None
        }
        pub fn poll(&self) -> Vec<MenuCmd> {
            Vec::new()
        }
    }
}

pub use imp::AppMenu;
