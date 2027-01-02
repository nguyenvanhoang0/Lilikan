//! Công cụ của chính Thư viện, tách khỏi «Mặc định cho Truyện mới» (phiếu P-F62, hàng 9b, 11 đến 11g).
//! Mặc định chỉ quyết định Truyện tạo sau; ý, Wiki Dùng chung, Timeline độc lập và bản thảo ngoài Truyện đọc ở đây.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;

use super::{
    ModuleLevel, ScopeTarget,
    catalog::Catalog,
    kit::Kit,
    module::{ScopeLayer, append_level_change},
    scope::{ScopePath, ScopeSource, Selections, decode, set},
    tool_edit::ToolScope,
    tool_rows::{Choice, RowChange, ToolRows, write_changes},
};
use crate::common::{UtcMs, error::AppError, id::LibraryId};

/// Hành trình viết: một công tắc cho cả Thư viện, không có giá trị riêng ở Truyện, Quyển.
pub(super) const JOURNEY: &str = "m08_journey";
pub(super) const JOURNEY_FEATURE: &str = "jour.goal";
/// Công tắc «Dịch bản thảo ngoài Truyện».
pub(super) const LOOSE_DRAFTS: &str = "lang.loose_drafts";
const TRANSLATION: &str = "m10_tr";
const PAIR_FEATURE: &str = "lang.pair";
/// Luôn bật ở Thư viện, dù mặc định cho Truyện mới là gì (chủ dự án chốt 31/12 16:06).
const ALWAYS_ON: [&str; 4] = ["idea.quick", "idea.review", "wiki.prof", "tl.lin"];

/// Một tính năng theo các dòng mặc định của Thư viện. Hai mô-đun dùng hàm này không cần mô-đun nào khác.
fn in_defaults(
    catalog: &Catalog,
    rows: &ToolRows,
    module: &str,
    key: &str,
) -> Result<bool, AppError> {
    let level = rows
        .modules
        .get(module)
        .filter(|choice| choice.pinned)
        .map(|choice| choice.value);
    if level == Some(ModuleLevel::Off) {
        return Ok(false);
    }
    if let Some(choice) = rows.features.get(key).filter(|choice| choice.pinned) {
        return Ok(choice.value);
    }
    if level.is_some() {
        return Ok(true);
    }
    let (features, _) = match &rows.kit {
        Some(kit) => kit.layer(catalog)?,
        None => Kit::for_new_story(catalog).layer(catalog)?,
    };
    Ok(features.get(key) == Some(&true))
}

pub(super) fn journey_on(
    conn: &Connection,
    catalog: &Catalog,
    library: LibraryId,
) -> Result<bool, AppError> {
    let rows = ToolRows::load(conn, ScopeTarget::Library(library))?;
    in_defaults(catalog, &rows, JOURNEY, JOURNEY_FEATURE)
}

/// Giá trị đã chép sang khóa riêng; kho cũ chưa chép thì còn theo gói Dịch ở mặc định.
fn loose_drafts_on(
    conn: &Connection,
    catalog: &Catalog,
    library: LibraryId,
) -> Result<bool, AppError> {
    let stored: Option<String> = conn
        .query_row(
            "SELECT value FROM scope_settings
             WHERE target_id = ?1 AND target_kind = 'library' AND setting_key = ?2",
            params![library.to_bytes(), LOOSE_DRAFTS],
            |row| row.get(0),
        )
        .optional()?;
    match stored {
        Some(value) => decode(&value),
        None => in_defaults(
            catalog,
            &ToolRows::load(conn, ScopeTarget::Library(library))?,
            TRANSLATION,
            PAIR_FEATURE,
        ),
    }
}

/// Đặt giá trị của Thư viện lên kết quả đã giải của một Truyện hoặc Quyển.
pub(super) fn set_journey(selections: &mut Selections, library: LibraryId, enabled: bool) {
    let source = ScopeSource::Scope(ScopeTarget::Library(library));
    selections.module_choices.remove(JOURNEY);
    set(
        &mut selections.features,
        JOURNEY_FEATURE.into(),
        enabled,
        source,
    );
    let level = if enabled {
        ModuleLevel::Basic
    } else {
        ModuleLevel::Off
    };
    set(
        &mut selections.availability.modules,
        JOURNEY.into(),
        level,
        source,
    );
}

