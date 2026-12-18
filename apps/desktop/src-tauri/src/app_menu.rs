//! The app's menu bar on macOS: without an Edit menu a webview's `Cmd+C`, `Cmd+V`, `Cmd+Z` and
//! `Cmd+A` do nothing (AppKit sends them to the menu's items), and without the app menu there is
//! no `Cmd+Q` nor `Cmd+H`. Linux keeps no menu bar.
//!
//! The menu replaces Tauri's default one, whose File and Window menus close the window with
//! `Cmd+W`: that would end every session at a slip of the finger, so no item here closes the window
//! (its close button still does). The page sees a key before the menu does, so the app's own
//! shortcuts (`Cmd+Shift+…`, TECHNICAL.md §5) win over any item.
//!
//! Quit is the app's own item, not AppKit's `terminate:`: it ends the event loop as closing the
//! window does (`RunEvent::Exit`, the sessions saved and their processes ended, the log flushed),
//! where `terminate:` exits the process from inside the loop.
//!
//! What the menu holds is data (`macos_sections`), so it is tested on every platform; `build` turns
//! it into Tauri's menu.

use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Builder, Runtime};

/// The id of the app's Quit item.
pub const QUIT_ID: &str = "quit";

/// The keys of the app's Quit item.
pub const QUIT_ACCELERATOR: &str = "CmdOrCtrl+Q";

/// One item of a menu. Every one but `Quit` is AppKit's own (its text, its keys, its action).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuEntry {
    About,
    Services,
    Hide,
    HideOthers,
    ShowAll,
    /// The app's own item ([`QUIT_ID`], [`QUIT_ACCELERATOR`]).
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Minimize,
    /// The window's green button: fills the screen's free area, or back.
    Zoom,
    Fullscreen,
    Separator,
}

/// One menu of the bar: its title and its items, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuSection {
    pub title: String,
    pub entries: Vec<MenuEntry>,
}

/// The menu bar of macOS: the app menu (titled `app_name`), Edit and Window.
pub fn macos_sections(app_name: &str) -> Vec<MenuSection> {
    use MenuEntry::{
        About, Copy, Cut, Fullscreen, Hide, HideOthers, Minimize, Paste, Quit, Redo, SelectAll,
        Separator, Services, ShowAll, Undo, Zoom,
    };
    vec![
        MenuSection {
            title: app_name.to_owned(),
            entries: vec![
                About, Separator, Services, Separator, Hide, HideOthers, ShowAll, Separator, Quit,
            ],
        },
        MenuSection {
            title: "Edit".to_owned(),
            entries: vec![Undo, Redo, Separator, Cut, Copy, Paste, SelectAll],
        },
        MenuSection {
            title: "Window".to_owned(),
            entries: vec![Minimize, Zoom, Separator, Fullscreen],
        },
    ]
}

/// Whether this platform gets the menu bar: macOS only.
pub const fn has_menu_bar() -> bool {
    cfg!(target_os = "macos")
}

/// Gives the app its menu bar on macOS, and its Quit item its action. Elsewhere, nothing.
pub fn install<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    if has_menu_bar() {
        builder.menu(build).on_menu_event(on_menu_event)
    } else {
        builder
    }
}

/// The menu bar of [`macos_sections`], for `app`.
///
/// # Errors
/// Tauri's, when a menu or one of its items cannot be made.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let menu = Menu::new(app)?;
    for section in macos_sections(&app.package_info().name) {
        let submenu = Submenu::new(app, &section.title, true)?;
        for entry in section.entries {
            append(app, &submenu, entry)?;
        }
        menu.append(&submenu)?;
    }
    Ok(menu)
}

fn append<R: Runtime>(
    app: &AppHandle<R>,
    submenu: &Submenu<R>,
    entry: MenuEntry,
) -> tauri::Result<()> {
    match entry {
        MenuEntry::About => submenu.append(&PredefinedMenuItem::about(app, None, None)?),
        MenuEntry::Services => submenu.append(&PredefinedMenuItem::services(app, None)?),
        MenuEntry::Hide => submenu.append(&PredefinedMenuItem::hide(app, None)?),
        MenuEntry::HideOthers => submenu.append(&PredefinedMenuItem::hide_others(app, None)?),
        MenuEntry::ShowAll => submenu.append(&PredefinedMenuItem::show_all(app, None)?),
        MenuEntry::Quit => {
            let quit = format!("Quit {}", app.package_info().name);
            submenu.append(&MenuItem::with_id(
                app,
                QUIT_ID,
                quit,
                true,
                Some(QUIT_ACCELERATOR),
            )?)
        }
        MenuEntry::Undo => submenu.append(&PredefinedMenuItem::undo(app, None)?),
        MenuEntry::Redo => submenu.append(&PredefinedMenuItem::redo(app, None)?),
        MenuEntry::Cut => submenu.append(&PredefinedMenuItem::cut(app, None)?),
        MenuEntry::Copy => submenu.append(&PredefinedMenuItem::copy(app, None)?),
        MenuEntry::Paste => submenu.append(&PredefinedMenuItem::paste(app, None)?),
        MenuEntry::SelectAll => submenu.append(&PredefinedMenuItem::select_all(app, None)?),
        MenuEntry::Minimize => submenu.append(&PredefinedMenuItem::minimize(app, None)?),
        MenuEntry::Zoom => submenu.append(&PredefinedMenuItem::maximize(app, None)?),
        MenuEntry::Fullscreen => submenu.append(&PredefinedMenuItem::fullscreen(app, None)?),
        MenuEntry::Separator => submenu.append(&PredefinedMenuItem::separator(app)?),
    }
}

/// Quit ends the event loop as closing the window does.
pub fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    if event.id() == QUIT_ID {
        tracing::info!("quit from the menu");
        app.exit(0);
    }
}
