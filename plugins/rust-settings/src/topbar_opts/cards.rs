//! Navigation to taskbar subpages.

use super::*;
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TopbarView {
    Home,
    Taskbar,
    Island,
    Position,
    Buttons,
    Windows,
    Shots,
    Clock,
    More,
    Enhancements,
    BarMenu,
}

const VIEWS: [TopbarView; 9] = [
    TopbarView::Taskbar,
    TopbarView::Island,
    TopbarView::Position,
    TopbarView::Buttons,
    TopbarView::Windows,
    TopbarView::Shots,
    TopbarView::Clock,
    TopbarView::More,
    TopbarView::Enhancements,
];

thread_local! {
    static VIEW: Cell<TopbarView> = const { Cell::new(TopbarView::Home) };
    static INDEX: RefCell<Vec<(String, Vec<Row>)>> = const { RefCell::new(Vec::new()) };
}

use tokens::panel::{CARD_TOP, CARD_H, CARD_GAP};

pub(crate) fn current_view() -> TopbarView { VIEW.get() }
pub(crate) fn is_home() -> bool { VIEW.get() == TopbarView::Home }
pub(crate) fn open_bar_menu() { VIEW.set(TopbarView::BarMenu); }
pub(crate) fn go_cards() { VIEW.set(TopbarView::Home); }
/// One level up: the bar menu's editor is opened from "Theme & editors".
pub(crate) fn close_view() { VIEW.set(if VIEW.get() == TopbarView::BarMenu { TopbarView::More } else { TopbarView::Home }); }

fn island_status() -> (bool, &'static str) {
    if read_opt("topbar-island.txt") != 0 {
        if read_opt("topbar-island-notch.txt") != 0 {
            (true, t!("Вырез", "Notch", ar: "النتوء", zh: "刘海", tw: "瀏海", es: "Muesca", ja: "ノッチ", pt: "Entalhe", uk: "Виріз", fr: "Encoche", de: "Notch", tr: "Çentik", pl: "Wcięcie"))
        } else {
            (true, t!("Остров", "Floating", ar: "عائم", zh: "悬浮", tw: "懸浮", es: "Flotante", ja: "フロート", pt: "Flutuante", uk: "Острів", fr: "Flottante", de: "Schwebend", tr: "Yüzen", pl: "Pływający"))
        }
    } else {
        (false, t!("Выкл.", "Off", ar: "إيقاف", zh: "已关闭", tw: "已關閉", es: "Desactivada", ja: "オフ", pt: "Desativada", uk: "Вимк.", fr: "Désactivé", de: "Aus", tr: "Kapalı", pl: "Wył."))
    }
}

