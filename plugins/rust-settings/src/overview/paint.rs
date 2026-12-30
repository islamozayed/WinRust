//! Painting the sections of System overview.

use super::state::Disp;
use super::*;
use std::sync::Arc;

pub(crate) fn connected_text() -> &'static str {
    t!("Подключено", "Connected", ar: "متصل", ja: "接続済み", pt: "Conectado", zh: "已连接", cs: "Připojeno", es: "Conectado", de: "Verbunden", fr: "Connecté", tr: "Bağlı", tw: "已連線", ko: "연결됨", uk: "Підключено", pl: "Połączono")
}

pub(crate) fn title() -> &'static str {
    t!("Обзор системы", "System overview", ar: "نظرة عامة على النظام", ja: "システムの概要", pt: "Visão geral do sistema", zh: "系统概览", cs: "Přehled systému", es: "Resumen del sistema", de: "Systemübersicht", fr: "Vue d’ensemble", tr: "Sisteme genel bakış", tw: "系統概觀", ko: "시스템 개요", uk: "Огляд системи", pl: "Przegląd systemu")
}

pub(crate) fn subtitle() -> String {
    DISP.with_borrow(|d| d.name.clone())
}

/// "C: 338 of 476 GB used": how much of the drive is used, in one unit.
fn disk_text(letter: char, free: u64, total: u64) -> String {
    let gb = |b: u64| (b as f64 / (1u64 << 30) as f64).round() as u64;
    format!("{letter}: {}", drive_used_text(&gb(total.saturating_sub(free)).to_string(), &format!("{} GB", gb(total))))
}

fn control_label<'a>(rows: &'a [Row], want: &dyn Fn(&Row) -> bool) -> &'a str {
    rows.iter().map(|r| match r { Row::Hint(row, _) => row.as_ref(), _ => r })
        .find(|r| want(r)).and_then(find::label).unwrap_or_default()
}

