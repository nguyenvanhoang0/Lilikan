//! M3 · Mẫu theo đặc tả 30/11 §4.3. Mã cố định độc lập với tên hiển thị.

use super::*;
use crate::foundation::n5_search::fold_accents;
use rusqlite::Transaction;

fn custom_name_taken(tx: &Transaction, scope: Uuid, name: &str) -> Result<bool, AppError> {
    let wanted = fold_accents(name);
    let mut stmt = tx.prepare("SELECT name FROM rel_types WHERE scope_id=?1 AND builtin=0")?;
    for custom in stmt.query_map([scope.as_bytes()], |row| row.get::<_, String>(0))? {
        if fold_accents(&custom?) == wanted {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn seed(tx: &Transaction, scope: Uuid, now: UtcMs) -> Result<(), AppError> {
    let mut exists = tx.prepare(
        "SELECT 1 FROM rel_types WHERE scope_id=?1 AND (builtin_code=?2 OR (builtin=0
            AND name=?3))",
    )?;
    for (family, code, name, inverse, from, to) in [
        (
            5,
            "parent",
            "cha/mẹ của",
            "con của",
            "character",
            "character",
        ),
        (5, "spouse", "vợ chồng", "", "character", "character"),
        (
            5,
            "mentor",
            "sư phụ của",
            "đệ tử của",
            "character",
            "character",
        ),
        (5, "sworn", "kết nghĩa", "", "character", "character"),
        (10, "craft", "chế tác", "", "character", "item"),
        (10, "found", "sáng lập", "", "character", "organization"),
        (10, "origin", "xuất thân từ", "", "character", "place"),
        (11, "inside", "nằm trong", "bao gồm", "place", "place"),
        (11, "adjacent", "giáp", "", "place", "place"),
        (11, "route", "đường đi tới", "", "place", "place"),
        (11, "located", "đặt tại", "", "organization", "place"),
        (11, "stay", "đang ở", "", "character", "place"),
        // TL 22/12: hoãn «là điều kiện của» và «giữ chức» tới khi Wiki có nhãn
        // Kỹ năng và Chức vụ. Mảng rỗng sẽ cho phép mọi loại hồ sơ.
        (13, "identity", "là một với", "", "character", "character"),
        (3, "protect", "bảo hộ", "", "character", "character"),
        (
            4,
            "command",
            "chỉ huy trực tiếp",
            "dưới quyền",
            "character",
            "character",
        ),
        (
            4,
            "govern",
            "cai quản",
            "thuộc quyền",
            "organization",
            "place",
        ),
        (4, "control", "khống chế ngầm", "", "character", "character"),
        (
            6,
            "member",
            "thành viên của",
            "",
            "character",
            "organization",
        ),
        (6, "loyal", "trung thành với", "", "character", "character"),
        (9, "own", "sở hữu", "", "character organization", "item"),
        (9, "hold", "đang giữ", "", "character organization", "item"),
        (8, "ally", "liên minh", "", "", ""),
        (8, "oppose", "đối đầu", "", "", ""),
        (15, "promise", "hứa / thề với", "", "", ""),
        (7, "love", "yêu", "", "character", "character"),
        (7, "like", "thích", "", "character", "character"),
        (7, "respect", "kính trọng", "", "character", "character"),
        (7, "dislike", "ác cảm", "", "character", "character"),
        (7, "hate", "hận", "", "character", "character"),
        (7, "fear", "sợ", "", "character", "character"),
        (7, "suspect", "nghi ngờ", "", "character", "character"),
        (7, "envy", "ganh tị", "", "character", "character"),
        (
            17,
            "friend",
            "bạn của",
            "",
            "character creature",
            "character creature",
        ),
        (
            17,
            "sibling",
            "anh chị em của",
            "",
            "character creature",
            "character creature",
        ),
    ] {
        if exists.exists(params![scope.as_bytes(), code, name])? {
            continue;
        }
        // Chỉ hai loại thêm sau so tên bỏ dấu. Loại cũ giữ phép so cũ, để loại «Yếu»
        // của tác giả không chặn mất «yêu» (phiếu P-G05).
        if matches!(code, "friend" | "sibling") && custom_name_taken(tx, scope, name)? {
            continue;
        }
        let side = match code {
            "parent" | "mentor" | "command" | "govern" | "own" | "hold" => Some("target"),
            "inside" | "located" | "stay" => Some("source"),
            _ => None,
        };
        let labels = |s: &str| s.split_whitespace().map(String::from).collect();
        let r = CreateRelationType {
            scope_id: scope,
            family_no: Some(family),
            name: name.into(),
            inverse_name: (!inverse.is_empty()).then(|| inverse.into()),
            from_types: labels(from),
            to_types: labels(to),
            directed: !matches!(
                code,
                "friend"
                    | "sibling"
                    | "spouse"
                    | "sworn"
                    | "adjacent"
                    | "route"
                    | "identity"
                    | "ally"
                    | "oppose"
            ),
            half_edge: family == 7,
            max_count: match code {
                "parent" => Some(2),
                "spouse" => Some(1),
                _ => side.map(|_| 1),
            },
            max_side: side.map(String::from),
            important: matches!(
                code,
                "parent"
                    | "spouse"
                    | "mentor"
                    | "sworn"
                    | "identity"
                    | "control"
                    | "loyal"
                    | "oppose"
                    | "promise"
                    | "love"
                    | "hate"
            ),
            must_coexist: code == "spouse",
            acyclic: matches!(code, "parent" | "mentor" | "inside" | "command"),
            transitive: matches!(code, "inside" | "command"),
            min_age_gap: (code == "parent").then_some(12),
            variants: (code == "parent").then(|| vec!["ruột".into(), "nuôi".into()]),
        };
        insert_type(tx, Uuid::new_v4(), &r, family, Some(code), now)?;
    }
    Ok(())
}