fn card_meta(v: TopbarView) -> (&'static str, String, String) {
    match v {
        TopbarView::Taskbar => ("\u{E90E}",
            t!("Расположение и поведение", "Layout & behavior", ar: "التخطيط والسلوك", ja: "配置と動作", pt: "Layout e comportamento", zh: "布局和行为", es: "Diseño y comportamiento", tw: "配置與行為", uk: "Розташування й поведінка", fr: "Disposition et comportement", de: "Layout und Verhalten", tr: "Düzen ve davranış", pl: "Układ i zachowanie").into(),
            t!("Положение, скрытие, размер, прозрачность, макет и Пуск.", "Position, auto-hide and opacity", ar: "الموضع، والإخفاء التلقائي، والحجم، والعتامة، والتخطيط، وزر ابدأ.", zh: "位置、自动隐藏、大小、不透明度、布局与开始按钮。", tw: "位置、自動隱藏、大小、不透明度、配置與開始按鈕。", es: "Posición, ocultar, tamaño, opacidad, diseño e Inicio.", ja: "位置・自動非表示・サイズ・不透明度・配置・スタート。", pt: "Posição, ocultar, tamanho, opacidade, layout e Iniciar.", uk: "Положення, приховування, розмір, прозорість, макет і Пуск.", fr: "Position, masquage automatique, taille, opacité, disposition et bouton Démarrer.", de: "Position, automatisches Ausblenden, Größe, Deckkraft, Anordnung und Start-Schaltfläche.", tr: "Konum, otomatik gizleme, boyut, opaklık, düzen ve Başlat düğmesi.", pl: "Położenie, autoukrywanie, rozmiar, krycie, układ i przycisk Start.").into()),
        TopbarView::Island => ("",
            t!("Динамический остров", "Dynamic Island", ar: "Dynamic Island", ja: "ダイナミック アイランド", pt: "Ilha dinâmica", zh: "灵动岛", es: "Isla dinámica", tw: "動態島", uk: "Динамічний острів", fr: "Dynamic Island", de: "Dynamic Island", tr: "Dynamic Island", pl: "Dynamiczna wyspa").into(),
            t!("Форма, вид в покое, уведомления, показатели и анимация.", "Shape, alerts and animation", ar: "الشكل، والمظهر عند السكون، والتنبيهات، والإحصاءات، والرسوم المتحركة.", zh: "形状、空闲外观、提醒、状态统计与动画。", tw: "形狀、閒置外觀、提醒、系統狀態與動畫。", es: "Forma, reposo, avisos, estadísticas y animación.", ja: "形状・待機時・通知・統計・アニメーション。", pt: "Forma, repouso, alertas, estatísticas e animação.", uk: "Форма, вигляд у спокої, сповіщення, показники й анімація.", fr: "Forme, aspect au repos, alertes, statistiques et animation.", de: "Form, Ruheansicht, Hinweise, Statistiken und Animation.", tr: "Şekil, boştaki görünüm, uyarılar, istatistikler ve animasyon.", pl: "Kształt, wygląd w spoczynku, alerty, statystyki i animacja.").into()),
        TopbarView::Position => ("\u{E740}",
            t!("Значки и интервалы", "Icons & spacing", ar: "الأيقونات والتباعد", ja: "アイコンと間隔", pt: "Ícones e espaçamento", zh: "图标和间距", es: "Iconos y espaciado", tw: "圖示與間距", uk: "Піктограми й інтервали", fr: "Icônes et espacement", de: "Symbole und Abstände", tr: "Simgeler ve aralık", pl: "Ikony i odstępy").into(),
            t!("Значки, отступы, индикатор, шрифт и плавающий док.", "App indicators and floating dock", ar: "أحجام الأيقونات، والتباعد، وعلامة التشغيل، والنص، والإرساء العائم.", zh: "图标大小、间距、运行标记、文字与悬浮停靠栏。", tw: "圖示大小、間距、執行標記、文字與浮動 Dock。", es: "Iconos, espaciado, marca activa, texto y dock flotante.", ja: "アイコン・間隔・実行マーク・文字・フローティングドック。", pt: "Ícones, espaçamento, marca, texto e dock flutuante.", uk: "Значки, відступи, індикатор, шрифт і плавучий док.", fr: "Taille des icônes, espacement, repère des applications ouvertes, texte et dock flottant.", de: "Symbolgrößen, Abstände, Markierung geöffneter Apps, Text und schwebendes Dock.", tr: "Simge boyutları, aralık, açık uygulama işareti, metin ve yüzen dock.", pl: "Rozmiary ikon, odstępy, znacznik działania, tekst i pływający dok.").into()),
        TopbarView::Buttons => ("\u{E8A9}",
            t!("Кнопки и виджеты", "Buttons & widgets", ar: "الأزرار وعناصر واجهة المستخدم", ja: "ボタンとウィジェット", pt: "Botões e widgets", zh: "按钮与小组件", es: "Botones y widgets", tw: "按鈕與小工具", uk: "Кнопки та віджети", fr: "Boutons et widgets", de: "Schaltflächen und Widgets", tr: "Düğmeler ve pencere öğeleri", pl: "Przyciski i widżety").into(),
            t!("Поиск, макет Пуска, питание, трей и CPU/RAM.", "Start, power, search and tray", ar: "البحث، وتخطيط ابدأ، وأزرار الطاقة، وعلبة النظام، وCPU/RAM.", zh: "搜索、开始菜单布局、电源、托盘与 CPU/RAM。", tw: "搜尋、開始功能表配置、電源、系統匣與 CPU/RAM。", es: "Buscar, diseño de Inicio, energía, bandeja y CPU/RAM.", ja: "検索・スタート配置・電源・トレイ・CPU/RAM。", pt: "Busca, layout do Iniciar, energia, bandeja e CPU/RAM.", uk: "Пошук, макет Пуску, живлення, трей і CPU/RAM.", fr: "Recherche, disposition de Démarrer, boutons d’alimentation, zone de notification et CPU/RAM.", de: "Suche, Startlayout, Ein/Aus-Schaltflächen, Infobereich und CPU/RAM.", tr: "Arama, Başlat düzeni, güç düğmeleri, sistem tepsisi ve CPU/RAM.", pl: "Wyszukiwanie, układ Start, przyciski zasilania, zasobnik i CPU/RAM.").into()),
        TopbarView::Windows => ("\u{E7F4}",
            t!("Окна и уведомления", "Windows & alerts", ar: "النوافذ والتنبيهات", ja: "ウィンドウと通知", pt: "Janelas e alertas", zh: "窗口与通知", es: "Ventanas y avisos", tw: "視窗與通知", uk: "Вікна та сповіщення", fr: "Fenêtres et alertes", de: "Fenster und Hinweise", tr: "Pencereler ve uyarılar", pl: "Okna i alerty").into(),
            t!("Мониторы, превью, колесо мыши, Alt+Tab и уведомления.", "Displays, previews and Alt+Tab", ar: "الشاشات، والمعاينات، والعجلة، وAlt+Tab، والإعلامات.", zh: "多显示器、预览、滚轮、Alt+Tab 与通知。", tw: "多顯示器、預覽、滾輪、Alt+Tab 與通知。", es: "Monitores, vistas previas, rueda, Alt+Tab y avisos.", ja: "モニター・プレビュー・ホイール・Alt+Tab・通知。", pt: "Monitores, prévias, roda, Alt+Tab e notificações.", uk: "Монітори, прев’ю, коліщатко, Alt+Tab і сповіщення.", fr: "Écrans, aperçus, molette, Alt+Tab et notifications.", de: "Monitore, Vorschauen, Mausrad, Alt+Tab und Benachrichtigungen.", tr: "Ekranlar, önizlemeler, tekerlek, Alt+Tab ve bildirimler.", pl: "Monitory, podglądy, kółko, Alt+Tab i powiadomienia.").into()),
        TopbarView::Shots => ("\u{E722}",
            t!("Снимки экрана", "Screenshots", ar: "لقطات الشاشة", ja: "スクリーンショット", pt: "Capturas de tela", zh: "截图与录屏", es: "Capturas", tw: "螢幕擷取", uk: "Знімки екрана", fr: "Captures d’écran", de: "Bildschirmfotos", tr: "Ekran görüntüleri", pl: "Zrzuty ekranu").into(),
            t!("PrtSc, лупа, формат и запись звука.", "Print Screen, recording and formats", ar: "مفتاح اختصار PrtSc، والمكبّر، والتنسيق، وتسجيل الصوت.", zh: "PrtSc 快捷键、放大镜、格式与录音。", tw: "PrtSc 快速鍵、放大鏡、格式與錄音。", es: "PrtSc, lupa, formato y grabación de audio.", ja: "PrtSc・拡大鏡・形式・録音。", pt: "PrtSc, lupa, formato e gravação de áudio.", uk: "PrtSc, лупа, формат і запис звуку.", fr: "Touche Impr. écran, loupe, format et enregistrement du son.", de: "Druck-Taste, Lupe, Format und Tonaufnahme.", tr: "PrtSc tuşu, büyüteç, biçim ve ses kaydı.", pl: "Klawisz PrtSc, lupa, format i nagrywanie dźwięku.").into()),
        TopbarView::Clock => ("\u{E823}",
            t!("Часы", "Clock", ar: "الساعة", ja: "時計", pt: "Relógio", zh: "时钟", es: "Reloj", tw: "時鐘", uk: "Годинник", fr: "Horloge", de: "Uhr", tr: "Saat", pl: "Zegar").into(),
            t!("Время 12/24 ч, дата, секунды, день и номер недели.", "Time, date and calendar", ar: "وقت 12/24 ساعة، وتنسيق التاريخ، والثواني، ويوم الأسبوع، والأسبوع.", zh: "12/24 小时制、日期格式、秒数、星期与周数。", tw: "12/24 小時制、日期格式、秒數、星期與週數。", es: "Hora 12/24 h, fecha, segundos, día y semana.", ja: "12/24時間・日付・秒・曜日・週番号。", pt: "Hora 12/24 h, data, segundos, dia e semana.", uk: "Час 12/24 год, дата, секунди, день і номер тижня.", fr: "Heure sur 12 ou 24 h, format de date, secondes, jour et semaine.", de: "12/24-Stunden-Zeit, Datumsformat, Sekunden, Wochentag und Woche.", tr: "12/24 saat, tarih biçimi, saniye, gün ve hafta.", pl: "Czas 12/24 h, format daty, sekundy, dzień i numer tygodnia.").into()),
        TopbarView::Enhancements => ("\u{E9E9}",
            enhancements::title().into(),
            t!("F1, миниатюры, папки, расширения и вставка файлов.", "File previews, dates and extensions", es: "F1, vistas previas, carpetas, extensiones y pegado de archivos.", ar: "F1، والمعاينات، والمجلدات، والملحقات، ولصق الملفات.", tw: "F1、縮圖、資料夾、副檔名和貼上檔案。", fr: "F1, aperçus, dossiers, extensions et collage de fichiers.", de: "F1, Vorschauen, Ordner, Erweiterungen und Einfügen von Dateien.", tr: "F1, önizlemeler, klasörler, uzantılar ve dosya yapıştırma.", pl: "F1, podglądy, foldery, rozszerzenia i wklejanie plików.").into()),
        _ => ("\u{E771}",
            t!("Тема и редакторы", "Theme & editors", ar: "السمة والمحررات", ja: "テーマと編集", pt: "Tema e editores", zh: "主题与编辑器", es: "Tema y editores", tw: "佈景主題與編輯器", uk: "Тема й редактори", fr: "Thème et éditeurs", de: "Design und Editoren", tr: "Tema ve düzenleyiciler", pl: "Motyw i edytory").into(),
            t!("Цвета, затемнение, виды, меню, клавиши и сброс.", "Dimming, menus and shortcuts", ar: "الألوان، والتعتيم، والمظاهر، وقائمة الشريط، ومفاتيح الاختصار، وإعادة التعيين.", zh: "颜色、变暗、外观、菜单、快捷键与重置。", tw: "色彩、變暗、外觀、選單、快速鍵與重設。", es: "Colores, atenuación, aspectos, menú, atajos y reinicio.", ja: "色・減光・外観・メニュー・キー・リセット。", pt: "Cores, escurecimento, visuais, menu, atalhos e reset.", uk: "Кольори, затемнення, вигляди, меню, клавіші й скидання.", fr: "Couleurs, assombrissement, apparences, menu de la barre, raccourcis et réinitialisation.", de: "Farben, Abdunkeln, Designs, Leistenmenü, Tastenkürzel und Zurücksetzen.", tr: "Renkler, karartma, görünümler, çubuk menüsü, kısayollar ve sıfırlama.", pl: "Kolory, przyciemnianie, style, menu paska, skróty i resetowanie.").into()),
    }
}