pub(crate) unsafe fn paint(mem: HDC, a: &App, t: &Theme, cw: i32, ch: i32, scroll: i32, ink: &mut Ink) {
    let p = |v: i32| v * a.dpi / 96;
    let rd = |v: i32| if t.square { 0 } else { p(v) };
    let lay = geometry(cw, a.dpi);
    let (snap, d) = (SNAP.with_borrow(Arc::clone), DISP.with_borrow(Disp::clone));
    let (level, bt, wu) = (bright::level(), bt::state(), wu::state());
    let lit_k = fx::FX.with_borrow_mut(|f| f.row_hover(a.hover));
    let night = fx::FX.with_borrow_mut(|f| f.knob(usize::MAX, d.night));
    let on = |r: &RECT| place(r, cw, a.dpi, scroll);
    let visible = |r: &RECT| r.bottom > p(HEAD) && r.top < ch;
    let label = |page: usize, want: &dyn Fn(&Row) -> bool| control_label(&a.pages[page].rows, want);
    let above = |r: RECT, dy: i32| RECT { top: r.top - p(dy), bottom: r.top - p(dy) + p(20), ..r };
    let icon = mix(t.fg, t.accent, 0.35);
    unsafe {
        glass::with_canvas(mem, |g| {
            for c in lay.cards.iter().map(on).filter(visible) {
                glass::fill_rounded_on(g, c, t.group(), 1.0, rd(diameter::OVERVIEW));
            }
            for (i, (part, r)) in lay.parts.iter().enumerate() {
                let r = on(r);
                if !visible(&r) {
                    continue;
                }
                let lit = if a.hover == Some(i) { lit_k } else { 0.0 };
                let open = a.pick.as_ref().is_some_and(|pk| pk.row == i);
                let box_text = RECT { left: r.left + p(control::TEXT_PAD), right: r.right - p(control::TEXT_PAD), ..r };
                let row = above(r, 20);
                match *part {
                    Part::Title(page) => {
                        let name = match page {
                            NET_PAGE => t!("Сеть и устройства", "Network & devices", ar: "الشبكة والأجهزة", ja: "ネットワークとデバイス", pt: "Rede e dispositivos", zh: "网络和设备", cs: "Síť a zařízení", es: "Red y dispositivos", de: "Netzwerk und Geräte", fr: "Réseau et appareils", tr: "Ağ ve aygıtlar", tw: "網路與裝置", ko: "네트워크 및 장치", uk: "Мережа та пристрої", pl: "Sieć i urządzenia"),
                            _ => &a.pages[page].title,
                        };
                        ink.icon(glyph_size::NAV, ICONS[page].0, RECT { right: r.left + p(18), ..r }, icon, DT_LEFT);
                        ink.bold(type_scale::BODY, name, RECT { left: r.left + p(26), right: r.right - p(20), ..r }, t.fg, DT_LEFT);
                        ink.icon(glyph_size::SMALL, "\u{E76C}", r, mix(t.dim, t.accent, lit), DT_RIGHT);
                    }
                    Part::Bright => {
                        glass::slider(g, r.left, r.right, (r.top + r.bottom) / 2, level, t, a.dpi, a.hover == Some(i), a.drag.as_ref().is_some_and(|d| d.dial == Dial::Bright));
                        ink.body(type_scale::COMPACT, brightness_text(), row, mix(t.dim, t.fg, 0.6), DT_LEFT);
                        ink.bold(type_scale::COMPACT, &percent_text(level), row, t.fg, DT_RIGHT);
                    }
                    Part::Vol => {
                        glass::slider(g, r.left, r.right, (r.top + r.bottom) / 2, snap.volume, t, a.dpi, a.hover == Some(i), a.drag.as_ref().is_some_and(|d| d.dial == Dial::Sound(audio::Src::Out)));
                        ink.body(type_scale::COMPACT, label(1, &|r| matches!(r, Row::Slider(_, Dial::Sound(audio::Src::Out), ..))), row, mix(t.dim, t.fg, 0.6), DT_LEFT);
                        ink.bold(type_scale::COMPACT, &percent_text(snap.volume), row, t.fg, DT_RIGHT);
                    }
                    Part::Scale | Part::Out => {
                        glass::combo(g, r, t, a.dpi);
                        let (value, name) = if *part == Part::Out {
                            (snap.out.as_str(), label(1, &|r| matches!(r, Row::Cycle(_, _, Op::OutDev))))
                        } else {
                            (d.scale.as_str(), label(0, &|r| matches!(r, Row::Cycle(_, _, Op::Scale))))
                        };
                        ink.body(type_scale::COMPACT, value, RECT { right: r.right - p(control::ICON_SLOT), ..box_text }, t.fg, DT_LEFT);
                        ink.icon(glyph_size::CHEVRON, if open { "\u{E70E}" } else { "\u{E70D}" }, RECT { left: r.right - p(control::ICON_SLOT), ..r }, if open { t.accent } else { t.dim }, DT_CENTER);
                        let name_at = if *part == Part::Out { above(r, 24) } else { RECT { left: 2 * r.left - r.right, right: r.left - p(8), ..r } };
                        ink.body(type_scale::COMPACT, name, name_at, mix(t.dim, t.fg, 0.6), DT_LEFT);
                    }
                    Part::Hz(k) => {
                        let hz = d.rates[d.segs[k]];
                        if k == 0 {
                            let band = RECT { right: r.left + p(lay.cards[lay.display_card].right - lay.cards[lay.display_card].left - 2 * PAD), ..r };
                            glass::fill_rounded_on(g, band, if t.light { t.fg } else { 0 }, if t.light { 0.105 } else { 0.24 }, rd(12));
                            ink.body(type_scale::COMPACT, label(0, &|r| matches!(r, Row::Cycle(_, _, Op::Hz))), above(band, 24), mix(t.dim, t.fg, 0.6), DT_LEFT);

                        }
                        let cur = d.cur.is_some_and(|c| c.hz == hz);
                        let cell = inset(r, p(3));
                        if cur {
                            glass::fill_rounded_on(g, cell, t.accent, 1.0, rd(8));
                        } else {
                            glass::fill_rounded_on(g, cell, t.fg, 0.07 * lit, rd(13));
                        }
                        let s = format!("{hz} Hz");
                        if cur { ink.bold(type_scale::COMPACT, &s, r, t.on_accent, DT_CENTER) } else { ink.body(type_scale::COMPACT, &s, r, mix(t.dim, t.fg, 0.4), DT_CENTER) }
                    }
                    Part::Night => {
                        ink.body(type_scale::COMPACT, label(0, &|r| matches!(r, Row::Cycle(_, _, Op::Night))), RECT { right: r.right - p(56), ..r }, t.fg, DT_LEFT);
                        glass::switch(g, r.right, (r.top + r.bottom) / 2, Some(night), t, a.dpi, true);
                        glass::fill_rounded_on(g, RECT { top: r.bottom + p(8), bottom: r.bottom + p(8) + 1, ..r }, t.fg, 0.12, 0);
                    }
                    Part::Res => {
                        let f = RECT { left: (r.left + r.right) / 2, top: r.top + p(2), bottom: r.bottom - p(2), ..r };
                        glass::combo(g, f, t, a.dpi);
                        let name = label(0, &|r| matches!(r, Row::Cycle(_, _, Op::Res)));
                        let best = d.cur.is_some_and(|c| d.best == Some((c.w, c.h)));
                        let lr = RECT { right: f.left - p(8), ..r };
                        ink.body(type_scale::COMPACT, name, if best { RECT { bottom: r.top + p(18), ..lr } } else { lr }, t.fg, DT_LEFT);
                        if best {
                            let note = t!(" (рекомендуется)", " (Recommended)", ar: " (موصى به)", ja: " (推奨)", pt: " (recomendada)", zh: "（推荐）", cs: " (doporučeno)", es: " (recomendada)", de: " (empfohlen)", fr: " (recommandée)", tr: " (önerilen)", tw: "（建議）", ko: " (권장)", uk: " (рекомендовано)", pl: " (zalecane)");
                            ink.body(type_scale::CAPTION, note.trim_matches([' ', '(', ')', '（', '）']), RECT { top: r.top + p(18), ..lr }, t.dim, DT_LEFT);
                        }
                        let text = d.cur.map_or("—".into(), |c| format!("{} × {}", c.w, c.h));
                        ink.body(type_scale::COMPACT, &text, RECT { left: f.left + p(control::TEXT_PAD), right: r.right - p(control::ICON_SLOT), ..f }, t.fg, DT_LEFT);
                        ink.icon(glyph_size::CHEVRON, if open { "\u{E70E}" } else { "\u{E70D}" }, RECT { left: r.right - p(control::ICON_SLOT), ..r }, if open { t.accent } else { t.dim }, DT_CENTER);
                    }
                    Part::Disk => {
                        glass::fill_rounded_on(g, r, t.fg, 0.06 * lit, rd(8));
                        if let Some((letter, free, total)) = snap.disk.filter(|d| d.2 > 0) {
                            let track = RECT { top: r.bottom - p(capacity::HEIGHT), ..r };
                            draw::storage::meter(g, track, t, free, total);
                            ink.body(type_scale::CAPTION, &disk_text(letter, free, total), RECT { bottom: r.bottom - p(6), ..r }, t.fg, DT_LEFT);
                        }
                    }
                    Part::Power => {
                        glass::fill_rounded_on(g, r, t.fg, 0.06 * lit, rd(8));
                        ink.body(type_scale::DETAIL, &snap.power, r, t.fg, DT_RIGHT);
                    }
                    Part::Net | Part::Bt => {
                        glass::fill_rounded_on(g, r, t.fg, 0.06 * lit, rd(8));
                        let net = *part == Part::Net;
                        let (glyph, text, dot) = if net {
                            match &snap.net {
                                Some(n) => (if n.wifi { "\u{E701}" } else { "\u{E839}" }, format!("{}: {}", if n.wifi { "Wi-Fi" } else { "Ethernet" }, n.name), Some(if n.good { t.online.unwrap_or(t.good) } else { sidebar::warn(t) })),
                                None => ("\u{E774}", t!("Не подключено", "Not connected", ar: "غير متصل", ja: "未接続", pt: "Não conectado", zh: "未连接", cs: "Nepřipojeno", es: "No conectado", de: "Nicht verbunden", fr: "Non connecté", tr: "Bağlı değil", tw: "未連線", ko: "연결 안 됨", uk: "Не підключено", pl: "Nie połączono").into(), Some(t.off)),
                            }
                        } else {
                            let on: Vec<&str> = bt.paired.iter().filter(|d| d.connected).map(|d| d.name.as_str()).collect();
                            let s = match bt.bt {
                                None => t!("нет адаптера", "no adapter", ar: "لا يوجد محوّل", ja: "アダプターなし", pt: "sem adaptador", zh: "无适配器", cs: "žádný adaptér", es: "sin adaptador", de: "kein Adapter", fr: "aucun adaptateur", tr: "bağdaştırıcı yok", tw: "無介面卡", ko: "어댑터 없음", uk: "немає адаптера", pl: "brak karty").into(),
                                Some(true) if !on.is_empty() => on.join(", "),
                                Some(b) => security::on_label(b),
                            };
                            ("\u{E702}", format!("Bluetooth: {s}"), bt.bt.filter(|_| t.themed).map(|enabled| if enabled { t.good } else { t.dim }))
                        };
                        ink.icon(glyph_size::ACTION, glyph, RECT { right: r.left + p(20), ..r }, dot.unwrap_or(icon), DT_LEFT);
                        ink.body(type_scale::COMPACT, &text, RECT { left: r.left + p(26), ..r }, t.fg, DT_LEFT);
                    }
                    Part::Update => {
                        let none = wu.busy.is_none() && wu.found.as_ref().is_some_and(|f| wu::available(f) == 0);
                        let text = match (&wu.busy, &wu.found, &snap.checked) {
                            (None, None, Some(day)) => tf!("Последняя проверка: {}", "Last checked: {}", ar: "آخر تحقق: {}", ja: "前回の確認: {}", pt: "Última verificação: {}", zh: "上次检查：{}", cs: "Poslední kontrola: {}", es: "Última comprobación: {}", de: "Letzte Prüfung: {}", fr: "Dernière vérification : {}", tr: "Son denetim: {}", tw: "上次檢查：{}", ko: "마지막 확인: {}", uk: "Остання перевірка: {}", pl: "Ostatnio sprawdzono: {}", day),
                            _ => wu_status(&wu),
                        };
                        let r = RECT { right: (r.left + p(48) + text_width(mem, a.fonts[0], &text)).min(r.right), ..r };
                        glass::fill_rounded_on(g, r, t.fg, 0.06 * lit, rd(8));
                        ink.icon(glyph_size::ACTION, if none { "\u{E73E}" } else { "\u{E895}" }, RECT { right: r.left + p(20), ..r }, if none { sidebar::good(t) } else { icon }, DT_LEFT);
                        ink.body(type_scale::COMPACT, &text, RECT { left: r.left + p(26), right: r.right - p(4), ..r }, if none && t.themed { t.good } else { t.fg }, DT_LEFT);
                    }
                    Part::Check => {
                        let s = t!("Проверить", "Check now", ar: "التحقق الآن", ja: "今すぐ確認", pt: "Verificar agora", zh: "立即检查", cs: "Zkontrolovat", es: "Comprobar", de: "Jetzt prüfen", fr: "Vérifier", tr: "Şimdi denetle", tw: "立即檢查", ko: "지금 확인", uk: "Перевірити", pl: "Sprawdź teraz");
                        let r = RECT { left: (r.right - p(32) - text_width(mem, a.fonts[0], s)).max(r.left), ..r };
                        glass::field(g, r, t, rd(diameter::CONTROL), lit);
                        ink.body(type_scale::COMPACT, s, r, if wu.busy.is_some() { t.dim } else { t.fg }, DT_CENTER);
                    }
                    Part::Tile(k) => {
                        let page = TILES[k];
                        glass::fill_rounded_on(g, r, t.fg, 0.06 * lit, rd(8));
                        let (sub, ok) = match page {
                            SECURITY_PAGE if t.themed && snap.secure.is_none() => (Some(t!("Неизвестно", "Unknown", ar: "غير معروف", ja: "不明", pt: "Desconhecido", zh: "未知", cs: "Neznámé", es: "Desconocido", de: "Unbekannt", fr: "Inconnu", tr: "Bilinmiyor", tw: "未知", ko: "알 수 없음", uk: "Невідомо", pl: "Nieznane").into()), None),
                            SECURITY_PAGE => (snap.secure.map(|ok| if ok { t!("Система защищена", "System protected", ar: "النظام محمي", ja: "システムは保護されています", pt: "Sistema protegido", zh: "系统受保护", cs: "Systém je chráněn", es: "Sistema protegido", de: "System geschützt", fr: "Système protégé", tr: "Sistem korunuyor", tw: "系統受保護", ko: "시스템이 보호됨", uk: "Систему захищено", pl: "System chroniony") } else { t!("Требует внимания", "Needs attention", ar: "يحتاج إلى انتباه", ja: "確認が必要です", pt: "Requer atenção", zh: "需要注意", cs: "Vyžaduje pozornost", es: "Requiere atención", de: "Aktion erforderlich", fr: "Attention requise", tr: "Dikkat gerekiyor", tw: "需要注意", ko: "주의 필요", uk: "Потребує уваги", pl: "Wymaga uwagi") }.to_string()), snap.secure),
                            SHORTCUTS_PAGE if snap.shortcuts > 0 => (Some(tf!("Активно: {}", "{} active", ar: "{} نشط", ja: "有効: {}", pt: "{} ativos", zh: "已启用 {} 个", cs: "Aktivních: {}", es: "{} activos", de: "{} aktiv", fr: "{} actifs", tr: "{} etkin", tw: "已啟用 {} 個", ko: "{}개 사용 중", uk: "Активних: {}", pl: "Aktywne: {}", snap.shortcuts)), None),
                            _ => (None, None),
                        };
                        let color = match ok {
                            Some(true) => sidebar::good(t),
                            Some(false) => sidebar::warn(t),
                            None => icon,
                        };
                        let glyph = match (t.themed, ok) {
                            (true, Some(true)) => "\u{E73E}",
                            (true, Some(false)) => "\u{E7BA}",
                            _ => ICONS[page].0,
                        };
                        ink.icon(glyph_size::TILE, glyph, RECT { right: r.left + p(38), ..r }, color, DT_CENTER);
                        let mut tr = RECT { left: r.left + p(40), right: r.right - p(space::SMALL), ..r };
                        if page == SHORTCUTS_PAGE {
                            let slot = RECT { left: tr.right - p(space::GROUP), ..tr };
                            ink.icon(glyph_size::ACTION, tokens::nav::EXTERNAL, slot, t.dim, DT_CENTER);
                            tr.right = slot.left - p(space::SMALL);
                        }
                        if let Some(sub) = sub {
                            ink.body(type_scale::COMPACT, &a.pages[page].title, RECT { top: r.top + p(6), bottom: r.top + p(26), ..tr }, t.fg, DT_LEFT);
                            let sr = RECT { top: r.top + p(24), bottom: r.top + p(42), ..tr };
                            if t.themed && ok.is_some() {
                                ink.bold(type_scale::CAPTION, &sub, sr, color, DT_LEFT);
                            } else {
                                ink.body(type_scale::CAPTION, &sub, sr, t.dim, DT_LEFT);
                            }
                        } else {
                            let title = &a.pages[page].title;
                            let wraps = text_width(mem, a.fonts[0], title) > tr.right - tr.left;
                            ink.body(type_scale::COMPACT, title, if wraps { RECT { top: tr.top + p(6), ..tr } } else { tr }, t.fg, if wraps { DT_LEFT | DT_WORDBREAK } else { DT_LEFT });
                        }
                    }
                    Part::DismissNew => {
                        let s = whats_new::dismiss_label();
                        let btn = RECT { left: (r.right - p(24) - text_width(mem, a.fonts[0], s)).max(r.left), ..r };
                        glass::field(g, btn, t, rd(14), lit);
                        ink.body(type_scale::HELPER, s, btn, if lit > 0.0 { t.fg } else { t.dim }, DT_CENTER);
                    }
                    Part::NewItem(k) => {
                        if let Some(entry) = whats_new::active_entry(k) {
                            glass::fill_rounded_on(g, r, t.fg, 0.06 * lit, rd(8));
                            ink.icon(glyph_size::BUTTON, ICONS[entry.page].0, RECT { right: r.left + p(control::ICON_SLOT), ..r }, icon, DT_CENTER);
                            let chip = whats_new::new_chip_label();
                            let cw_chip = (text_width(mem, a.fonts[3], chip) + p(14)).min(p(72));
                            let chip_r = RECT { left: r.right - p(24) - cw_chip, top: r.top + p(9), right: r.right - p(24), bottom: r.bottom - p(9) };
                            let title_r = RECT { left: r.left + p(36), right: (chip_r.left - p(8)).max(r.left + p(36)), ..r };
                            ink.body(type_scale::DETAIL, whats_new::entry_title(entry.target), title_r, t.fg, DT_LEFT);
                            if chip_r.left > r.left + p(52) {
                                glass::fill_rounded_on(g, chip_r, t.accent, if t.light { 0.16 } else { 0.24 }, rd(diameter::CONTROL));
                                ink.bold(type_scale::BADGE, chip, chip_r, t.accent, DT_CENTER);
                            }
                            ink.icon(glyph_size::SMALL, "\u{E76C}", RECT { right: r.right - p(10), ..r }, mix(t.dim, t.accent, lit), DT_RIGHT);
                        }
                    }
                }
            }
            if let Some(c) = lay.new_card.as_ref().map(on).filter(visible) {
                let dw = p(128).min((c.right - c.left - p(2 * PAD)) / 3).max(p(48));
                let hr = RECT { left: c.left + p(PAD), top: c.top + p(8), right: c.right - p(PAD) - dw, bottom: c.top + p(36) };
                ink.icon(glyph_size::BUTTON, "\u{E734}", RECT { right: hr.left + p(18), ..hr }, t.accent, DT_LEFT);
                ink.bold(type_scale::BODY, &whats_new::card_title(), RECT { left: hr.left + p(24), ..hr }, t.fg, DT_LEFT);
            }
            if let Some(c) = lay.cards.last().map(on).filter(visible) {
                ink.bold(type_scale::BODY, t!("Безопасность и настройки", "Security & settings", ar: "الأمان والإعدادات", ja: "セキュリティと設定", pt: "Segurança e ajustes", zh: "安全与设置", cs: "Zabezpečení a nastavení", es: "Seguridad y ajustes", de: "Sicherheit und Einstellungen", fr: "Sécurité et réglages", tr: "Güvenlik ve ayarlar", tw: "安全性與設定", ko: "보안 및 설정", uk: "Безпека та налаштування", pl: "Zabezpieczenia i ustawienia"), RECT { left: c.left + p(PAD), top: c.top + p(8), right: c.right - p(PAD), bottom: c.top + p(36) }, t.fg, DT_LEFT);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_rate_and_night_light_have_names_even_when_the_page_adds_hints() {
        let rows = [
            Row::Hint(Box::new(Row::Cycle("rate".into(), String::new, Op::Hz)), "hint".into()),
            Row::Hint(Box::new(Row::Cycle("light".into(), String::new, Op::Night)), "hint".into()),
        ];
        assert_eq!(control_label(&rows, &|r| matches!(r, Row::Cycle(_, _, Op::Hz))), "rate");
        assert_eq!(control_label(&rows, &|r| matches!(r, Row::Cycle(_, _, Op::Night))), "light");
    }

    #[test]
    fn disk_text_includes_drive_letter_and_used_of_total() {
        assert_eq!(disk_text('C', 190 << 30, 1862 << 30), format!("C: {}", drive_used_text("1672", "1862 GB")));
        assert_eq!(disk_text('D', 600 << 30, 500 << 30), format!("D: {}", drive_used_text("0", "500 GB")));
    }
}
