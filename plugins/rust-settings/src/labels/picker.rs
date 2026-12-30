//! Dropdown picker choices, selection handling, popup geometry, and hit-testing.

use super::{night_labels, orient_names, topo_name};
use crate::*;

/// Rows whose value is picked from a list (the others act on a click). Screen modes need a second screen.
pub(crate) fn listed(op: Op) -> bool {
    if let Op::Appearance(setting) = op { return setting.listed(); }
    matches!(op, Op::Res | Op::Hz | Op::Orient | Op::Scale | Op::Monitor | Op::Plan | Op::PowerMode | Op::Screen | Op::Sleep | Op::Lid { .. } | Op::SaverAt | Op::OutDev | Op::InDev | Op::AppOut(_) | Op::Night | Op::UiLang | Op::CaelestiaMode | Op::Look(_) | Op::BarOpt(_) | Op::PictureScreen | Op::PictureFit | Op::LiveScreen | Op::DnsAdapter | Op::DnsPreset | Op::IpMode)
        || (matches!(op, Op::Topology) && display::connected() > 1)
}

#[test]
fn combo_menu_stays_aligned_and_inside_the_window() {
    for dpi in [96, 106, 120, 144, 168, 192] {
        let p = |x| x * dpi / 96;
        for w in [680, 1010] {
            let (left, right) = col(p(w), dpi);
            for y in [100, 370] {
                let at = combo_rect(RECT { left, right, top: p(y), bottom: p(y + ROW_H) }, dpi);
                let mut a = App { dpi, ..App::default() };
                a.pick = Some(Pick { keyboard: false, op: Op::OutDev, row: 1, at, items: vec!["Speakers".into(), "Headphones".into()],
                    cur: None, hover: None, top: 0, visible: 2, t0: std::time::Instant::now() });
                let (r, n, down) = pick_geom(&a, p(w), p(440)).unwrap();
                assert_eq!((r.left, r.right, n, down), (at.left, at.right, 2, y == 100));
                assert!(r.top > 0 && r.bottom < p(440));
                let hit = |offset| pick_item(&a, p(w), p(440), r.left + p(control::TEXT_PAD), r.top + offset);
                let edge = |i| p(popup::PAD + i * PICK_ROW);
                assert_eq!(hit(edge(0) - 1), None);
                assert_eq!(hit(edge(1) - 1), Some(0));
                assert_eq!(hit(edge(1)), Some(1));
                assert_eq!(hit(edge(2) - 1), Some(1));
                assert_eq!(hit(edge(2)), None);
            }
        }
    }
}

/// The values a list offers and the index of the current one. None when there is nothing to choose.
pub(crate) fn choices(op: Op) -> Option<(Vec<String>, Option<usize>)> {
    let list = match op {
        Op::UiLang => (LANGS.iter().map(|l| l.name().to_string()).collect(), LANGS.iter().position(|l| *l == lang!())),
        Op::Look(id) => look::choices(id),
        Op::CaelestiaMode => look::caelestia::choices(),
        Op::Appearance(setting) => return setting.choices(),
        Op::BarOpt(id) => topbar_opts::choices(id),
        Op::PictureScreen => backdrop::choices(),
        Op::PictureFit => backdrop::fit_choices(),
        Op::LiveScreen => live::screen_choices(),
        Op::Res => {
            let (modes, c) = (display::modes(), display::current()?);
            let r = display::resolutions(&modes);
            (r.iter().map(|(w, h)| format!("{w} x {h}")).collect(), r.iter().position(|&x| x == (c.w, c.h)))
        }
        Op::Hz => {
            let (modes, c) = (display::modes(), display::current()?);
            let r = display::rates_at(&modes, c);
            (r.iter().map(|h| format!("{h} Hz")).collect(), r.iter().position(|&h| h == c.hz))
        }
        Op::Orient => (orient_names().iter().map(|s| s.to_string()).collect(), display::orientation().map(|o| o as usize)),
        Op::Scale => {
            let (v, i) = display::scales()?;
            (v.iter().map(|p| format!("{p}%")).collect(), Some(i))
        }
        Op::Monitor => (display::monitor_names(), Some(display::selected_index())),
        Op::Topology if display::connected() > 1 => {
            let cur = display::topology();
            (display::Topo::ALL.iter().map(|&t| topo_name(t).to_string()).collect(), display::Topo::ALL.iter().position(|&t| Some(t) == cur))
        }
        Op::OutDev | Op::InDev => {
            let d = audio::devices(matches!(op, Op::InDev));
            (d.iter().map(|d| d.name.clone()).collect(), d.iter().position(|d| d.default))
        }
        Op::AppOut(pid) => audio::app_out::choices(pid),
        Op::Night => (night_labels(), ext::NIGHT_STEPS.iter().position(|&k| k == ext::night_kelvin())),
        Op::Plan => power::plans(),
        Op::PowerMode => power_mode::choices(),
        Op::Lid { battery, actions } => actions.choices(battery),
        Op::SaverAt => power::saver_levels(),
        Op::Screen => power::timeouts(power::Timeout::Screen),
        Op::Sleep => power::timeouts(power::Timeout::Sleep),
        Op::DnsAdapter => net::dns::adapter_choices()?,
        Op::DnsPreset => net::dns::preset_choices()?,
        Op::IpMode => net::ip::mode_choices()?,
        _ => return None,
    };
    (!list.0.is_empty()).then_some(list)
}