pub(crate) fn parent_title() -> Option<String> {
    (VIEW.get() == TopbarView::BarMenu).then(|| card_meta(TopbarView::More).1)
}

pub(crate) fn page_title() -> String {
    match VIEW.get() {
        TopbarView::Home => String::new(),
        TopbarView::BarMenu => t!("Меню панели", "Bar menu", ar: "قائمة الشريط", zh: "任务栏菜单", tw: "工作列選單", es: "Menú de la barra", ja: "バーメニュー", pt: "Menu da barra", uk: "Меню панелі", fr: "Menu de la barre", de: "Leistenmenü", tr: "Çubuk menüsü", pl: "Menu paska").into(),
        v => card_meta(v).1,
    }
}

/// Reads the rows of every card for the search. Which rows a card has depends on the options, so each new search reads them again.
pub(crate) fn refresh_index() {
    INDEX.set(VIEWS.iter().map(|&v| (card_meta(v).1, sections::rows_for(v))).collect());
}

/// The title and the rows of every card, as the search saw them last.
pub(crate) fn with_index<R>(f: impl FnOnce(&[(String, Vec<Row>)]) -> R) -> R {
    if INDEX.with_borrow(Vec::is_empty) { refresh_index(); }
    INDEX.with_borrow(|v| f(v))
}

