//! Windows accessibility preferences. Read on demand, never change a preference on page load.
use super::*;
use windows_sys::Win32::UI::Accessibility::{STICKYKEYS, SKF_STICKYKEYSON, FILTERKEYS, TOGGLEKEYS};

pub(crate) fn title() -> &'static str {
    t!("Специальные возможности", "Accessibility", ar: "إمكانية الوصول", ja: "アクセシビリティ", pt: "Acessibilidade", zh: "辅助功能", cs: "Přístupnost", es: "Accesibilidad", de: "Barrierefreiheit", fr: "Accessibilité", tr: "Erişilebilirlik", tw: "協助工具", ko: "접근성", uk: "Спеціальні можливості", pl: "Ułatwienia dostępu")
}

pub(crate) fn rows() -> Vec<Row> {
    let link = |name: &str, uri| Row::Item(name.into(), String::new(), Cmd::NativeSettings(uri));
    vec![
        Row::Header(t!("Зрение", "Vision", ar: "الرؤية").into()),
        Row::Switch(t!("Эффекты анимации", "Animation effects", ar: "تأثيرات الحركة").into(), || read(OptionKey::Motion), Op::Access(OptionKey::Motion)),
        link(t!("Размер текста", "Text size", ar: "حجم النص"), "ms-settings:easeofaccess-display"),
        link(t!("Контрастные темы", "Contrast themes", ar: "نُسق التباين"), "ms-settings:easeofaccess-highcontrast"),
        link(t!("Цветовые фильтры", "Color filters", ar: "عوامل تصفية الألوان"), "ms-settings:easeofaccess-colorfilter"),
        link(t!("Экранная лупа", "Magnifier", ar: "المكبّر"), "ms-settings:easeofaccess-magnifier"),
        link(t!("Экранный диктор", "Narrator", ar: "الراوي"), "ms-settings:easeofaccess-narrator"),
        link(t!("Указатель мыши и сенсорный ввод", "Mouse pointer and touch", ar: "مؤشر الماوس واللمس"), "ms-settings:easeofaccess-mousepointer"),
        link(t!("Текстовый курсор", "Text cursor", ar: "مؤشر النص"), "ms-settings:easeofaccess-cursor"),
        Row::Header(t!("Слух", "Hearing", ar: "السمع").into()),
        link(t!("Монозвук и визуальные оповещения", "Mono audio and visual alerts", ar: "الصوت الأحادي والتنبيهات المرئية"), "ms-settings:easeofaccess-audio"),
        link(t!("Субтитры", "Captions", ar: "التسميات التوضيحية"), "ms-settings:easeofaccess-closedcaptioning"),
        Row::Header(t!("Клавиатура и ввод", "Keyboard and input", ar: "لوحة المفاتيح والإدخال").into()),
        rows::hinted(Row::Switch(t!("Залипание клавиш", "Sticky Keys", ar: "ثبات المفاتيح").into(), || read(OptionKey::Sticky), Op::Access(OptionKey::Sticky)),
            t!("Нажимайте клавиши сочетания по очереди", "Press shortcut keys one at a time", ar: "اضغط مفاتيح الاختصار واحدًا تلو الآخر")),
        rows::hinted(Row::Switch(t!("Фильтрация ввода", "Filter Keys", ar: "تصفية المفاتيح").into(), || read(OptionKey::Filter), Op::Access(OptionKey::Filter)),
            t!("Игнорировать короткие или повторные нажатия", "Ignore brief or repeated keystrokes", ar: "تجاهل ضغطات المفاتيح القصيرة أو المتكررة")),
        rows::hinted(Row::Switch(t!("Озвучивание переключений", "Toggle Keys", ar: "مفاتيح التبديل").into(), || read(OptionKey::Tones), Op::Access(OptionKey::Tones)),
            t!("Звук при нажатии Caps Lock, Num Lock и Scroll Lock", "Play a sound for Caps Lock, Num Lock and Scroll Lock", ar: "تشغيل صوت لمفاتيح Caps Lock وNum Lock وScroll Lock")),
        link(t!("Параметры клавиатуры и экранная клавиатура", "Keyboard options and on-screen keyboard", ar: "خيارات لوحة المفاتيح ولوحة المفاتيح على الشاشة"), "ms-settings:easeofaccess-keyboard"),
        link(t!("Управление мышью с клавиатуры", "Mouse Keys", ar: "مفاتيح الماوس"), "ms-settings:easeofaccess-mouse"),
        link(t!("Распознавание речи", "Speech recognition", ar: "التعرف على الكلام"), "ms-settings:easeofaccess-speechrecognition"),
        link(t!("Управление глазами", "Eye control", ar: "التحكم بالعين"), "ms-settings:easeofaccess-eyecontrol"),
    ]
}