/// Applies entry `i` of `choices(op)`. Display modes are temporary until confirmed (the 15 s countdown in the bottom bar).
pub(crate) unsafe fn choose(hwnd: HWND, op: Op, i: usize) {
    if let Op::Appearance(setting) = op { return setting.apply(Some(i)); }
    let confirm = || unsafe {
        APP.with_borrow_mut(|a| a.pending = CONFIRM_SECS);
        SetTimer(hwnd, 1, 1000, None);
    };
    let (modes, cur) = (display::modes(), display::current());
    match (op, cur) {
        (Op::Res, Some(c)) => {
            if let Some(&(w, h)) = display::resolutions(&modes).get(i) {
                let m = display::with_res(&modes, c, w, h);
                if m != c && display::apply(m, false) {
                    confirm();
                }
            }
        }
        (Op::Hz, Some(c)) => {
            if let Some(&hz) = display::rates_at(&modes, c).get(i) {
                if hz != c.hz && display::apply(display::Mode { hz, ..c }, false) {
                    confirm();
                }
            }
        }
        (Op::Orient, _) if display::orientation() != Some(i as u32) && display::set_orientation(i as u32, false) => confirm(),
        (Op::Scale, _) => {
            if display::set_scale_index(i) {
                confirm();
            }
        }
        // not during the countdown: keep / revert act on the selected display
        (Op::Monitor, _) => if APP.with_borrow(|a| a.pending == 0) {
            display::select_monitor(i);
            bright::refresh(ping);
        },
        (Op::Look(id), _) => look::choose(id, i),
        (Op::CaelestiaMode, _) => look::caelestia::choose(i),
        (Op::BarOpt(id), _) => topbar_opts::choose(id, i),
        (Op::PictureScreen, _) => backdrop::pick(i),
        (Op::PictureFit, _) if !backdrop::pick_fit(i) => note(t!("Не удалось изменить положение обоев.", "Could not change the wallpaper fit.", ar: "تعذّر تغيير ملاءمة الخلفية.", ja: "壁紙の調整方法を変更できませんでした。", pt: "Não foi possível alterar o ajuste do papel de parede.", zh: "无法更改壁纸契合度。", cs: "Přizpůsobení tapety se nepodařilo změnit.", es: "No se pudo cambiar el ajuste del fondo de pantalla.", de: "Die Anpassung des Hintergrundbilds konnte nicht geändert werden.", fr: "Impossible de modifier l’ajustement du fond d’écran.", tr: "Duvar kâğıdı uyumu değiştirilemedi.", tw: "無法變更桌布顯示方式。", ko: "배경 화면 맞춤 방식을 변경할 수 없습니다.", uk: "Не вдалося змінити розміщення шпалер.", pl: "Nie udało się zmienić dopasowania tapety.").into()),
        (Op::LiveScreen, _) => live::pick_screen(i),
        (Op::UiLang, _) => {
            if let Some(&l) = LANGS.get(i) {
                if l != lang!() {
                    let written = winrust_common::set_lang(l);
                    // the titles and rows of this window are read again right away; the other programs follow the broadcast
                    let p = pages(); // outside the borrow, as in refresh_page
                    APP.with_borrow_mut(|a| a.pages = p);
                    unsafe { refresh_page(hwnd) };
                    note(if written {
                        t!(
                            "Язык изменён во всех программах WinRust.",
                            "Language changed in every WinRust program.", ar: "تغيّرت اللغة في جميع برامج WinRust.",
                            ja: "すべての WinRust プログラムの言語を変更しました。",
                            pt: "Idioma alterado em todos os programas da WinRust.",
                            zh: "所有 WinRust 程序的语言都已切换。", es: "Idioma cambiado en todos los programas de WinRust.", de: "Die Sprache wurde in allen WinRust-Programmen geändert.", fr: "La langue a été changée dans tous les programmes WinRust.", tr: "Dil bütün WinRust programlarında değiştirildi.", tw: "所有 WinRust 程式的語言均已切換。", ko: "모든 WinRust 프로그램의 언어가 변경되었습니다.", uk: "Мову змінено в усіх програмах WinRust.", pl: "Zmieniono język we wszystkich programach WinRust."
                        )
                    } else {
                        t!(
                            "Язык переключён только в этом окне: %ProgramData%\\WinRust\\lang.txt защищён от записи. Запустите установщик от имени администратора, чтобы он применился везде.",
                            "Only this window switched: %ProgramData%\\WinRust\\lang.txt could not be written. Run the installer as administrator to apply the language everywhere.", ar: "تبدّلت هذه النافذة فقط: تعذّرت الكتابة في %ProgramData%\\WinRust\\lang.txt. شغّل المثبّت كمسؤول لتطبيق اللغة في كل مكان.",
                            ja: "このウィンドウだけが切り替わりました: %ProgramData%\\WinRust\\lang.txt に書き込めません。すべてに反映するにはインストーラーを管理者として実行してください。",
                            pt: "Somente esta janela mudou: não foi possível gravar %ProgramData%\\WinRust\\lang.txt. Execute o instalador como administrador para aplicar o idioma em todos.",
                            zh: "只有这个窗口切换了：无法写入 %ProgramData%\\WinRust\\lang.txt。请以管理员身份运行安装程序，才能让所有程序都生效。", es: "Solo cambió esta ventana: no se pudo escribir %ProgramData%\\WinRust\\lang.txt. Ejecuta el instalador como administrador para aplicar el idioma en todas.", de: "Nur dieses Fenster wurde umgestellt: %ProgramData%\\WinRust\\lang.txt konnte nicht geschrieben werden. Führen Sie das Setup als Administrator aus, um die Sprache überall zu übernehmen.", fr: "La langue n’a changé que dans cette fenêtre : impossible d’écrire %ProgramData%\\WinRust\\lang.txt. Relancez l’installeur en tant qu’administrateur pour appliquer la langue partout.", tr: "Yalnızca bu pencerenin dili değişti: %ProgramData%\\WinRust\\lang.txt yazılamadı. Her yerde uygulamak için kurucuyu yönetici olarak açın.", tw: "僅切換此視窗：無法寫入 %ProgramData%\\WinRust\\lang.txt。請以系統管理員身分執行安裝程式，以套用至所有程式。", ko: "이 창에만 언어가 적용되었습니다. %ProgramData%\\WinRust\\lang.txt에 쓸 수 없습니다. 모든 프로그램에 적용하려면 설치 프로그램을 관리자 권한으로 실행하세요.", uk: "Мову перемкнуто лише в цьому вікні: %ProgramData%\\WinRust\\lang.txt захищено від запису. Запустіть інсталятор від імені адміністратора, щоб вона застосувалася скрізь.", pl: "Zmieniono język tylko w tym oknie: nie udało się zapisać %ProgramData%\\WinRust\\lang.txt. Uruchom instalator jako administrator, aby zmienić język wszędzie."
                        )
                    }.to_string());
                }
            }
        }
        (Op::Topology, _) => {
            if display::Topo::ALL.get(i).is_some_and(|&t| display::set_topology_to(t)) {
                confirm();
            }
        }
        (Op::OutDev | Op::InDev, _) => {
            if let Some(d) = audio::devices(matches!(op, Op::InDev)).get(i) {
                audio::set_default(&d.id);
            }
        }
        (Op::AppOut(pid), _) if !audio::app_out::choose(pid, i) => note(t!("Не удалось сменить устройство вывода программы.", "Could not change the app's output device.", ja: "アプリの出力デバイスを変更できませんでした。", pt: "Não foi possível mudar o dispositivo de saída do app.", zh: "无法更改该应用的输出设备。", es: "No se pudo cambiar el dispositivo de salida de la aplicación.", de: "Das Ausgabegerät der App konnte nicht geändert werden.", fr: "Impossible de changer le périphérique de sortie de l’application.", tr: "Uygulamanın çıkış aygıtı değiştirilemedi.", tw: "無法變更該應用程式的輸出裝置。", ko: "앱의 출력 장치를 변경할 수 없습니다.", uk: "Не вдалося змінити пристрій виводу програми.", ar: "تعذّر تغيير جهاز إخراج التطبيق.", pl: "Nie udało się zmienić urządzenia wyjściowego aplikacji.").to_string()),
        (Op::Night, _) => ext::set_night(ext::NIGHT_STEPS.get(i).copied().unwrap_or(0)),
        (Op::Plan, _) => {
            power::set_plan(i);
            unsafe { refresh_page(hwnd) }; // the plan decides whether a power mode can be chosen
        }
        (Op::PowerMode, _) if !power_mode::choose(i) => note(t!("Не удалось изменить режим питания.", "Could not change the power mode.", ar: "تعذّر تغيير وضع الطاقة.", ja: "電源モードを変更できませんでした。", pt: "Não foi possível alterar o modo de energia.", zh: "无法更改电源模式。", cs: "Režim napájení se nepodařilo změnit.", es: "No se pudo cambiar el modo de energía.", de: "Der Energiemodus konnte nicht geändert werden.", fr: "Impossible de changer le mode d’alimentation.", tr: "Güç modu değiştirilemedi.", tw: "無法變更電源模式。", ko: "전원 모드를 변경할 수 없습니다.", uk: "Не вдалося змінити режим живлення.", pl: "Nie udało się zmienić trybu zasilania.").into()),
        (Op::Lid { battery, actions }, _) if !actions.apply(battery, i) => note(t!("Не удалось изменить действие при закрытии крышки.", "Could not apply the lid close action.", ar: "تعذّر تطبيق إجراء إغلاق الغطاء.", ja: "カバーを閉じたときの動作を適用できませんでした。", pt: "Não foi possível aplicar a ação ao fechar a tampa.", cs: "Akci při zavření víka se nepodařilo použít.", es: "No se pudo aplicar la acción al cerrar la tapa.", de: "Die Aktion beim Zuklappen konnte nicht angewendet werden.", tr: "Kapak kapatma eylemi uygulanamadı.", tw: "無法套用闔上蓋子時的動作。", ko: "덮개를 닫을 때의 동작을 적용할 수 없습니다.", zh: "无法应用合上盖子时的操作。", fr: "Impossible d’appliquer l’action à la fermeture du capot.", uk: "Не вдалося змінити дію під час закриття кришки.", pl: "Nie udało się zastosować działania po zamknięciu pokrywy.").into()),
        (Op::SaverAt, _) if !power::set_saver_at(i) => note(t!("Не удалось изменить порог экономии энергии.", "Could not change the energy saver level.", ar: "تعذّر تغيير مستوى موفّر الطاقة.", ja: "省エネをオンにするバッテリー残量を変更できませんでした。", pt: "Não foi possível alterar o nível da economia de energia.", cs: "Úroveň pro spořič energie se nepodařilo změnit.", es: "No se pudo cambiar el nivel del modo ahorro.", de: "Der Akkustand für den Energiesparmodus konnte nicht geändert werden.", tr: "Enerji tasarrufu düzeyi değiştirilemedi.", tw: "無法變更省電模式的電量門檻。", ko: "에너지 절약 모드의 배터리 수준을 변경할 수 없습니다.", zh: "无法更改节能模式的电量阈值。", fr: "Impossible de modifier le seuil de l’économiseur d’énergie.", uk: "Не вдалося змінити рівень для енергозбереження.", pl: "Nie udało się zmienić poziomu oszczędzania energii.").into()),
        (Op::Screen, _) => power::set_timeout(power::Timeout::Screen, i),
        (Op::Sleep, _) => power::set_timeout(power::Timeout::Sleep, i),
        (Op::DnsAdapter, _) => {
            net::dns::select_adapter(i);
            unsafe { refresh_page(hwnd) };
        }
        (Op::DnsPreset, _) => unsafe { net::dns::choose_preset(hwnd, i) },
        (Op::IpMode, _) => unsafe { net::ip::choose_mode(hwnd, i) },
        _ => {}
    }
}

