//! Map a registered extension to its visible command. Never infer identity from a translated name.
use super::{Group, detail::Facts, known};

const ONEDRIVE: &str = "{CB3D0F55-BC2C-4C1A-85ED-23ED75B5106B}";
const ACROBAT: &str = "{A6595CD1-BF77-430A-A452-18696685F7C7}";
const SYNC: &str = "{2A118EB5-5797-4F5E-8B3D-F4ECBA3C98E4}";

/// A known handler is more specific than a shared install directory or an uninstall icon.
pub(super) fn owner(id: &str) -> Option<&'static str> {
    Some(match id {
        ONEDRIVE => "Microsoft OneDrive",
        ACROBAT | "{D25B2CAB-8A9A-4517-A9B2-CB5F68A5A802}" => "Adobe Acrobat",
        SYNC => "Adobe Creative Cloud",
        "{0440049F-D1DC-4E46-B27B-98393D79486B}" | "{84D68575-E186-46AD-B0CB-BAEB45EE29C0}" => "Microsoft PowerToys",
        _ => return None,
    })
}

fn app(id: &str) -> Option<(&'static str, &'static str)> {
    Some(match id {
        ONEDRIVE => ("OneDrive", t!("Общий доступ, автономные файлы и очистка места", "Share, keep offline or free up space", ar: "مشاركة الملفات أو حفظها دون اتصال أو تحرير مساحة", ja: "共有、オフライン保存、空き容量の確保", pt: "Compartilhar, manter offline ou liberar espaço", zh: "共享、离线保留或释放空间", cs: "Sdílet, ponechat offline nebo uvolnit místo", es: "Compartir, mantener sin conexión o liberar espacio", de: "Teilen, offline behalten oder Speicherplatz freigeben", fr: "Partager, conserver hors connexion ou libérer de l’espace", tr: "Paylaş, çevrimdışı tut veya yer aç", tw: "共用、離線保留或釋放空間", ko: "공유, 오프라인 유지 또는 공간 확보", uk: "Спільний доступ, автономні файли та звільнення місця", pl: "Udostępnij, zachowaj offline lub zwolnij miejsce")),
        ACROBAT => ("Adobe Acrobat", t!("Преобразование, объединение и правка PDF", "Convert, combine and edit PDFs", ar: "تحويل ملفات PDF ودمجها وتحريرها", ja: "PDF の変換、結合、編集", pt: "Converter, combinar e editar PDFs", zh: "转换、合并和编辑 PDF", cs: "Převést, sloučit a upravit PDF", es: "Convertir, combinar y editar PDF", de: "PDFs konvertieren, kombinieren und bearbeiten", fr: "Convertir, fusionner et modifier des PDF", tr: "PDF dönüştürme, birleştirme ve düzenleme", tw: "轉換、合併和編輯 PDF", ko: "PDF 변환, 결합 및 편집", uk: "Перетворення, об’єднання й редагування PDF", pl: "Konwertuj, łącz i edytuj pliki PDF")),
        SYNC => ("Adobe Creative Cloud", t!("Синхронизация и общий доступ к файлам", "Sync and share files", ar: "مزامنة الملفات ومشاركتها", ja: "ファイルの同期と共有", pt: "Sincronizar e compartilhar arquivos", zh: "同步和共享文件", cs: "Synchronizovat a sdílet soubory", es: "Sincronizar y compartir archivos", de: "Dateien synchronisieren und teilen", fr: "Synchroniser et partager des fichiers", tr: "Dosyaları eşitle ve paylaş", tw: "同步及共用檔案", ko: "파일 동기화 및 공유", uk: "Синхронізація файлів і спільний доступ", pl: "Synchronizuj i udostępniaj pliki")),
        "{B41DB860-64E4-11D2-9906-E49FADC173CA}" => ("WinRAR (64-bit)", ""),
        "{B41DB860-8EE4-11D2-9906-E49FADC173CA}" => ("WinRAR (32-bit)", ""),
        "{0440049F-D1DC-4E46-B27B-98393D79486B}" => ("PowerToys · PowerRename", ""),
        "{84D68575-E186-46AD-B0CB-BAEB45EE29C0}" => ("PowerToys · File Locksmith", ""),
        "{3D1975AF-48C6-4F8E-A182-BE0E08FA86A9}" => (t!("Панель управления NVIDIA", "NVIDIA Control Panel", zh: "NVIDIA 控制面板"), ""),
        _ => return None,
    })
}

