//! Keep the setting name visible during validation. Instructions and errors
//! share the secondary slot and wrap only when they need another line.
use super::*;

fn labels(pr: &Prompt) -> (String, &'static str) {
    match pr {
        Prompt::HotName => (
            t!("Имя сети точки доступа", "Hotspot name", ja: "ホットスポットのネットワーク名", pt: "Nome da rede do hotspot", zh: "热点网络名称", es: "Nombre de red del punto de acceso", de: "Netzwerkname des Hotspots", fr: "Nom du réseau du point d’accès", tr: "Erişim noktası ağ adı", tw: "熱點網路名稱", uk: "Назва мережі точки доступу", ar: "اسم شبكة نقطة الاتصال", pl: "Nazwa sieci hotspotu").into(),
            t!("до 32 байт", "Up to 32 bytes", ja: "32 バイトまで", pt: "até 32 bytes", zh: "最多 32 字节", es: "hasta 32 bytes", de: "bis zu 32 Byte", fr: "32 octets maximum", tr: "en fazla 32 bayt", tw: "最多 32 位元組", uk: "до 32 байтів", ar: "حتى 32 بايت", pl: "do 32 bajtów"),
        ),
        Prompt::HotPass => (
            t!("Новый пароль точки доступа", "Hotspot password", ja: "ホットスポットの新しいパスワード", pt: "Nova senha do hotspot", zh: "新的热点密码", es: "Nueva contraseña del punto de acceso", de: "Neues Hotspot-Kennwort", fr: "Nouveau mot de passe du point d’accès", tr: "Yeni erişim noktası parolası", tw: "新熱點密碼", uk: "Новий пароль точки доступу", ar: "كلمة مرور نقطة اتصال جديدة", pl: "Nowe hasło hotspotu").into(),
            t!("8–63 символа, латиница", "8–63 ASCII characters", ja: "ASCII 8 ～ 63 文字", pt: "8–63 caracteres ASCII", zh: "8–63 个 ASCII 字符", es: "8–63 caracteres ASCII", de: "8–63 ASCII-Zeichen", fr: "8 à 63 caractères ASCII", tr: "8-63 ASCII karakter", tw: "8–63 個 ASCII 字元", uk: "8–63 символи, латиниця", ar: "8–63 حرف ASCII", pl: "8–63 znaki ASCII"),
        ),
        Prompt::NightSchedule => (
            t!("Ночной свет", "Night light schedule", ja: "夜間モード", pt: "Luz noturna", zh: "夜间模式", cs: "Noční světlo", es: "Luz nocturna", de: "Nachtlicht", fr: "Éclairage nocturne", tr: "Gece ışığı", tw: "夜間光線", ko: "야간 모드", uk: "Нічне світло", ar: "أوقات الإضاءة الليلية", pl: "Godziny trybu nocnego").into(),
            t!("время ЧЧ:ММ-ЧЧ:ММ · пусто: выкл.", "HH:MM-HH:MM · Leave blank to turn off", ja: "時刻 HH:MM-HH:MM · 空欄でオフ", pt: "horários HH:MM-HH:MM · vazio: desligado", zh: "时间 HH:MM-HH:MM · 留空：关闭", cs: "časy HH:MM-HH:MM · prázdné: vypnuto", es: "horas HH:MM-HH:MM · vacío: desactivado", de: "Zeiten HH:MM-HH:MM · leer: aus", fr: "heures HH:MM-HH:MM · vide : désactivé", tr: "saatler SS:DD-SS:DD · boş: kapalı", tw: "時間 HH:MM-HH:MM · 留空：關閉", ko: "시각 HH:MM-HH:MM · 비움: 끔", uk: "час ГГ:ХХ-ГГ:ХХ · порожньо: вимк.", ar: "HH:MM-HH:MM · فارغ: إيقاف", pl: "GG:MM-GG:MM · puste: wyłączone"),
        ),
        Prompt::Ssid => (
            t!("Имя скрытой сети", "Hidden network name", ja: "非表示のネットワーク名", pt: "Nome da rede oculta", zh: "隐藏网络名称", es: "Nombre de la red oculta", de: "Name des ausgeblendeten Netzwerks", fr: "Nom du réseau masqué", tr: "Gizli ağ adı", tw: "隱藏網路名稱", uk: "Назва прихованої мережі", ar: "اسم شبكة مخفي", pl: "Nazwa ukrytej sieci").into(),
            "",
        ),
        Prompt::Proxy(false) => (
            t!("Прокси", "Proxy address", ja: "プロキシ", pt: "Proxy", zh: "代理", es: "Proxy", de: "Proxy", fr: "Proxy", tr: "Proxy", tw: "Proxy", uk: "Проксі", ar: "الوكيل", pl: "Proxy").into(),
            t!("адрес:порт · пусто: убрать", "Host:port · Leave blank to remove", ja: "ホスト:ポート · 空欄で削除", pt: "host:porta · vazio: remover", zh: "主机:端口 · 留空：移除", es: "host:puerto · vacío: quitar", de: "Host:Port · leer: entfernen", fr: "hôte :port · vide : supprimer", tr: "sunucu:port · boş bırak: kaldır", tw: "主機:連接埠 · 留空：移除", uk: "адреса:порт · порожньо: прибрати", ar: "host:port · فارغ: إزالة", pl: "host:port · puste: usuń"),
        ),
        Prompt::Proxy(true) => (
            t!("Адрес скрипта PAC", "PAC script URL", ja: "PAC スクリプトのアドレス", pt: "Endereço do script PAC", zh: "PAC 脚本地址", es: "Dirección del script PAC", de: "Adresse des PAC-Skripts", fr: "Adresse du script PAC", tr: "PAC betiği adresi", tw: "PAC 指令碼位址", uk: "Адреса скрипту PAC", ar: "عنوان برنامج PAC النصي", pl: "Adres skryptu PAC").into(),
            t!("пусто: убрать", "Leave blank to remove", ja: "空欄で削除", pt: "vazio: remover", zh: "留空：移除", es: "vacío: quitar", de: "leer: entfernen", fr: "vide : supprimer", tr: "boş bırak: kaldır", tw: "留空：移除", uk: "порожньо: прибрати", ar: "فارغ: إزالة", pl: "puste: usuń"),
        ),
        Prompt::Dns(_) => (
            t!("DNS", "DNS servers", ar: "DNS", ja: "DNS", pt: "DNS", zh: "DNS", cs: "DNS", es: "DNS", de: "DNS", fr: "DNS", tr: "DNS", tw: "DNS", ko: "DNS", uk: "DNS", pl: "DNS").into(),
            t!("основной, запасной · пусто: DHCP", "Primary, secondary · Leave blank for DHCP", ar: "الأساسي، الثانوي · فارغ: DHCP", ja: "優先、代替 · 空欄: DHCP", pt: "primário, secundário · vazio: DHCP", zh: "首选、备用 · 留空：DHCP", cs: "primární, sekundární · prázdné: DHCP", es: "primario, secundario · vacío: DHCP", de: "primär, sekundär · leer: DHCP", fr: "primaire, secondaire · vide\u{00a0}: DHCP", tr: "birincil, ikincil · boş: DHCP", tw: "主要、次要 · 留空：DHCP", ko: "기본, 보조 · 비움: DHCP", uk: "основний, запасний · порожньо: DHCP", pl: "podstawowy, zapasowy · puste: DHCP"),
        ),
        Prompt::Ipv4(_) => (
            t!("IPv4", "IPv4 address", ar: "IPv4", ja: "IPv4", pt: "IPv4", zh: "IPv4", cs: "IPv4", es: "IPv4", de: "IPv4", fr: "IPv4", tr: "IPv4", tw: "IPv4", ko: "IPv4", uk: "IPv4", pl: "IPv4").into(),
            t!("IPv4/префикс, шлюз · связь прервётся на 1-2 с", "Address/prefix, gateway · Disconnects for 1–2 seconds", ar: "IPv4/البادئة، البوابة · ينقطع الاتصال 1-2 ث", ja: "IPv4/プレフィックス、ゲートウェイ · 1-2秒切断されます", pt: "IPv4/prefixo, gateway · a conexão cai por 1-2 s", zh: "IPv4/前缀，网关 · 应用时会短暂断网 1-2 秒", cs: "IPv4/prefix, brána · připojení se na 1-2 s přeruší", es: "IPv4/prefijo, puerta de enlace · se corta 1-2 s", de: "IPv4/Präfix, Gateway · Verbindung bricht 1-2 s ab", fr: "IPv4/préfixe, passerelle · coupure de 1-2 s", tr: "IPv4/önek, ağ geçidi · bağlantı 1-2 sn kesilir", tw: "IPv4/首碼，閘道 · 套用時會短暫斷線 1-2 秒", ko: "IPv4/접두사, 게이트웨이 · 1-2초간 연결이 끊깁니다", uk: "IPv4/префікс, шлюз · зв'язок перерветься на 1-2 с", pl: "IPv4/prefiks, brama · połączenie przerwie się na 1-2 s"),
        ),
        Prompt::EapUser(n) => (
            tf!("Имя пользователя для «{}»", "User name for \"{}\"", ja: "「{}」のユーザー名", pt: "Nome de usuário para \"{}\"", zh: "“{}”的用户名", es: "Nombre de usuario para «{}»", de: "Benutzername für „{}“", fr: "Nom d’utilisateur pour « {} »", tr: "\"{}\" için kullanıcı adı", tw: "「{}」的使用者名稱", uk: "Ім'я користувача для «{}»", ar: "اسم المستخدم لـ\"{}\"", pl: "Nazwa użytkownika dla „{}”", n.ssid),
            t!("домен\\имя", "domain\\name", ja: "ドメイン\\名前", pt: "domínio\\nome", zh: "域\\用户名", es: "dominio\\nombre", de: "Domäne\\Name", fr: "domain\\name", tr: "etki alanı\\ad", tw: "網域\\名稱", uk: "домен\\ім'я", ar: "domain\\name", pl: "domena\\nazwa"),
        ),
        Prompt::Key(n, true) => (
            tf!("Пароль «{}»", "Password for \"{}\"", ja: "「{}」のパスワード", pt: "Senha de \"{}\"", zh: "“{}”的密码", es: "Contraseña para «{}»", de: "Kennwort für „{}“", fr: "Mot de passe pour « {} »", tr: "\"{}\" için parola", tw: "「{}」的密碼", uk: "Пароль «{}»", ar: "كلمة المرور لـ\"{}\"", pl: "Hasło do „{}”", n.ssid),
            t!("пусто: открытая", "Leave blank for an open network", ja: "空欄: オープン", pt: "vazio: aberta", zh: "留空：开放网络", es: "vacía: red abierta", de: "leer: offen", fr: "vide : réseau ouvert", tr: "boş bırakın: açık ağ", tw: "留空：開放式網路", uk: "порожньо: відкрита", ar: "فارغ: مفتوحة", pl: "puste: sieć otwarta"),
        ),
        Prompt::EapPass(n, _) | Prompt::Key(n, false) => (
            tf!("Пароль «{}»", "Password for \"{}\"", ja: "「{}」のパスワード", pt: "Senha de \"{}\"", zh: "“{}”的密码", es: "Contraseña para «{}»", de: "Kennwort für „{}“", fr: "Mot de passe pour « {} »", tr: "\"{}\" için parola", tw: "「{}」的密碼", uk: "Пароль «{}»", ar: "كلمة المرور لـ\"{}\"", pl: "Hasło do „{}”", n.ssid),
            "",
        ),
    }
}

