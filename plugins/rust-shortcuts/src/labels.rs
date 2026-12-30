//! User-facing names. Keep executable IDs searchable without showing them in navigation.
use crate::Tool;

pub(crate) fn tool(t: Tool) -> &'static str {
    let full = t.name();
    full.rsplit_once(" (").or_else(|| full.rsplit_once('（')).map_or(full, |(s, _)| s.trim_end())
}

pub(crate) fn toggle() -> &'static str {
    t!("Показать неустановленные", "Show uninstalled", ar: "إظهار غير المثبّتة", ja: "未インストールを表示", pt: "Mostrar não instalados", zh: "显示未安装工具", es: "Mostrar no instalados", tw: "顯示未安裝", uk: "Показати невстановлені", fr: "Afficher les non installés", de: "Nicht installierte anzeigen", tr: "Yüklü olmayanları göster", pl: "Pokaż niezainstalowane")
}

pub(crate) fn reset() -> &'static str {
    t!("Сбросить", "Reset defaults", ar: "إعادة تعيين الافتراضيات", ja: "既定に戻す", pt: "Restaurar padrão", zh: "恢复默认", es: "Restablecer", tw: "重設為預設值", uk: "Скинути все", fr: "Réinitialiser", de: "Zurücksetzen", tr: "Varsayılana dön", pl: "Przywróć domyślne")
}

pub(crate) fn global() -> &'static str {
    t!("Глобальная", "Global", ar: "عام", ja: "グローバル", pt: "Global", zh: "全局", es: "Global", tw: "全域", uk: "Глобальна", fr: "Partout", de: "Überall", tr: "Her yerde", pl: "Globalny")
}

pub(crate) fn local() -> &'static str {
    t!("В окне", "In window", ar: "داخل النافذة", ja: "ウィンドウ内", pt: "Na janela", zh: "窗口内", es: "En la ventana", tw: "視窗內", uk: "У вікні", fr: "Dans la fenêtre", de: "Im Fenster", tr: "Pencerede", pl: "W oknie")
}

pub(crate) fn cancel() -> &'static str {
    t!("Отмена", "Cancel", ar: "إلغاء الأمر", ja: "中止", pt: "Cancelar", zh: "取消", es: "Cancelar", tw: "取消", uk: "Скасувати", fr: "Annuler", de: "Abbrechen", tr: "İptal", pl: "Anuluj")
}

pub(crate) fn disable() -> &'static str {
    t!("Откл.", "Disable", ar: "تعطيل", ja: "無効", pt: "Desativar", zh: "禁用", es: "Desactivar", tw: "停用", uk: "Вимк.", fr: "Désactiver", de: "Aus", tr: "Kapat", pl: "Wył.")
}

pub(crate) fn record() -> &'static str {
    t!("Нажмите клавишу", "Press shortcut", ar: "اضغط الاختصار", ja: "キーを押す", pt: "Pressione a tecla", zh: "按下快捷键", es: "Pulsa el atajo", tw: "請按下按鍵", uk: "Натисніть клавішу", fr: "Appuyez sur les touches", de: "Tasten drücken", tr: "Tuşlara basın", pl: "Naciśnij skrót")
}

pub(crate) fn search() -> &'static str {
    t!("Поиск клавиш", "Search shortcuts", ar: "البحث في الاختصارات", ja: "ショートカットを検索", pt: "Pesquisar atalhos", zh: "搜索快捷键", es: "Buscar atajos", tw: "搜尋快速鍵", uk: "Пошук клавіш", fr: "Rechercher un raccourci", de: "Tastenkürzel suchen", tr: "Kısayol ara", pl: "Szukaj skrótów")
}

pub(crate) fn title() -> &'static str {
    t!("Горячие клавиши", "Shortcuts", ar: "الاختصارات", ja: "ショートカット", pt: "Atalhos", zh: "快捷键", es: "Atajos", tw: "快速鍵", uk: "Гарячі клавіші", fr: "Raccourcis", de: "Tastenkürzel", tr: "Kısayollar", pl: "Skróty klawiszowe")
}

pub(crate) fn all() -> &'static str {
    t!("Все сочетания", "All shortcuts", de: "Alle Tastenkürzel", fr: "Tous les raccourcis", es: "Todos los atajos", pt: "Todos os atalhos", ja: "すべてのショートカット", zh: "全部快捷键", tw: "全部快速鍵", tr: "Tüm kısayollar", ar: "كل الاختصارات", uk: "Усі сполучення", pl: "Wszystkie skróty", cs: "Všechny zkratky", ko: "모든 바로 가기")
}

pub(crate) fn unavailable() -> &'static str {
    t!("Не установлено", "Not installed", de: "Nicht installiert", fr: "Non installé", es: "Sin instalar", pt: "Não instalado", ja: "未インストール", zh: "未安装", tw: "未安裝", tr: "Yüklü değil", ar: "غير مثبت", uk: "Не встановлено", pl: "Brak instalacji", cs: "Nenainstalováno", ko: "설치 안 됨")
}

