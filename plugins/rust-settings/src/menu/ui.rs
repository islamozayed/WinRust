//! Click rules for the rows of the Right-click menu page: a handler's switch and its details, and the file row.

use super::{Detail, Entry};
use crate::{
    draw::col, APP, MENU_PAGE, Row, refresh_page, reveal_open_menu, note, VK_SPACE, VK_RETURN, VIRTUAL_KEY, HWND, GetClientRect, RECT, InvalidateRect, null,
    types::{Act, Cmd},
};

/// A click on a handler row: the switch at the right end blocks or unblocks the CLSID, anywhere else toggles its details.
pub(crate) fn click(e: &Entry, x: i32, cw: i32, dpi: i32) -> Option<Act> {
    let p = |v: i32| (v as f64 * (dpi as f64 / 96.0)) as i32;
    let inner_right = col(cw, dpi).1 - p(crate::FORM_PAD);
    if x >= inner_right - p(crate::control::SWITCH_W + crate::space::COMPACT) {
        Some(Act::Menu(e.clsid.clone(), !e.on))
    } else {
        Some(Act::MenuToggle(e.clsid.clone()))
    }
}

/// A click on an expanded detail line: the file row shows its file in Explorer.
pub(crate) fn click_detail(d: &Detail) -> Option<Act> {
    match d {
        Detail::File { path, .. } => Some(Act::Cmd(Cmd::Reveal(path.clone()))),
        Detail::Info(..) => None,
    }
}

/// Activate the focused row directly. A synthesized click could hit a different
/// item while the rows scroll or a temporary notification covers the switch.
pub(crate) fn keyboard(row: &Row, key: VIRTUAL_KEY) -> Option<Act> {
    match (row, key) {
        (Row::Menu(e), VK_SPACE) => Some(Act::Menu(e.clsid.clone(), !e.on)),
        (Row::Menu(e), VK_RETURN) => Some(Act::MenuToggle(e.clsid.clone())),
        (Row::MenuGroup(g, ..), VK_SPACE | VK_RETURN) => Some(Act::MenuGroup(*g)),
        _ => None,
    }
}

fn feedback(saved: bool) -> &'static str {
    if saved {
        t!("Перезапустите файловый менеджер или войдите снова", "Restart the file manager or sign in again to apply changes", ar: "أعد تشغيل مدير الملفات أو سجّل الدخول مجددًا لتطبيق التغييرات", ja: "ファイルマネージャーを再起動するか、再度サインインしてください", pt: "Reinicie o gerenciador de arquivos ou entre novamente", zh: "重启文件管理器或重新登录以应用更改", cs: "Restartujte správce souborů nebo se znovu přihlaste", es: "Reinicia el administrador de archivos o vuelve a iniciar sesión", de: "Dateimanager neu starten oder erneut anmelden", fr: "Redémarrez le gestionnaire de fichiers ou reconnectez-vous", tr: "Dosya yöneticisini yeniden başlatın veya yeniden oturum açın", tw: "重新啟動檔案管理員或重新登入以套用變更", ko: "파일 관리자를 다시 시작하거나 다시 로그인하세요", uk: "Перезапустіть файловий менеджер або увійдіть знову", pl: "Uruchom ponownie menedżer plików lub zaloguj się ponownie")
    } else {
        t!("Не удалось изменить состояние расширения", "Couldn’t change this extension", ar: "تعذّر تغيير هذا الملحق", ja: "拡張機能を変更できませんでした", pt: "Não foi possível alterar esta extensão", zh: "无法更改此扩展", cs: "Rozšíření nelze změnit", es: "No se pudo cambiar esta extensión", de: "Erweiterung konnte nicht geändert werden", fr: "Impossible de modifier cette extension", tr: "Uzantı değiştirilemedi", tw: "無法變更此擴充功能", ko: "확장을 변경할 수 없습니다", uk: "Не вдалося змінити розширення", pl: "Nie udało się zmienić rozszerzenia")
    }
}

pub(crate) unsafe fn activate(hwnd: HWND, action: Act) {
    match &action {
        Act::Menu(id, on) => note(feedback(super::set(id, *on)).into()),
        Act::MenuToggle(id) => super::toggle_open(id),
        Act::MenuGroup(group) => group.toggle(),
        _ => return,
    }
    unsafe {
        refresh_page(hwnd);
        let mut rc = RECT::default();
        GetClientRect(hwnd, &mut rc);
        APP.with_borrow_mut(|a| {
            if a.home || a.page != MENU_PAGE { return; }
            let rows = &a.pages[MENU_PAGE].rows;
            if matches!(&action, Act::MenuToggle(id) if super::is_open(id)) {
                a.scroll = reveal_open_menu(rows, a.scroll, rc.bottom * 96 / a.dpi.max(1));
            }
        });
        InvalidateRect(hwnd, null(), 0);
    }
}

/// An expanded entry above the focused row can disappear when another is opened.
/// Keep keyboard focus on the same handler, never on its neighbour.
pub(crate) fn refocus(old: &Row, rows: &[Row]) -> Option<usize> {
    rows.iter().position(|row| match (old, row) {
        (Row::Menu(a), Row::Menu(b)) => a.clsid == b.clsid,
        (Row::MenuGroup(a, ..), Row::MenuGroup(b, ..)) => a == b,
        (Row::Detail(Detail::File { path: a, .. }), Row::Detail(Detail::File { path: b, .. })) => a == b,
        _ => false,
    })
}