pub(crate) fn open_view(title: &str) {
    if let Some(&v) = VIEWS.iter().find(|&&v| card_meta(v).1 == title) {
        VIEW.set(v);
    }
}

pub(super) fn grid_cols(area_logical: i32) -> usize {
    if area_logical < panel::CARD_COLUMNS_AT { 1 } else { 2 }
}

pub(crate) fn card_count() -> usize { VIEWS.len() }

pub(crate) fn card_rect(idx: usize, cw: i32, dpi: i32, scroll: i32) -> RECT {
    let p = |v: i32| v * dpi / 96;
    let (start_x, end) = col(cw, dpi);
    let area_w = end - start_x;
    let cols = grid_cols(area_w * 96 / dpi.max(1));
    let gap = p(CARD_GAP);
    let card_w = (area_w - gap * (cols as i32 - 1)) / cols as i32;
    let card_h = p(CARD_H);
    let (c, row) = ((idx % cols) as i32, (idx / cols) as i32);
    let left = start_x + c * (card_w + gap);
    let top = p(CARD_TOP) - scroll + row * (card_h + gap);
    RECT { left, top, right: left + card_w, bottom: top + card_h }
}

pub(crate) fn home_max_scroll(cw: i32, ch: i32, dpi: i32) -> i32 {
    let ch_l = ch * 96 / dpi.max(1);
    let (l, r) = col(cw, dpi);
    let cols = grid_cols((r - l) * 96 / dpi.max(1));
    let rows_n = VIEWS.len().div_ceil(cols) as i32;
    (CARD_TOP + rows_n * CARD_H + (rows_n - 1) * CARD_GAP + 28 - ch_l).max(0)
}