pub(crate) fn empty() -> &'static str {
    t!("Нет подходящих сочетаний", "No shortcuts found", de: "Keine Tastenkürzel gefunden", fr: "Aucun raccourci trouvé", es: "No se encontraron atajos", pt: "Nenhum atalho encontrado", ja: "ショートカットが見つかりません", zh: "未找到快捷键", tw: "找不到快速鍵", tr: "Kısayol bulunamadı", ar: "لم يتم العثور على اختصارات", uk: "Сполучень не знайдено", pl: "Nie znaleziono skrótów", cs: "Žádné zkratky", ko: "바로 가기 없음")
}

pub(crate) fn clear() -> &'static str {
    t!("Очистить поиск", "Clear search", de: "Suche löschen", fr: "Effacer la recherche", es: "Borrar búsqueda", pt: "Limpar busca", ja: "検索をクリア", zh: "清除搜索", tw: "清除搜尋", tr: "Aramayı temizle", ar: "مسح البحث", uk: "Очистити пошук", pl: "Wyczyść wyszukiwanie", cs: "Vymazat hledání", ko: "검색 지우기")
}

pub(crate) fn confirm(n: usize) -> String {
    tf!("Сбросить сочетания ({})?", "Reset shortcuts ({})?", de: "Tastenkürzel zurücksetzen ({})?", fr: "Réinitialiser les raccourcis ({}) ?", es: "¿Restablecer atajos ({})?", pt: "Redefinir atalhos ({})?", ja: "ショートカットをリセット ({})?", zh: "重置快捷键 ({})？", tw: "重設快速鍵 ({})？", tr: "Kısayollar sıfırlansın mı ({})?", ar: "إعادة تعيين الاختصارات ({})؟", uk: "Скинути сполучення ({})?", pl: "Przywrócić skróty ({})?", cs: "Obnovit zkratky ({})?", ko: "바로 가기 초기화 ({})?", n)
}

pub(crate) fn section(act: crate::sc::Action) -> &'static str {
    use crate::sc::Action::*;
    match act {
        BarScreenshot | BarSnip | BarPinClipboard | BarPinsVisible | BarPinsPass | BarRecord =>
            t!("Снимки и запись", "Screenshots and recording", de: "Screenshots und Aufnahmen", fr: "Captures et enregistrement", es: "Capturas y grabación", pt: "Capturas e gravação", ja: "スクリーンショットと録画", zh: "截图和录制", tw: "截圖和錄製", tr: "Ekran görüntüleri ve kayıt", ar: "لقطات الشاشة والتسجيل", uk: "Знімки й запис", pl: "Zrzuty i nagrywanie", cs: "Snímky a záznam", ko: "스크린샷 및 녹화"),
        BarClip | BarEmoji | BarPowerMenu | BarToggle | BarHdr =>
            t!("Системные функции", "System controls", de: "Systemsteuerung", fr: "Commandes système", es: "Controles del sistema", pt: "Controles do sistema", ja: "システム制御", zh: "系统控制", tw: "系統控制", tr: "Sistem denetimleri", ar: "عناصر التحكم بالنظام", uk: "Системні функції", pl: "Sterowanie systemem", cs: "Systém", ko: "시스템 제어"),
        BarTile | BarAlwaysOnTop | BarCloseWindow | BarSnapLeft | BarSnapRight | BarSnapUp | BarSnapDown |
        BarMoveLeftMonitor | BarMoveRightMonitor | BarMinimizeAll | BarRestoreAll | BarMinimizeOthers =>
            t!("Управление окнами", "Window management", de: "Fensterverwaltung", fr: "Gestion des fenêtres", es: "Gestión de ventanas", pt: "Gerenciar janelas", ja: "ウィンドウ管理", zh: "窗口管理", tw: "視窗管理", tr: "Pencere yönetimi", ar: "إدارة النوافذ", uk: "Керування вікнами", pl: "Zarządzanie oknami", cs: "Správa oken", ko: "창 관리"),
        Desktop1 | Desktop2 | Desktop3 | DesktopPrev =>
            t!("Виртуальные рабочие столы", "Virtual desktops", de: "Virtuelle Desktops", fr: "Bureaux virtuels", es: "Escritorios virtuales", pt: "Áreas de trabalho virtuais", ja: "仮想デスクトップ", zh: "虚拟桌面", tw: "虛擬桌面", tr: "Sanal masaüstleri", ar: "أسطح مكتب افتراضية", uk: "Віртуальні робочі столи", pl: "Pulpity wirtualne", cs: "Virtuální plochy", ko: "가상 데스크톱"),
        _ if act.id().starts_with("tiler.") =>
            t!("Мозаика окон", "Window tiling", de: "Fenster anordnen", fr: "Mosaïque", es: "Mosaico de ventanas", pt: "Mosaico de janelas", ja: "ウィンドウの整列", zh: "平铺窗口", tw: "平鋪視窗", tr: "Pencere döşeme", ar: "تجانب النوافذ", uk: "Мозаїка вікон", pl: "Kafelkowanie okien", cs: "Dlaždice oken", ko: "창 타일링"),
        _ => tool(act.tool()),
    }
}