fn windows(id: &str) -> Option<&'static str> {
    Some(match id {
        "{F3D06E7C-1E45-4A26-847E-F9FCDEE59BE0}" => t!("Копировать как путь", "Copy as path", ar: "نسخ كمسار", ja: "パスのコピー", pt: "Copiar como caminho", zh: "复制文件地址", cs: "Kopírovat jako cestu", es: "Copiar como ruta de acceso", de: "Als Pfad kopieren", fr: "Copier en tant que chemin d’accès", tr: "Yol olarak kopyala", tw: "複製為路徑", ko: "경로로 복사", uk: "Копіювати як шлях", pl: "Kopiuj jako ścieżkę"),
        "{E2BF9676-5F8F-435C-97EB-11607A5BEDF7}" => t!("Поделиться", "Share", ar: "مشاركة", ja: "共有", pt: "Compartilhar", zh: "共享", cs: "Sdílet", es: "Compartir", de: "Teilen", fr: "Partager", tr: "Paylaş", tw: "共用", ko: "공유", uk: "Поділитися", pl: "Udostępnij"),
        "{F81E9010-6EA4-11CE-A7FF-00AA003CA9F6}" => t!("Предоставить доступ к", "Give access to", zh: "授予访问权限"),
        "{09A47860-11B0-4DA5-AFA5-26D86198A780}" => t!("Проверить с помощью Microsoft Defender", "Scan with Microsoft Defender", ar: "فحص باستخدام Microsoft Defender", ja: "Microsoft Defender でスキャン", pt: "Verificar com Microsoft Defender", zh: "使用 Microsoft Defender 扫描", cs: "Prověřit v Microsoft Defenderu", es: "Analizar con Microsoft Defender", de: "Mit Microsoft Defender überprüfen", fr: "Analyser avec Microsoft Defender", tr: "Microsoft Defender ile tara", tw: "使用 Microsoft Defender 掃描", ko: "Microsoft Defender로 검사", uk: "Перевірити за допомогою Microsoft Defender", pl: "Skanuj za pomocą Microsoft Defender"),
        "{D969A300-E7FF-11D0-A93B-00A0C90F2719}" => t!("Создать", "New", ar: "جديد", ja: "新規作成", pt: "Novo", zh: "新建", cs: "Nový", es: "Nuevo", de: "Neu", fr: "Nouveau", tr: "Yeni", tw: "新增", ko: "새로 만들기", uk: "Створити", pl: "Nowy"),
        "{3DAD6C5D-2167-4CAE-9914-F99E41C12CFA}" => t!("Добавить в библиотеку", "Include in library", ar: "تضمين في المكتبة", ja: "ライブラリに追加", pt: "Incluir na biblioteca", zh: "包含到库中", cs: "Zahrnout do knihovny", es: "Incluir en biblioteca", de: "In Bibliothek aufnehmen", fr: "Inclure dans la bibliothèque", tr: "Kitaplığa ekle", tw: "包含到媒體櫃", ko: "라이브러리에 포함", uk: "Додати до бібліотеки", pl: "Uwzględnij w bibliotece"),
        "{09799AFB-AD67-11D1-ABCD-00C04FC30936}" => t!("Открыть с помощью", "Open with", zh: "打开方式"),
        "{A470F8CF-A1E8-4F65-8335-227475AA5C46}" => t!("Зашифровать или расшифровать", "Encrypt or decrypt", zh: "加密或解密"),
        "{7BA4C740-9E81-11CF-99D3-00AA004AE837}" => t!("Отправить", "Send to", zh: "发送到"),
        "{E61BF828-5E63-4287-BEF1-60B1A4FDE0E3}" => t!("Рабочие папки", "Work Folders", zh: "工作文件夹"),
        "{596AB062-B4D2-4215-9F74-E9109B0A8153}" => t!("Восстановить прежние версии", "Restore previous versions", zh: "还原以前的版本"),
        "{470C0EBD-5D73-4D58-9CED-E91E22E23282}" => t!("Закрепить на начальном экране", "Pin to Start", zh: "固定到开始"),
        "{A2A9545D-A0C2-42B4-9708-A0B2BADD77C8}" => t!("Закрепить в меню «Пуск» (старое)", "Pin to Start (legacy)", zh: "固定到开始菜单（旧版）"),
        "{90AA3A4E-1CBA-4233-B8BB-535773D48449}" => t!("Закрепить на панели задач", "Pin to taskbar", zh: "固定到任务栏"),
        "{D6791A63-E7E2-4FEE-BF52-5DED8E86E9B8}" => t!("Переносные устройства", "Portable devices", zh: "便携设备"),
        "{FBEB8A05-BEEE-4442-804E-409D6C4515E9}" => t!("Записать на диск", "Burn to disc", zh: "刻录到光盘"),
        _ => return None,
    })
}

pub(super) fn present(f: &Facts) -> (Option<Group>, String, String) {
    if let Some((name, hint)) = app(&f.clsid) { return (None, name.into(), hint.into()); }
    if let Some(name) = windows(&f.clsid) { return (Some(Group::Windows), name.into(), String::new()); }
    let feature = known::describe(&f.clsid);
    let group = if known::windows(&f.clsid) { Some(Group::Windows) }
        else if feature.is_some() || !f.program.is_empty() { None } else { Some(Group::Other) };
    let hint = feature.and_then(|s| s.split_once([':', '：'])).map_or("", |(_, action)| action.trim());
    let hint = if hint.eq_ignore_ascii_case(&f.name) || hint.len() > 84 { "" } else { hint };
    (group, f.name.clone(), hint.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_owner_overrides_an_unrelated_install_directory() {
        assert_eq!(owner(ONEDRIVE), Some("Microsoft OneDrive"));
        let f = Facts { clsid: ONEDRIVE.into(), program: "Photos".into(), ..Facts::default() };
        let (group, title, hint) = present(&f);
        assert_eq!((group, title.as_str()), (None, "OneDrive"));
        assert!(!hint.is_empty() && !hint.contains("Photos") && !hint.contains("OneDrive"));
        let adobe = Facts { clsid: ACROBAT.into(), program: "Adobe Acrobat".into(), ..Facts::default() };
        assert!(!present(&adobe).2.contains("Adobe"));
    }

    #[test]
    fn windows_commands_and_unidentified_handlers_are_separate() {
        let f = Facts { clsid: "{F3D06E7C-1E45-4A26-847E-F9FCDEE59BE0}".into(), name: "CopyAsPathMenu".into(), ..Facts::default() };
        assert_eq!(present(&f).0, Some(Group::Windows));
        assert_ne!(present(&f).1, f.name);
        let unknown = Facts { name: "Custom".into(), ..Facts::default() };
        assert_eq!(present(&unknown), (Some(Group::Other), "Custom".into(), String::new()));
    }
}
