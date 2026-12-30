//! Apps stay visible. Keep collapsed commands in memory so Settings search can open them.
use super::{Entry, is_open};
use crate::Row;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group { Windows, Other }

thread_local! {
    static WINDOWS: Cell<bool> = const { Cell::new(false) };
    static OTHER: Cell<bool> = const { Cell::new(false) };
}

impl Group {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Windows => t!("Команды Windows", "Windows commands", ar: "أوامر Windows", ja: "Windows のコマンド", pt: "Comandos do Windows", zh: "Windows 命令", cs: "Příkazy Windows", es: "Comandos de Windows", de: "Windows-Befehle", fr: "Commandes Windows", tr: "Windows komutları", tw: "Windows 命令", ko: "Windows 명령", uk: "Команди Windows", pl: "Polecenia Windows"),
            Self::Other => t!("Другие расширения", "Other extensions", ar: "ملحقات أخرى", ja: "その他の拡張機能", pt: "Outras extensões", zh: "其他扩展", cs: "Další rozšíření", es: "Otras extensiones", de: "Weitere Erweiterungen", fr: "Autres extensions", tr: "Diğer uzantılar", tw: "其他擴充功能", ko: "기타 확장", uk: "Інші розширення", pl: "Inne rozszerzenia"),
        }
    }

    fn state(self) -> &'static std::thread::LocalKey<Cell<bool>> {
        match self { Self::Windows => &WINDOWS, Self::Other => &OTHER }
    }

    pub(crate) fn expanded(self) -> bool { self.state().get() }
    pub(crate) fn toggle(self) { self.state().set(!self.expanded()); }

    pub(crate) fn reveal(section: &str) {
        for group in [Self::Windows, Self::Other] {
            if group.title() == section { group.state().set(true); }
        }
    }
}

fn append(rows: &mut Vec<Row>, entries: Vec<Entry>) {
    for e in entries {
        let expanded = is_open(&e.clsid);
        let details = if expanded { e.details.clone() } else { vec![] };
        rows.push(Row::Menu(e));
        rows.extend(details.into_iter().map(Row::Detail));
    }
}

pub(crate) fn rows(entries: Vec<(Option<Group>, Entry)>) -> Vec<Row> {
    let (mut apps, mut windows, mut other) = (vec![], vec![], vec![]);
    for (group, e) in entries {
        match group {
            None => apps.push(e),
            Some(Group::Windows) => windows.push(e),
            Some(Group::Other) => other.push(e),
        }
    }
    let mut rows = vec![];
    if !apps.is_empty() {
        rows.push(Row::Header(t!("Приложения", "Apps", ja: "アプリ", pt: "Apps", zh: "应用", cs: "Aplikace", es: "Aplicaciones", fr: "Applications", tr: "Uygulamalar", tw: "應用程式", ko: "앱", uk: "Програми", ar: "التطبيقات", de: "Apps", pl: "Aplikacje").into()));
        append(&mut rows, apps);
        if !windows.is_empty() || !other.is_empty() { rows.push(Row::MenuGap); }
    }
    for (group, entries) in [(Group::Windows, windows), (Group::Other, other)] {
        if entries.is_empty() { continue; }
        let count = entries.len();
        if group.expanded() {
            rows.push(Row::MenuGroup(group, count, vec![]));
            append(&mut rows, entries);
        } else {
            rows.push(Row::MenuGroup(group, count, entries.into_iter().map(Row::Menu).collect()));
        }
    }
    if rows.is_empty() {
        rows.push(Row::Info(t!("Нет доступных расширений", "No extensions available", ar: "لا توجد ملحقات متاحة", ja: "拡張機能はありません", pt: "Nenhuma extensão disponível", zh: "没有可用扩展", cs: "Žádná dostupná rozšíření", es: "No hay extensiones disponibles", de: "Keine Erweiterungen verfügbar", fr: "Aucune extension disponible", tr: "Kullanılabilir uzantı yok", tw: "沒有可用擴充功能", ko: "사용 가능한 확장 없음", uk: "Немає доступних розширень", pl: "Brak dostępnych rozszerzeń").into(), String::new()));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Act, MENU_PAGE, PAGE_KEYS, Page, VK_RETURN, VK_SPACE, find, menu, row_at, row_top};

    fn entry(name: &str, id: &str) -> Entry {
        Entry { name: name.into(), registered: format!("{name}Ext"), subtitle: String::new(),
            on: true, clsid: id.into(), details: vec![] }
    }

    #[test]
    fn collapsed_commands_are_searchable_and_expand_on_navigation() {
        let mut pages: Vec<_> = PAGE_KEYS.iter().map(|_| Page { title: String::new(), rows: vec![] }).collect();
        let list = || rows(vec![(Some(Group::Windows), entry("Share", "id")), (None, entry("Acrobat", "app")),
            (Some(Group::Other), entry("Custom", "other"))]);
        pages[MENU_PAGE].rows = list();
        let before = &pages[MENU_PAGE].rows;
        assert!(matches!(&before[..], [Row::Header(_), Row::Menu(_), Row::MenuGap,
            Row::MenuGroup(Group::Windows, 1, _), Row::MenuGroup(Group::Other, 1, _)]));
        assert_eq!(row_at(before, row_top(before, 2) + 1, 0, 0, &|v| v), None);
        let hits = find::hits_with(&pages, "shareext", |i| i == MENU_PAGE);
        assert_eq!(hits.len(), 1);
        let hit = &hits[0];
        Group::reveal(&hit.section);
        assert!(Group::Windows.expanded() && !Group::Other.expanded());
        pages[MENU_PAGE].rows = list();
        assert_eq!(find::place(&pages[MENU_PAGE].rows, &hit.section, &hit.name), Some(4));
        assert_eq!(find::hits_with(&pages, "share", |i| i == MENU_PAGE).len(), 1);
        Group::Windows.toggle();
    }

    #[test]
    fn keyboard_and_pointer_use_the_same_switch_and_disclosure_actions() {
        let e = entry("App", "id");
        assert!(matches!(menu::click(&e, 950, 1010, 96), Some(Act::Menu(_, false))));
        assert!(matches!(menu::click(&e, 320, 1010, 96), Some(Act::MenuToggle(_))));
        let mut row = Row::Menu(e);
        assert!(matches!(menu::keyboard(&row, VK_RETURN), Some(Act::MenuToggle(id)) if id == "id"));
        assert!(matches!(menu::keyboard(&row, VK_SPACE), Some(Act::Menu(id, false)) if id == "id"));
        if let Row::Menu(e) = &mut row { e.on = false; }
        assert!(matches!(menu::keyboard(&row, VK_SPACE), Some(Act::Menu(_, true))));
        let section = Row::MenuGroup(Group::Other, 1, vec![]);
        assert!(matches!(menu::keyboard(&section, VK_SPACE), Some(Act::MenuGroup(Group::Other))));
        let moved = [Row::Menu(entry("App", "other")), Row::Menu(entry("App", "id"))];
        assert_eq!(menu::refocus(&row, &moved), Some(1));
        assert_eq!(menu::refocus(&row, &moved[..1]), None);
    }
}