pub(super) struct Header<'a> {
    title: String,
    detail: &'a str,
    error: bool,
    name: RECT,
    note: RECT,
    stacked: bool,
}

impl Header<'_> {
    pub(super) fn paint(&self, ink: &mut Ink, t: &Theme) {
        let color = |c| winrust_common::ui::legible(c,t.banner(),surface::TEXT_TARGET);
        ink.bold(type_scale::BODY,&self.title,self.name,color(t.fg),DT_LEFT);
        if !self.detail.is_empty() {
            let flags = if self.stacked { DT_WORDBREAK } else { DT_LEFT };
            ink.body(type_scale::HELPER,self.detail,self.note,color(if self.error { t.bad } else { t.dim }),flags);
        }
    }
}

// Only the top edge changes for wrapping. The edit, buttons and caret never jump.
fn bounds(panel: &mut RECT, dpi: i32, title: i32, detail: i32, lines: i32) -> (RECT, RECT, bool) {
    let p = |v| v*dpi/96;
    let inner = inset(*panel,p(FORM_PAD));
    let gap = p(space::CONTROL);
    let width = inner.right-inner.left;
    let stacked = detail > 0 && title+gap+detail > width;
    let extra = if stacked { lines.clamp(1,3)*p(banner::TITLE) } else { 0 };
    panel.top -= extra;
    let name = RECT { top:inner.top-extra, bottom:inner.top-extra+p(banner::TITLE), ..inner };
    let note = if stacked {
        RECT { top:name.bottom, bottom:name.bottom+extra, ..inner }
    } else {
        RECT { left:(name.left+title+gap).min(name.right),..name }
    };
    (name,note,stacked)
}

