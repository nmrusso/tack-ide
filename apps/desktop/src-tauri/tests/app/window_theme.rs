//! The window's color before its page paints: the theme last shown, kept for the next start.

use std::path::Path;

use tack_ide_lib::window_theme::WindowTheme;
use tauri::utils::config::Color;
use test_support::scratch_dir;

#[test]
fn a_window_opens_dark_until_another_theme_was_shown() {
    let data = scratch_dir();

    assert_eq!(WindowTheme::saved_in(data.path()), WindowTheme::Dark);
    data.write("tack-ide/window-theme", "sepia");
    assert_eq!(WindowTheme::saved_in(data.path()), WindowTheme::Dark);
}

#[test]
fn the_theme_shown_is_there_on_the_next_start() {
    let data = scratch_dir();
    data.write("tack-ide/other", "");

    for theme in [WindowTheme::Light, WindowTheme::Dark, WindowTheme::Light] {
        theme.save_in(data.path()).expect("saved");

        assert_eq!(WindowTheme::saved_in(data.path()), theme);
    }
}

#[test]
fn a_theme_that_cannot_be_kept_says_so() {
    let data = scratch_dir();

    // The app's data folder is not there.
    assert!(WindowTheme::Light.save_in(data.path()).is_err());
    assert!(WindowTheme::Dark.save_in(data.path()).is_ok());
}

/// `oklch(L 0 0)`, a gray, as its 8-bit channel: linear light is the cube of L.
fn gray(lightness: f64) -> f64 {
    let linear = lightness.powi(3);
    let encoded = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round()
}

#[test]
fn a_window_has_the_page_s_background() {
    let css = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/index.css");
    let css = std::fs::read_to_string(css).expect("index.css");
    let backgrounds: Vec<f64> = css
        .lines()
        .filter_map(|line| line.trim().strip_prefix("--background: oklch("))
        .filter_map(|value| value.split(' ').next()?.parse().ok())
        .collect();

    let [light, dark] = backgrounds[..] else {
        panic!("one background per theme: {backgrounds:?}");
    };
    for (theme, lightness) in [(WindowTheme::Light, light), (WindowTheme::Dark, dark)] {
        let Color(red, green, blue, alpha) = theme.background();
        assert_eq!((red, green, alpha), (blue, blue, 255));
        assert!((f64::from(red) - gray(lightness)).abs() < 1.0, "{theme:?}");
    }
}