/// Đổi kết quả đọc mặc định của Thư viện thành công cụ của chính Thư viện. Thiết lập và quy tắc giữ nguyên.
pub(super) fn use_library_tools(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    selections: &mut Selections,
) -> Result<(), AppError> {
    let source = ScopeSource::Scope(ScopeTarget::Library(path.library));
    let journey = journey_on(conn, catalog, path.library)?;
    let loose = loose_drafts_on(conn, catalog, path.library)?;
    selections.module_choices.clear();
    selections.features.clear();
    let mut layer = ScopeLayer::default();
    layer.suggested.features = ALWAYS_ON.map(|key| (key.to_owned(), true)).into();
    selections.resolve(catalog, layer, ScopeSource::Catalog);
    let mut layer = ScopeLayer::default();
    layer.suggested.features = BTreeMap::from([
        (JOURNEY_FEATURE.to_owned(), journey),
        (PAIR_FEATURE.to_owned(), loose),
    ]);
    selections.resolve(catalog, layer, source);
    set(
        &mut selections.settings,
        LOOSE_DRAFTS.into(),
        Value::Bool(loose),
        source,
    );
    Ok(())
}

fn journey_pin(enabled: bool) -> Choice<ModuleLevel> {
    Choice::pinned(if enabled {
        ModuleLevel::Basic
    } else {
        ModuleLevel::Off
    })
}

/// Dòng ghim Hành trình viết về `enabled`, từ các dòng đang có của Thư viện.
pub(super) fn journey_changes(rows: &ToolRows, enabled: bool) -> Vec<RowChange> {
    let mut next = rows.clone();
    next.features.remove(JOURNEY_FEATURE);
    next.modules.insert(JOURNEY.into(), journey_pin(enabled));
    rows.changes_to(&next)
}

/// Các dòng mặc định với Hành trình viết đã ghim ở giá trị đang có, để đổi cách viết, gói không kéo nó theo.
pub(super) fn with_journey_pinned(
    catalog: &Catalog,
    rows: &ToolRows,
) -> Result<ToolRows, AppError> {
    let mut next = rows.clone();
    let has_pin = rows
        .modules
        .get(JOURNEY)
        .is_some_and(|choice| choice.pinned)
        || rows
            .features
            .get(JOURNEY_FEATURE)
            .is_some_and(|choice| choice.pinned);
    if !has_pin {
        let enabled = in_defaults(catalog, rows, JOURNEY, JOURNEY_FEATURE)?;
        next.modules.insert(JOURNEY.into(), journey_pin(enabled));
    }
    Ok(next)
}

/// Trước lượt đổi mặc định đầu tiên: ghim hai công tắc của Thư viện ở giá trị tác giả đang có.
/// Không thuộc lượt đổi nên Hoàn tác lượt đó vẫn giữ dòng ghim.
pub(super) fn keep_library_tools(
    tx: &Transaction<'_>,
    catalog: &Catalog,
    library: LibraryId,
    now: UtcMs,
) -> Result<(), AppError> {
    let target = ScopeTarget::Library(library);
    let rows = ToolRows::load(tx, target)?;
    let pinned = with_journey_pinned(catalog, &rows)?;
    write_changes(tx, target, &rows.changes_to(&pinned), now)?;
    let loose = loose_drafts_on(tx, catalog, library)?;
    tx.execute(
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'library', ?2, ?3, ?4)
         ON CONFLICT (target_id, setting_key) DO NOTHING",
        params![
            library.to_bytes(),
            LOOSE_DRAFTS,
            Value::Bool(loose).to_string(),
            now
        ],
    )?;
    Ok(())
}

/// Hành trình viết sau khi các dòng của Thư viện về giá trị `new` của `changes`.
pub(super) fn journey_after(
    scope: &ToolScope<'_>,
    changes: &[RowChange],
) -> Result<bool, AppError> {
    let mut rows = ToolRows::load(scope.conn, ScopeTarget::Library(scope.path.library))?;
    rows.apply(changes);
    in_defaults(scope.catalog, &rows, JOURNEY, JOURNEY_FEATURE)
}

/// Ghi các dòng của Thư viện trong lượt áp ở Truyện, kèm một sự kiện ở phạm vi Thư viện.
pub(super) fn write_library_changes(
    tx: &Transaction<'_>,
    path: &ScopePath,
    changes: &[RowChange],
    now: UtcMs,
) -> Result<(), AppError> {
    let target = ScopeTarget::Library(path.library);
    write_changes(tx, target, changes, now)?;
    let library = ScopePath {
        library: path.library,
        story: None,
    };
    // Nội dung như `cfg_module_set` nhưng không mang op_id: mã đó thuộc về sự kiện ở Truyện.
    let payload = serde_json::json!({ "module": JOURNEY });
    append_level_change(tx, &library, target, &payload, now)?;
    Ok(())
}
