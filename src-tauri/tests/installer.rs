//! Kiểm tĩnh bộ cài Windows (P-C29). Chế độ im lặng không hiện ô xóa dữ liệu, nên chạy thử bộ cài không bắt được
//! mẫu gốc của Tauri; các ca ở đây bắt.

use std::collections::BTreeSet;

use serde_json::Value;

const TEMPLATE: &str = include_str!("../windows/installer.nsi");
const VIETNAMESE: &str = include_str!("../windows/Vietnamese.nsh");
const ENGLISH: &str = include_str!("../windows/English.nsh");
const CONFIG: &str = include_str!("../tauri.conf.json");

fn code_lines(source: &str) -> Vec<String> {
    source
        .replace("\r\n", "\n")
        .replace("\\\n", " ")
        .lines()
        .map(|line| line.trim().to_lowercase())
        .filter(|line| !line.is_empty() && !line.starts_with([';', '#']))
        .collect()
}

/// Thân của một `Section` hay `Function`; trống khi không có.
fn block(lines: &[String], header: &str, end: &str) -> Vec<String> {
    lines
        .iter()
        .skip_while(|line| *line != header)
        .take_while(|line| *line != end)
        .cloned()
        .collect()
}

fn position(lines: &[String], prefix: &str) -> Option<usize> {
    lines.iter().position(|line| line.starts_with(prefix))
}

/// Lỗi làm mất bản thảo hoặc tắt ngang app; rỗng là đạt.
fn findings(source: &str) -> BTreeSet<&'static str> {
    let lines = code_lines(source);
    let mut found = BTreeSet::new();
    for line in &lines {
        let words: Vec<_> = line.split_whitespace().collect();
        if line.contains("deleteappdata") {
            found.insert("delete data checkbox");
        }
        if words.first() == Some(&"rmdir") && words.contains(&"/r") {
            found.insert("recursive removal");
        }
        let removes = matches!(words.first(), Some(&("rmdir" | "delete")));
        if removes
            && ["appdata", "bundleid"]
                .iter()
                .any(|name| line.contains(name))
        {
            found.insert("data directory removal");
        }
        if ["checkifappisrunning", "killprocess", "taskkill"]
            .iter()
            .any(|name| line.contains(name))
        {
            found.insert("kills running app");
        }
    }

    let quit = "!insertmacro quitunattendedifappisrunning";
    for header in ["function .oninit", "function un.oninit"] {
        if position(&block(&lines, header, "functionend"), quit).is_none() {
            found.insert("unattended run does not quit first");
        }
    }
    let wait = "!insertmacro waituntilappisclosed";
    for (header, change) in [
        ("section install", "file "),
        ("section uninstall", "delete "),
    ] {
        let body = block(&lines, header, "sectionend");
        match (position(&body, wait), position(&body, change)) {
            (Some(check), Some(first_change)) if check < first_change => {}
            _ => {
                found.insert("changes files before checking app");
            }
        }
    }
    let early = block(&lines, "section earlychecks", "sectionend");
    let order = (
        position(&lines, "section earlychecks"),
        position(&lines, "section webview2"),
    );
    if position(&early, wait).is_none() || !matches!(order, (Some(a), Some(b)) if a < b) {
        found.insert("installs webview2 before checking app");
    }
    found
}

#[test]
fn keeps_data_and_running_app() {
    assert_eq!(findings(TEMPLATE), BTreeSet::new());
}

/// Các đoạn chép nguyên từ mẫu gốc tauri-cli-v2.11.5: mỗi đoạn lọt lại vào mẫu thì phải bị bắt.
#[test]
fn rejects_upstream_fragments() {
    for (fragment, finding) in [
        ("Var DeleteAppDataCheckbox", "delete data checkbox"),
        (
            "    RmDir /r \"$LOCALAPPDATA\\${BUNDLEID}\"",
            "recursive removal",
        ),
        ("RMDir \"$APPDATA\\${BUNDLEID}\"", "data directory removal"),
        (
            "!insertmacro CheckIfAppIsRunning \"${MAINBINARYNAME}.exe\" \"${PRODUCTNAME}\"",
            "kills running app",
        ),
    ] {
        let source = format!("{TEMPLATE}\n{fragment}\n");
        assert!(findings(&source).contains(finding), "{fragment}");
    }
    // `/REBOOTOK` của mẫu gốc chỉ gỡ thư mục rỗng, không phải xóa đệ quy.
    let source = format!("{TEMPLATE}\nRMDir /REBOOTOK \"$INSTDIR\\assets\"\n");
    assert_eq!(findings(&source), BTreeSet::new());
}

/// Sửa bộ cài mà quên bộ gỡ, hoặc ngược lại, đều bị bắt.
#[test]
fn rejects_each_missing_check() {
    for (macro_name, count) in [
        ("!insertmacro WaitUntilAppIsClosed", 3),
        ("!insertmacro QuitUnattendedIfAppIsRunning", 2),
    ] {
        let places: Vec<_> = TEMPLATE.match_indices(macro_name).collect();
        assert_eq!(places.len(), count, "{macro_name}");
        for (start, _) in places {
            let mut source = TEMPLATE.to_owned();
            source.replace_range(start..start + macro_name.len(), "");
            assert_ne!(
                findings(&source),
                BTreeSet::new(),
                "{macro_name} at {start}"
            );
        }
    }
}

