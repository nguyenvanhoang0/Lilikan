//! M3 · Mẫu theo đặc tả 30/11 §4.3. Mã cố định độc lập với tên hiển thị.

use super::*;
use crate::{
    common::core_text::{RelationTypeText, TextLanguage, by_code, core_text},
    contracts::templates::{TemplateHook, template_language},
    foundation::n5_search::fold_accents,
};
use rusqlite::Transaction;

/// Biến thể của một loại mẫu; chỉ `parent` có.
fn variants(code: &str, language: TextLanguage) -> Result<Option<Vec<String>>, AppError> {
    let words = &core_text()?.relation_variant;
    Ok((code == "parent").then(|| {
        [&words.biological, &words.adoptive]
            .map(|variant| variant.get(language).into())
            .into()
    }))
}

/// Loại quan hệ có sẵn.
pub struct RelationTemplates;

impl TemplateHook for RelationTemplates {
    fn translate(
        &self,
        tx: &Transaction<'_>,
        scope_id: Uuid,
        language: TextLanguage,
    ) -> Result<(), AppError> {
        // Loại còn nguyên khi cả tên, tên chiều ngược và biến thể đều là chữ của mẫu.
        let mut stmt = tx.prepare(
            "UPDATE rel_types SET name = ?3, inverse_name = ?4, variants = ?5
             WHERE scope_id = ?1 AND builtin_code = ?2
               AND name = ?6 AND inverse_name IS ?7 AND variants IS ?8",
        )?;
        let words = |code: &str, text: &'static RelationTypeText, language| {
            let variants = variants(code, language)?
                .map(|variants| serde_json::to_string(&variants))
                .transpose()
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            let inverse = text.inverse.as_ref().map(|inverse| inverse.get(language));
            Ok::<_, AppError>((text.name.get(language), inverse, variants))
        };
        for (code, text) in &core_text()?.relation_type {
            let new = words(code, text, language)?;
            let old = words(code, text, language.other())?;
            stmt.execute(params![
                scope_id.as_bytes(),
                code,
                new.0,
                new.1,
                new.2,
                old.0,
                old.1,
                old.2
            ])?;
        }
        Ok(())
    }
}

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
    let text = core_text()?;
    let language = template_language(tx, scope)?;
    for (family, code, from, to) in [
        (5, "parent", "character", "character"),
        (5, "spouse", "character", "character"),
        (5, "mentor", "character", "character"),
        (5, "sworn", "character", "character"),
        (10, "craft", "character", "item"),
        (10, "found", "character", "organization"),
        (10, "origin", "character", "place"),
        (11, "inside", "place", "place"),
        (11, "adjacent", "place", "place"),
        (11, "route", "place", "place"),
        (11, "located", "organization", "place"),
        (11, "stay", "character", "place"),
        // TL 22/12: hoãn «là điều kiện của» và «giữ chức» tới khi Wiki có nhãn
        // Kỹ năng và Chức vụ. Mảng rỗng sẽ cho phép mọi loại hồ sơ.
        (13, "identity", "character", "character"),
        (3, "protect", "character", "character"),
        (4, "command", "character", "character"),
        (4, "govern", "organization", "place"),
        (4, "control", "character", "character"),
        (6, "member", "character", "organization"),
        (6, "loyal", "character", "character"),
        (9, "own", "character organization", "item"),
        (9, "hold", "character organization", "item"),
        (8, "ally", "", ""),
        (8, "oppose", "", ""),
        (15, "promise", "", ""),
        (7, "love", "character", "character"),
        (7, "like", "character", "character"),
        (7, "respect", "character", "character"),
        (7, "dislike", "character", "character"),
        (7, "hate", "character", "character"),
        (7, "fear", "character", "character"),
        (7, "suspect", "character", "character"),
        (7, "envy", "character", "character"),
        (17, "friend", "character creature", "character creature"),
        (17, "sibling", "character creature", "character creature"),
    ] {
        let words = by_code(&text.relation_type, code)?;
        let name = words.name.get(language);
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
            inverse_name: words
                .inverse
                .as_ref()
                .map(|inverse| inverse.get(language).into()),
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
            variants: variants(code, language)?,
        };
        insert_type(tx, Uuid::new_v4(), &r, family, Some(code), now)?;
    }
    Ok(())
}