/// Limit the viewport to whole rows so a long menu never covers its trigger.
fn visible_rows(at: RECT, height: i32, dpi: i32, total: usize) -> usize {
    let p = |v| v * dpi / 96;
    let room = at.top.max(height - at.bottom) - p(popup::GAP) - p(popup::VIEW_MARGIN);
    (1..=total.min(PICK_MAX)).rev().find(|&n| p(2 * popup::PAD + PICK_ROW * n as i32) <= room).unwrap_or(1)
}

pub(crate) unsafe fn open_pick(hwnd: HWND, op: Op, row: usize, at: RECT) {
    let Some((items, cur)) = choices(op) else { return };
    let (dpi, font) = APP.with_borrow(|a| (a.dpi, a.fonts[0]));
    if items.is_empty() { return; }
    let mut bounds = RECT::default();
    unsafe { GetClientRect(hwnd, &mut bounds) };
    let visible = visible_rows(at, bounds.bottom, dpi, items.len());
    let top = cur.unwrap_or(0).saturating_sub(visible / 2).min(items.len().saturating_sub(visible));
    let mut at = at;
    // Measure once on open. Long device names may widen the menu to the left.
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if !dc.is_null() {
            let width = items.iter().map(|s| text_width(dc, font, s)).max().unwrap_or(0) + popup::EXTRA_W * dpi / 96;
            at.left = at.left.min(at.right - width);
            DeleteDC(dc);
        }
    }
    APP.with_borrow_mut(|a| a.pick = Some(Pick { keyboard: a.keyed == Some(row), op, row, at, items, cur, hover: cur, top, visible, t0: std::time::Instant::now() }));
    unsafe { SetFocus(hwnd) }; // its keys go to the list, not to a search field
    if winrust_common::motion::enabled() {
        unsafe { SetTimer(hwnd, 4, frame::frame_interval_ms(frame::display_refresh_hz(hwnd)), None) };
    }
}