pub(super) unsafe fn measure<'a>(dc: HDC, a: &'a App, pr: &Prompt, panel: &mut RECT) -> Header<'a> {
    let (title,hint) = labels(pr);
    let detail = a.msg.as_deref().unwrap_or(hint);
    let width = panel.right-panel.left-2*(FORM_PAD*a.dpi/96);
    let height = banner::TITLE*a.dpi/96;
    let px = |size: type_scale::Size| (size.px()*a.dpi as f32/96.0).round() as i32;
    let face = winrust_common::style::ui_face();
    let line = |s: &str, size, weight, font| {
        if s.is_empty() { return (0,0); }
        winrust_common::dwrite::measure_line(s,face,weight,px(size),height).unwrap_or_else(|| unsafe {
            let w = text_width(dc,font,s);
            let mut tm = TEXTMETRICW::default();
            GetTextMetricsW(dc,&mut tm);
            (w,(height-tm.tmHeight)/2+tm.tmAscent)
        })
    };
    let saved = unsafe { SaveDC(dc) };
    let (title_w,base) = line(&title,type_scale::BODY,type_scale::SEMIBOLD,a.fonts[4]);
    let (detail_w,helper_base) = line(detail,type_scale::HELPER,type_scale::REGULAR,a.fonts[3]);
    let lines = if title_w+detail_w+space::CONTROL*a.dpi/96 > width && !detail.is_empty() {
        unsafe {
            SelectObject(dc,a.fonts[3] as _);
            let text_h = winrust_common::dwrite::measure_text(dc,detail,width.max(1),DT_NOPREFIX|DT_WORDBREAK).1;
            (text_h+height-1)/height.max(1)
        }
    } else { 1 };
    unsafe { RestoreDC(dc,saved); }
    let (name,mut note,stacked) = bounds(panel,a.dpi,title_w,detail_w,lines);
    if !stacked && !detail.is_empty() {
        note.top += base-helper_base;
        note.bottom += base-helper_base;
    }
    Header {title,detail,error:a.msg.is_some(),name,note,stacked}
}