pub(crate) fn card_at(cw: i32, dpi: i32, scroll: i32, x: i32, y: i32) -> Option<usize> {
    if y < HEAD * dpi / 96 {
        return None;
    }
    (0..VIEWS.len()).find(|&i| {
        let r = card_rect(i, cw, dpi, scroll * dpi / 96);
        x >= r.left && x < r.right && y >= r.top && y < r.bottom
    })
}

pub(crate) fn click_card(idx: usize) -> bool {
    let Some(&v) = VIEWS.get(idx) else { return false };
    VIEW.set(v);
    true
}

pub(crate) unsafe fn paint_home(mem: HDC, a: &App, t: &Theme, cw: i32, ch: i32, scroll: i32, ink: &mut Ink) {
    let p = |v: i32| v * a.dpi / 96;
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    let sub_fg = mix(t.dim, t.fg, 0.25);
    let badge_sz = p(28);
    for (i, &v) in VIEWS.iter().enumerate() {
        let r = card_rect(i, cw, a.dpi, scroll);
        if r.bottom < p(HEAD) || r.top > ch {
            continue;
        }
        let (glyph, title, sub) = card_meta(v);
        let hot = a.hover == Some(i);
        let bt = r.top + (r.bottom - r.top - badge_sz) / 2;
        let badge = RECT { left: r.left + p(16), top: bt, right: r.left + p(16) + badge_sz, bottom: bt + badge_sz };
        let tint = mix(t.accent, t.fg, 0.18);
        let tx = badge.right + p(space::CONTROL);
        let right_edge = r.right - p(36);
        let status = (v == TopbarView::Island).then(|| {
            let (on, label) = island_status();
            let pw = unsafe { text_width(mem, a.fonts[0], label) }.min((right_edge - tx) / 3);
            let pr = RECT { left: right_edge - pw, right: right_edge, ..r };
            (on, label, pr)
        });
        unsafe {
            glass::with_canvas(mem, |g| {
                if hot { glass::fill_rounded_on(g, r, t.fg, 0.06, rd(diameter::CONTROL)); }
                glass::fill_rounded_on(g, RECT { top: r.bottom - 1, ..r }, t.fg, 0.10, 0);
                if v == TopbarView::Island {
                    let (cx, cy) = ((badge.left + badge.right) / 2, (badge.top + badge.bottom) / 2);
                    let screen = RECT { left: cx - p(10), top: cy - p(7), right: cx + p(10), bottom: cy + p(7) };
                    glass::outline(g, screen, tint, 1.0, 1.25 * a.dpi as f32 / 96.0, rd(5));
                    let island = RECT { left: cx - p(5), top: cy - p(4), right: cx + p(5), bottom: cy - p(1) };
                    glass::fill_rounded_on(g, island, tint, 1.0, rd(3));
                }
            });
            if !glyph.is_empty() {
                ink.icon(glyph_size::CATEGORY, glyph, badge, tint, DT_CENTER);
            }
            if let Some((on, label, pr)) = &status {
                ink.body(type_scale::DETAIL, label, *pr, if *on { t.fg } else { t.dim }, DT_RIGHT);
            }
            let title_right = status.as_ref().map_or(right_edge, |(_, _, pr)| (pr.left - p(8)).max(tx));
            ink.icon(glyph_size::CHEVRON, "\u{E76C}", RECT { left: r.right - p(26), top: r.top, right: r.right - p(space::CONTROL), bottom: r.bottom }, if hot { t.accent } else { mix(t.dim, t.fg, 0.35) }, DT_CENTER);
            ink.bold(type_scale::LINK, &title, RECT { left: tx, top: r.top + p(20), right: title_right, bottom: r.top + p(42) }, t.fg, DT_LEFT);
            ink.body(type_scale::CAPTION, &sub, RECT { left: tx, top: r.top + p(44), right: title_right, bottom: r.bottom - p(6) }, sub_fg, DT_LEFT | DT_WORDBREAK);
        }
    }
}