/// Where the open list sits (device px), how many items show, and whether it opens downward from its row.
pub(crate) fn pick_geom(a: &App, cw: i32, ch: i32) -> Option<(RECT, usize, bool)> {
    let pk = a.pick.as_ref()?;
    let p = |v: i32| v * a.dpi / 96;
    let n = pk.visible;
    let at = pk.at;
    let (w, h) = ((at.right - at.left).clamp(p(popup::MIN_W).min(cw), p(popup::MAX_W).min(cw)), p(2 * popup::PAD + PICK_ROW * n as i32));
    let left = (at.right - w).clamp(0, cw - w);
    let down = at.bottom + h + p(popup::GAP) + p(popup::VIEW_MARGIN) <= ch || at.top - h - p(popup::GAP) < p(popup::VIEW_MARGIN);
    let top = (if down { at.bottom + p(popup::GAP) } else { at.top - h - p(popup::GAP) }).clamp(p(popup::PAD), (ch - h - p(popup::PAD)).max(p(popup::PAD)));
    Some((RECT { left, top, right: left + w, bottom: top + h }, n, down))
}

/// The list item under (x, y), as an index into its items.
pub(crate) fn pick_item(a: &App, cw: i32, ch: i32, x: i32, y: i32) -> Option<usize> {
    let (r, n, _) = pick_geom(a, cw, ch)?;
    if x < r.left || x >= r.right { return None; }
    let first = a.pick.as_ref()?.top;
    let edge = |i| r.top + popup::item_edge(i, a.dpi);
    (0..n).find(|&i| (edge(i)..edge(i + 1)).contains(&y)).map(|i| first + i)
}

#[test]
fn long_menus_fit_beside_their_trigger_at_minimum_height() {
    for dpi in [96, 106, 120, 144, 168, 192] {
        let p = |v| v * dpi / 96;
        for y in (HEAD..=440 - FIELD_H).step_by(3) {
            let at = RECT { left: p(400), right: p(610), top: p(y), bottom: p(y + FIELD_H) };
            let visible = visible_rows(at, p(440), dpi, 30);
            let pk = Pick { keyboard: false, op: Op::UiLang, row: 0, at, items: vec![String::new(); 30],
                cur: None, hover: None, top: 30 - visible, visible, t0: std::time::Instant::now() };
            let a = App { dpi, pick: Some(pk), ..App::default() };
            let (r, n, _) = pick_geom(&a, p(680), p(440)).unwrap();
            assert!(r.bottom + p(popup::GAP) <= at.top || r.top >= at.bottom + p(popup::GAP));
            assert!(r.top >= 0 && r.bottom <= p(440) && n <= PICK_MAX);
            assert_eq!(pick_item(&a, p(680), p(440), r.left + p(20), r.top + popup::item_edge(n, dpi) - 1), Some(29));
        }
    }
}