#[derive(Clone, Copy)]
pub(crate) enum OptionKey { Motion, Sticky, Filter, Tones }

fn read(key: OptionKey) -> Option<bool> { preference(key, false).ok() }

pub(crate) fn toggle(key: OptionKey) {
    if let Err(e) = preference(key, true) { note(e.to_string()); }
    stale();
}

fn preference(key: OptionKey, change: bool) -> std::io::Result<bool> {
    let flags = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
    macro_rules! keys {
        ($ty:ident, $get:ident, $set:ident, $mask:ident) => {{
            let size = size_of::<$ty>() as u32;
            let mut v = $ty { cbSize: size, ..Default::default() };
            if SystemParametersInfoW($get, size, (&raw mut v).cast(), 0) == 0 { return Err(std::io::Error::last_os_error()); }
            if change {
                // Preserve the user's shortcuts, feedback and repeat timings.
                v.dwFlags ^= $mask;
                if SystemParametersInfoW($set, size, (&raw mut v).cast(), flags) == 0 { return Err(std::io::Error::last_os_error()); }
            }
            Ok(v.dwFlags & $mask != 0)
        }};
    }
    unsafe {
        match key {
            OptionKey::Sticky => keys!(STICKYKEYS, SPI_GETSTICKYKEYS, SPI_SETSTICKYKEYS, SKF_STICKYKEYSON),
            OptionKey::Filter => keys!(FILTERKEYS, SPI_GETFILTERKEYS, SPI_SETFILTERKEYS, FKF_FILTERKEYSON),
            OptionKey::Tones => keys!(TOGGLEKEYS, SPI_GETTOGGLEKEYS, SPI_SETTOGGLEKEYS, TKF_TOGGLEKEYSON),
            OptionKey::Motion => {
                let mut on = 0i32;
                if SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) == 0 { return Err(std::io::Error::last_os_error()); }
                if change && SystemParametersInfoW(SPI_SETCLIENTAREAANIMATION, 0, usize::from(on == 0) as _, flags) == 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok((on != 0) ^ change)
            }
        }
    }
}

pub(crate) use winrust_common::ui::{text_scale, refresh_accessibility as refresh};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_accessibility_switch_reads_an_existing_windows_preference() {
        for key in [OptionKey::Motion, OptionKey::Sticky, OptionKey::Filter, OptionKey::Tones] {
            preference(key, false).expect("read Windows accessibility preference");
        }
    }

    #[test]
    fn accessibility_routes_before_display_keyboard_and_color() {
        let mut switches = 0;
        for row in rows() {
            let row = if let Row::Hint(inner, _) = row { *inner } else { row };
            match row {
                Row::Switch(_, _, Op::Access(_)) => switches += 1,
                Row::Item(_, _, Cmd::NativeSettings(uri)) => assert_eq!(page_for_with(uri, false), ACCESS_PAGE),
                Row::Header(_) => {}
                _ => panic!("unexpected accessibility row"),
            }
        }
        assert_eq!(switches, 4);
    }
}
