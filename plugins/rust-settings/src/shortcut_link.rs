//! Shortcuts keeps its navigation ID for search and deep links. Its editor owns the UI.
use super::*;
use winrust_common::shortcuts as sc;

/// Cache only searchable labels. Typing never probes installed tools or reads bindings.
pub(crate) fn index() -> Vec<Row> {
    let mut rows = Vec::new();
    for tool in sc::TOOLS.into_iter().filter(|t| t.is_installed()) {
        rows.push(Row::Header(tool.name().into()));
        for action in sc::ALL.iter().filter(|a| a.tool() == tool) {
            rows.push(Row::Info(action.label().into(), String::new()));
        }
    }
    rows
}

/// A tool header is itself a result. An action carries its tool in the section.
pub(crate) fn target(section: &str, name: &str) -> Option<&'static str> {
    let title = if section.is_empty() { name } else { section };
    sc::TOOLS.into_iter().find(|tool| tool.name() == title).map(|tool| tool.id())
}

pub(crate) fn open(tool: Option<&str>) {
    if sc::open_tool(tool) { return; }
    let attached = MAIN.load(std::sync::atomic::Ordering::Relaxed) != 0;
    let message = if sc::tool_exe().is_some() {
        tf!("Не удалось открыть {}", "Could not open {}", ar: "تعذّر فتح {}", ja: "{} を開けませんでした", pt: "Não foi possível abrir {}", zh: "无法打开 {}", es: "No se pudo abrir {}", de: "{} konnte nicht geöffnet werden", fr: "Impossible d’ouvrir {}", tr: "{} açılamadı", tw: "無法開啟 {}", ko: "{}을(를) 열 수 없습니다", uk: "Не вдалося відкрити {}", pl: "Nie udało się otworzyć {}", "WinRust Shortcuts")
    } else if sc::open_file_in_notepad() {
        if !attached { return; }
        t!("rust-shortcuts не установлен — файл shortcuts.txt открыт в Блокноте.", "rust-shortcuts is not installed — opened shortcuts.txt in Notepad.", ar: "rust-shortcuts غير مثبت — فُتح shortcuts.txt في المفكرة.", ja: "rust-shortcuts が未導入のため、shortcuts.txt をメモ帳で開きました。", pt: "rust-shortcuts não está instalado — shortcuts.txt aberto no Bloco de Notas.", zh: "未安装 rust-shortcuts，已用记事本打开 shortcuts.txt。", es: "rust-shortcuts no está instalado; se abrió shortcuts.txt en el Bloc de notas.", tw: "尚未安裝 rust-shortcuts，已用記事本開啟 shortcuts.txt。", uk: "rust-shortcuts не встановлено — файл shortcuts.txt відкрито в Блокноті.", fr: "rust-shortcuts n’est pas installé — shortcuts.txt a été ouvert dans le Bloc-notes.", de: "rust-shortcuts ist nicht installiert — shortcuts.txt wurde im Editor geöffnet.", tr: "rust-shortcuts yüklü değil — shortcuts.txt Not Defteri'nde açıldı.", pl: "rust-shortcuts nie jest zainstalowany — otwarto shortcuts.txt w Notatniku.").into()
    } else {
        t!("Установите rust-shortcuts через установщик WinRust.", "Install rust-shortcuts from the WinRust setup.", ar: "ثبّت rust-shortcuts من إعداد WinRust.", ja: "WinRust セットアップから rust-shortcuts をインストールしてください。", pt: "Instale o rust-shortcuts pelo instalador da WinRust.", zh: "请先通过 WinRust 安装程序安装 rust-shortcuts。", es: "Instala rust-shortcuts desde el instalador de WinRust.", tw: "請透過 WinRust 安裝程式安裝 rust-shortcuts。", uk: "Установіть rust-shortcuts через інсталятор WinRust.", fr: "Installez rust-shortcuts depuis le programme d’installation de WinRust.", de: "Installieren Sie rust-shortcuts über das WinRust-Setup.", tr: "rust-shortcuts'ı WinRust kurulumundan yükle.", pl: "Zainstaluj rust-shortcuts z instalatora WinRust.").into()
    };
    if attached {
        note(message);
    } else {
        confirm::notice("WinRust Shortcuts", &message);
    }
}

#[test]
fn shortcut_results_resolve_their_tool_but_the_sidebar_opens_the_editor() {
    assert_eq!(target("", ""), None);
    for tool in sc::TOOLS {
        assert_eq!(target("", tool.name()), Some(tool.id()));
        assert_eq!(target(tool.name(), "action"), Some(tool.id()));
    }
}
