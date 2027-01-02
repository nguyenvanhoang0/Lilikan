//! Quét mã chạy thật của adapter: danh sách điểm nối chỉ nằm ở `module_hooks.rs`.
use super::*;
use std::collections::BTreeSet;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Mã Rust dưới một thư mục hay một tệp, bỏ bộ thử và dòng chú thích.
fn sources(path: &Path, found: &mut Vec<(PathBuf, String)>) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).unwrap() {
            let entry = entry.unwrap().path();
            let name = entry.file_stem().unwrap().to_string_lossy().into_owned();
            if name != "tests" && !name.ends_with("_tests") {
                sources(&entry, found);
            }
        }
    } else if path.extension().is_some_and(|extension| extension == "rs") {
        let text = std::fs::read_to_string(path).unwrap();
        let code = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        found.push((path.to_path_buf(), code));
    }
}

/// Phần trong ngoặc của mỗi lần gọi (`calls`) hoặc khai báo hàm `name`.
fn arguments<'a>(code: &'a str, name: &str, calls: bool) -> Vec<&'a str> {
    let opening = format!("{name}(");
    code.match_indices(&opening)
        .filter(|(at, _)| {
            let before = &code[..*at];
            let whole = !before.ends_with(|c: char| c.is_alphanumeric() || c == '_');
            whole && before.trim_end().ends_with("fn") != calls
        })
        .map(|(at, _)| {
            let rest = &code[at + opening.len()..];
            let mut depth = 1;
            let end = rest.find(|c| {
                depth += match c {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                depth == 0
            });
            &rest[..end.unwrap()]
        })
        .collect()
}

/// Hàm công khai của N2 và M4 nhận danh sách điểm nối.
fn hooked() -> BTreeSet<String> {
    let core = root().join("crates/lilikan-core/src");
    let mut found = vec![];
    for part in ["foundation/n2_library", "modules/m04_tl"] {
        sources(&core.join(part), &mut found);
    }
    let mut names = BTreeSet::new();
    for (_, code) in &found {
        for (at, _) in code.match_indices("pub fn ") {
            let name: String = code[at + "pub fn ".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let signatures = arguments(code, &name, false);
            if signatures.iter().any(|signature| {
                [
                    "NarrativeChangeHook]",
                    "VolumeLifecycleHook]",
                    "SceneChangeHook]",
                    "DraftMoveHook]",
                    "TextMoveHook]",
                ]
                .iter()
                .any(|list| signature.contains(list))
            }) {
                names.insert(name);
            }
        }
    }
    names
}

/// Mỗi chỗ một dòng: tệp và điều bị cấm.
fn violations(files: &[(PathBuf, String)], hooked: &BTreeSet<String>) -> Vec<String> {
    // Tên có đuôi `_with_hooks` mà vẫn bỏ nhóm mạch kể.
    let mut forbidden = BTreeSet::from(["lib_volume_delete_with_hooks".to_owned()]);
    for name in hooked {
        for suffix in ["_with_hooks", "_with_narrative_hooks"] {
            forbidden.extend(name.strip_suffix(suffix).map(str::to_owned));
        }
    }
    let mut found = vec![];
    for (path, code) in files {
        let file = path.file_name().unwrap().to_string_lossy();
        if file == "module_hooks.rs" {
            continue;
        }
        for name in &forbidden {
            if !arguments(code, name, true).is_empty() {
                found.push(format!("{file} calls {name}"));
            }
        }
        for name in hooked {
            if arguments(code, name, true)
                .iter()
                .any(|sent| sent.contains("&[]"))
            {
                found.push(format!("{file} sends no hooks to {name}"));
            }
        }
        for list in [
            "NarrativeChangeHook",
            "VolumeLifecycleHook",
            "SceneChangeHook",
            "DraftMoveHook",
            "TextMoveHook",
        ] {
            if code.contains(list) {
                found.push(format!("{file} names {list}"));
            }
        }
    }
    found
}

// Nghiệm thu P-A84: ca quét mã.
#[test]
fn commands_take_every_hook_from_the_shared_list() {
    let hooked = hooked();
    for name in [
        "lib_chapter_move_with_hooks",
        "lib_volume_delete_with_narrative_hooks",
        "lib_volume_delete_undo",
        "move_chapters",
        "undo_move_chapters",
        "lib_chapters_move",
        "lib_chapters_move_undo",
        "vault_archive",
        "vault_restore",
        "tl_scene_move",
        "tl_scenes_move",
        "tl_scene_archive",
        "tl_scene_restore",
        "move_scene_with_hooks",
        "lib_draft_move",
        "lib_drafts_move",
        "lib_drafts_move_undo",
        "lib_chapter_split_preview",
        "lib_chapter_split",
        "lib_chapter_split_undo",
    ] {
        assert!(hooked.contains(name), "{name} not found in {hooked:?}");
    }
    let mut adapter = vec![];
    sources(&root().join("src-tauri/src"), &mut adapter);
    assert!(adapter.len() > 20);
    assert_eq!(violations(&adapter, &hooked), Vec::<String>::new());
}

// Ca quét bắt đúng từng cách làm sót.
#[test]
fn the_scan_catches_each_way_to_miss_a_hook() {
    let hooked = hooked();
    for (code, expected) in [
        (
            "n2::lib_chapter_move(v, r, now()?)",
            "x.rs calls lib_chapter_move",
        ),
        (
            "lib_volume_delete_with_hooks(v, r, n, VOLUME)",
            "x.rs calls lib_volume_delete_with_hooks",
        ),
        ("m04::move_scene(v, c, s, p)", "x.rs calls move_scene"),
        (
            "undo_move_chapters(v, a, b, n(), &[], VOLUME)",
            "x.rs sends no hooks to undo_move_chapters",
        ),
        (
            "const NONE: &[&dyn NarrativeChangeHook] = &[];",
            "x.rs names NarrativeChangeHook",
        ),
    ] {
        let file = [(PathBuf::from("x.rs"), code.to_owned())];
        assert_eq!(violations(&file, &hooked), [expected]);
    }
    let own_command = "pub(crate) fn lib_chapter_move(state: S) {}".to_owned();
    assert!(violations(&[(PathBuf::from("x.rs"), own_command)], &hooked).is_empty());
}