/// Nghiệm thu P-F70, Phần 3 việc 7: trang xác nhận gỡ nói bản đang viết còn lại ở đâu.
#[test]
fn uninstall_page_says_where_the_writing_stays() {
    let lines = code_lines(TEMPLATE);
    let text = position(
        &lines,
        "!define mui_unconfirmpage_text_top \"$(uninstallkeepswork)\"",
    );
    let page = position(&lines, "!insertmacro mui_unpage_confirm");
    assert!(text.is_some() && text < page, "{text:?} {page:?}");

    let sentence = VIETNAMESE
        .lines()
        .find(|line| line.starts_with("LangString uninstallKeepsWork "))
        .unwrap();
    // Vùng dữ liệu cục bộ của Tauri theo mã ứng dụng, khác thư mục cài `$INSTDIR`.
    assert!(sentence.contains("$LOCALAPPDATA\\${BUNDLEID}."));
    assert!(!sentence.contains("$INSTDIR"));
    assert!(sentence.contains("Bộ gỡ không đụng tới bản sao lưu."));
}

/// Nghiệm thu P-U06 ca 9: chọn được tiếng Việt hoặc tiếng Anh, chọn sẵn theo Windows, hai bản đủ cùng bộ câu.
#[test]
fn installer_offers_vietnamese_and_english() {
    let config: Value = serde_json::from_str(CONFIG).unwrap();
    let nsis = &config["bundle"]["windows"]["nsis"];
    // NSIS lấy ngôn ngữ đứng đầu khi Windows không phải tiếng Việt hay tiếng Anh.
    assert_eq!(
        nsis["languages"],
        serde_json::json!(["English", "Vietnamese"])
    );
    assert_eq!(nsis["displayLanguageSelector"], true);

    let keys = |source: &'static str, tag: &str| -> BTreeSet<&'static str> {
        source
            .lines()
            .filter(|line| line.starts_with("LangString "))
            .map(|line| {
                let words: Vec<_> = line.splitn(4, ' ').collect();
                assert_eq!(words[2], tag, "{line}");
                words[1]
            })
            .collect()
    };
    let english = keys(ENGLISH, "${LANG_ENGLISH}");
    assert_eq!(english, keys(VIETNAMESE, "${LANG_VIETNAMESE}"));
    assert!(ENGLISH.contains("$LOCALAPPDATA\\${BUNDLEID}."));

    // Cài lại và gỡ ở chế độ /P không có ai bấm: không hỏi, và giữ ngôn ngữ của lần cài trước.
    for (header, dialog) in [
        ("function .oninit", "!insertmacro mui_langdll_display"),
        ("function un.oninit", "!insertmacro mui_ungetlanguage"),
    ] {
        let start = block(&code_lines(TEMPLATE), header, "functionend");
        let ask = position(&start, dialog).unwrap();
        let passive = position(&start, "strcpy $passivemode 1").unwrap();
        assert!(passive < ask, "{header}");
        assert_eq!(start[ask - 1], "${else}", "{header}");
        assert!(start[ask - 2].contains("strcpy $language"), "{header}");
        assert_eq!(start[ask - 4], "${if} $passivemode = 1", "{header}");
    }
}

#[test]
fn bundles_per_user_offline_installer() {
    let config: Value = serde_json::from_str(CONFIG).unwrap();
    // Đổi hai tên này thì app không thấy dữ liệu cũ, bộ cài không thấy bản đã cài.
    assert_eq!(config["identifier"], "io.github.nguyenvanhoang0.lilikan");
    assert_eq!(config["bundle"]["publisher"], "Lilikan");
    assert_eq!(config["bundle"]["targets"], serde_json::json!(["nsis"]));
    let windows = &config["bundle"]["windows"];
    assert_eq!(windows["webviewInstallMode"]["type"], "offlineInstaller");
    assert_eq!(windows["nsis"]["installMode"], "currentUser");
    assert_eq!(windows["nsis"]["template"], "windows/installer.nsi");
}

#[test]
fn takes_version_from_workspace_only() {
    let config: Value = serde_json::from_str(CONFIG).unwrap();
    assert!(config.get("version").is_none());
    for manifest in [
        include_str!("../Cargo.toml"),
        include_str!("../src/webview2/Cargo.toml"),
        include_str!("../../crates/lilikan-core/Cargo.toml"),
    ] {
        let manifest: toml::Table = toml::from_str(manifest).unwrap();
        assert_eq!(
            manifest["package"]["version"]["workspace"].as_bool(),
            Some(true)
        );
    }
}

#[test]
fn embeds_full_commit_or_nothing() {
    let commit = env!("LILIKAN_BUILD_COMMIT");
    assert!(
        commit.is_empty()
            || commit.len() == 40 && commit.chars().all(|char| char.is_ascii_hexdigit()),
        "{commit}"
    );
}