pub(crate) unsafe fn hit_panel(hwnd: HWND, panel: &mut RECT) {
    unsafe {
        let dc = GetDC(hwnd);
        APP.with_borrow(|a| {
            if let Some(pr) = &a.prompt { measure(dc,a,pr,panel); }
        });
        ReleaseDC(hwnd,dc);
    }
}

#[test]
fn instructions_wrap_upward_without_moving_the_field() {
    for dpi in [96,120,144,168,192] {
        let layout = super::prompt_layout(950*dpi/96,560*dpi/96,dpi);
        let mut panel = layout.panel;
        let (title,detail,stacked) = bounds(&mut panel,dpi,110,160,1);
        assert!(!stacked && title.top == detail.top && panel.top == layout.panel.top);
        let (name,note,stacked) = bounds(&mut panel,dpi,180,2000,2);
        assert!(stacked && panel.top < layout.panel.top);
        assert!(name.bottom <= note.top && note.bottom == title.bottom && note.bottom < layout.field.top);
        assert_eq!(layout.panel.bottom,panel.bottom);
    }
}

#[test]
fn inline_hints_and_errors_share_the_title_baseline() {
    use winrust_common::{dwrite::measure_line, style::ui_face};
    let dc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
    assert!(!dc.is_null());
    for dpi in [96,120,144,168,192] {
        let height = banner::TITLE*dpi/96;
        let baseline = |text: &str, size: type_scale::Size, weight| {
            let px = (size.px()*dpi as f32/96.0).round() as i32;
            measure_line(text,ui_face(),weight,px,height).unwrap().1
        };
        for (pr,msg) in [(Prompt::Dns(String::new()),None),(Prompt::Proxy(false),Some("Not a valid address".into()))] {
            let a = App { dpi, msg, ..App::default() };
            let mut layout = super::prompt_layout(950*dpi/96,560*dpi/96,dpi);
            let header = unsafe { measure(dc,&a,&pr,&mut layout.panel) };
            assert!(!header.stacked && !header.detail.is_empty());
            let title = baseline(&header.title,type_scale::BODY,type_scale::SEMIBOLD);
            let detail = baseline(header.detail,type_scale::HELPER,type_scale::REGULAR);
            assert_eq!(header.name.top+title,header.note.top+detail,"dpi {dpi}");
            assert!(header.note.bottom < layout.field.top);
        }
    }
    unsafe { DeleteDC(dc); }
}
