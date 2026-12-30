//! Static window title above navigation.

use super::*;

pub(super) fn header(dpi: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    RECT { left: p(space::PANEL), top: p(space::SMALL), right: p(SIDE - space::PANEL), bottom: p(50) }
}

pub(super) fn labels(ink: &mut Ink, lg: RECT, dpi: i32, t: &Theme) {
    let p = |v: i32| v * dpi / 96;
    ink.icon(glyph_size::TILE, "\u{E713}", RECT { left: lg.left + p(space::COMPACT), right: lg.left + p(tokens::nav::ICON_SLOT - space::COMPACT), ..lg }, t.accent, DT_CENTER);
    let tx = lg.left + p(tokens::nav::ICON_SLOT);
    ink.bold(type_scale::APP_TITLE, t!("Параметры", "Settings", ar: "الإعدادات", ja: "設定", pt: "Configurações", zh: "设置", es: "Configuración", de: "Einstellungen", fr: "Paramètres", tr: "Ayarlar", tw: "設定", ko: "설정", uk: "Параметри", pl: "Ustawienia"), RECT { left: tx, right: lg.right - p(space::COMPACT), ..lg }, t.fg, DT_LEFT);
}
