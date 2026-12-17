//! SVG icons shipped under assets/icons. UI glyphs are white so they can be tinted to any colour;
//! brand logos keep their own colours (tint them white).
use eframe::egui::{self, Color32, ImageSource, Rect};

macro_rules! icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($name),* }
        impl Icon {
            pub fn source(self) -> ImageSource<'static> {
                match self {
                    $(Icon::$name => egui::include_image!(concat!("../../assets/icons/", $file)),)*
                }
            }
        }
    };
}

icons! {
    Back => "back.svg", Forward => "forward.svg", Reload => "reload.svg", Home => "home.svg",
    Lock => "lock.svg", Search => "search.svg", Warn => "warn.svg", Star => "star.svg",
    StarFilled => "star_filled.svg", Sun => "sun.svg", Moon => "moon.svg", Plus => "plus.svg",
    Close => "close.svg", Shield => "shield.svg", Bookmark => "bookmark.svg",
    History => "history.svg", Menu => "menu.svg", Up => "up.svg", Down => "down.svg",
    MNewTab => "m_newtab.svg", MWindow => "m_window.svg", MPrivate => "m_private.svg",
    MSidebar => "m_sidebar.svg", MHistory => "m_history.svg", MBookmarks => "m_bookmarks.svg",
    MExt => "m_ext.svg", MDownload => "m_download.svg", MTrash => "m_trash.svg",
    MPrint => "m_print.svg", MFind => "m_find.svg", MShield => "m_shield.svg",
    MMemory => "m_memory.svg", MUpdate => "m_update.svg", MExit => "m_exit.svg",
    MChev => "m_chev.svg", MFull => "m_full.svg",
    Logo => "logo.svg", LogoHero => "logo_hero.svg",
    Google => "brand_google.svg", YouTube => "brand_youtube.svg", GitHub => "brand_github.svg",
    Wikipedia => "brand_wikipedia.svg", Reddit => "brand_reddit.svg", Gmail => "brand_gmail.svg",
    StackOverflow => "brand_stackoverflow.svg",
}

/// Paints `icon` into `rect` tinted with `tint`.
pub fn paint(ui: &egui::Ui, icon: Icon, rect: Rect, tint: Color32) {
    egui::Image::new(icon.source()).tint(tint).paint_at(ui, rect);
}

/// Same as [`paint`] but rotated around the centre (spinners).
pub fn paint_rotated(ui: &egui::Ui, icon: Icon, rect: Rect, tint: Color32, angle: f32) {
    egui::Image::new(icon.source())
        .tint(tint)
        .rotate(angle, egui::Vec2::splat(0.5))
        .paint_at(ui, rect);
}
