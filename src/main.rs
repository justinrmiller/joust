//! joust — a desktop SQL workbench for LanceDB.

mod app;
mod av;
mod db;
mod enterprise;
mod ffmpeg;
mod highlight;
mod media;
mod profile;
mod results;
mod settings;
#[cfg(test)]
mod test_support;
mod theme;
mod ui;

use app::App;
use iced::window;

/// The lance icon, for the window, the taskbar and the macOS Dock. Made by
/// `joust-landing-site/make_assets.py`, which draws the site's icons too.
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// The Wayland app id and X11 `WM_CLASS`. Desktops find joust's desktop
/// entry, and through it the icon for the dock, by this name; it must match
/// `packaging/linux/joust.desktop`.
#[cfg(target_os = "linux")]
const APP_ID: &str = "joust";

fn main() -> iced::Result {
    // `joust [path]` opens a database on start-up.
    let initial = std::env::args().nth(1);

    // `joust --version` prints the version without opening a window, so a
    // release binary can be checked from a script (and by the release build).
    if matches!(initial.as_deref(), Some("--version" | "-V")) {
        println!("joust {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let boot = move || {
        // iced has built winit's event loop, and with it the macOS
        // application, before it boots the app.
        #[cfg(target_os = "macos")]
        set_dock_icon(ICON_PNG);
        App::new(initial.clone())
    };

    iced::application(boot, App::update, ui::view)
        .title(App::title)
        .theme(App::theme)
        .subscription(App::subscription)
        .window(window_settings())
        .antialiasing(true)
        .run()
}

fn window_settings() -> window::Settings {
    window::Settings {
        size: iced::Size::new(1440.0, 900.0),
        // X11 desktops show this in the taskbar and window switcher. GNOME
        // and KDE on Wayland use the desktop entry's icon instead (see
        // APP_ID), and macOS ignores it (see set_dock_icon).
        icon: window_icon(ICON_PNG),
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: APP_ID.to_owned(),
            ..Default::default()
        },
        ..window::Settings::default()
    }
}

/// Decodes a PNG into a window icon. A broken icon isn't worth refusing to
/// start over, so it is `None` instead.
fn window_icon(png: &[u8]) -> Option<window::Icon> {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let (width, height) = image.dimensions();
    window::icon::from_rgba(image.into_raw(), width, height).ok()
}

/// Shows a PNG as the app's Dock icon.
#[cfg(target_os = "macos")]
fn set_dock_icon(png: &[u8]) {
    use objc2::{AllocAnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(png)) else {
        return;
    };
    // SAFETY: the setter may not accept `None`; it is given an image.
    unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&*image)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_has_the_icon() {
        assert!(
            window_settings().icon.is_some(),
            "assets/icon.png should decode"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn app_id_matches_the_desktop_entry() {
        let entry = include_str!("../packaging/linux/joust.desktop");
        assert_eq!(window_settings().platform_specific.application_id, APP_ID);
        // The entry is installed as `<APP_ID>.desktop`; Wayland docks match
        // on that name, X11 docks on StartupWMClass.
        assert!(
            entry
                .lines()
                .any(|l| l == format!("StartupWMClass={APP_ID}"))
        );
        assert!(entry.lines().any(|l| l == format!("Icon={APP_ID}")));
    }

    #[test]
    fn broken_icon_is_skipped() {
        assert!(window_icon(b"not a png").is_none());
    }
}
