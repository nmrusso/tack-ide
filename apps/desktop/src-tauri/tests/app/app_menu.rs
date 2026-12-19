//! The menu bar of macOS: the Edit menu a webview needs for `Cmd+C`, `Cmd+V`, `Cmd+Z` and `Cmd+A`,
//! the app menu with `Cmd+Q`, and no item that closes the window with `Cmd+W`. Linux has none.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use tack_ide_lib::app_menu::{
    self, MenuEntry, MenuSection, QUIT_ACCELERATOR, QUIT_ID, has_menu_bar, macos_sections,
};
use tauri::menu::MenuItemKind;
use tauri::test::{mock_builder, mock_context, noop_assets};

fn section<'a>(sections: &'a [MenuSection], title: &str) -> &'a MenuSection {
    sections
        .iter()
        .find(|section| section.title == title)
        .expect("the menu is there")
}

#[test]
fn the_edit_menu_has_what_a_webview_needs_for_its_keys() {
    let sections = macos_sections("Tack IDE");

    let edit = &section(&sections, "Edit").entries;
    for entry in [
        MenuEntry::Undo,
        MenuEntry::Redo,
        MenuEntry::Cut,
        MenuEntry::Copy,
        MenuEntry::Paste,
        MenuEntry::SelectAll,
    ] {
        assert!(edit.contains(&entry), "{entry:?} in {edit:?}");
    }
}

#[test]
fn the_app_menu_comes_first_with_about_hide_and_quit() {
    let sections = macos_sections("Tack IDE");

    let first = sections.first().expect("a menu");
    assert_eq!(first.title, "Tack IDE");
    assert_eq!(first.entries.first(), Some(&MenuEntry::About));
    assert_eq!(first.entries.last(), Some(&MenuEntry::Quit));
    assert!(first.entries.contains(&MenuEntry::Hide));
    assert_eq!(QUIT_ACCELERATOR, "CmdOrCtrl+Q");
}

#[test]
fn the_window_menu_minimizes_and_zooms_and_nothing_closes_the_window() {
    // `MenuEntry` has no item that closes the window: `Cmd+W` would end every session.
    let sections = macos_sections("Tack IDE");

    let window = &section(&sections, "Window").entries;
    assert!(window.contains(&MenuEntry::Minimize), "{window:?}");
    assert!(window.contains(&MenuEntry::Zoom), "{window:?}");
    let titles: Vec<&str> = sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(titles, ["Tack IDE", "Edit", "Window"]);
}

#[test]
fn only_macos_gets_a_menu_bar() {
    assert_eq!(has_menu_bar(), cfg!(target_os = "macos"));
}

// AppKit makes a menu on the main thread only; Linux builds it as data until a window shows it.
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "macOS makes menus on the main thread only, and a test runs on another"
)]
#[test]
fn tauri_builds_the_menu_with_the_quit_item_and_its_keys() {
    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("app");

    let menu = app_menu::build(app.handle()).expect("menu");

    let submenus: Vec<_> = menu
        .items()
        .expect("items")
        .into_iter()
        .filter_map(|item| match item {
            MenuItemKind::Submenu(submenu) => Some(submenu),
            _ => None,
        })
        .collect();
    assert_eq!(submenus.len(), 3);
    for (submenu, section) in submenus
        .iter()
        .zip(macos_sections(&app.package_info().name))
    {
        assert_eq!(submenu.text().expect("title"), section.title);
        assert_eq!(submenu.items().expect("items").len(), section.entries.len());
    }
    let first = submenus.first().expect("the app menu");
    let quit = first.get(QUIT_ID).expect("the quit item");
    let quit = quit.as_menuitem().expect("an item of the app's own");
    assert!(quit.text().expect("text").starts_with("Quit "));
}
