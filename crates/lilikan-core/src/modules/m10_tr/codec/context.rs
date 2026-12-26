//! Gói v1 phân nhóm theo kiểu đích để N1 đổi đúng ID khi sao chép.
use super::*;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Entry {
    position: i64,
    item_kind: String,
    source_id: Option<Uuid>,
    source_kind: Option<String>,
    approved_snapshot: String,
}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", deny_unknown_fields)]
enum Extra {
    #[serde(rename = "tr_term")]
    Term {
        id: Uuid,
        codec_version: u32,
        scope_id: Uuid,
        profile_id: Option<Uuid>,
        profile_kind: Option<String>,
        source_lang: String,
        source_text: String,
        target_lang: String,
        target_text: String,
        status: String,
        note: Option<String>,
    },
    #[serde(rename = "tr_context_package")]
    Package {
        id: Uuid,
        codec_version: u32,
        context_id: Uuid,
        doc_id: Uuid,
        revision_id: Uuid,
        recipient: Option<String>,
        reveal_limit: String,
        created_utc_ms: i64,
        exported_utc_ms: Option<i64>,
        profile_items: Vec<Entry>,
        doc_items: Vec<Entry>,
        scene_items: Vec<Entry>,
        other_items: Vec<Entry>,
    },
}

fn invalid() -> AppError {
    unreadable("Invalid translation context record")
}
fn metadata(raw: &str) -> Result<(Uuid, Uuid), AppError> {
    let value: Value = serde_json::from_str(raw).map_err(|_| invalid())?;
    serde_json::from_value(serde_json::json!([value["doc_id"], value["revision_id"]]))
        .map_err(|_| invalid())
}

impl Extra {
    fn id(&self) -> Uuid {
        match self {
            Self::Term { id, .. } | Self::Package { id, .. } => *id,
        }
    }
    fn check(&self) -> Result<(), AppError> {
        match self {
            Self::Term {
                codec_version,
                profile_id,
                profile_kind,
                status,
                ..
            } => {
                if *codec_version != TR_CODEC_VERSION
                    || profile_kind.as_deref() != profile_id.map(|_| "wiki_profile")
                    || !matches!(status.as_str(), "approved" | "pending" | "rejected")
                {
                    return Err(invalid());
                }
            }
            Self::Package {
                codec_version,
                reveal_limit,
                profile_items,
                doc_items,
                scene_items,
                other_items,
                ..
            } => {
                if *codec_version != TR_CODEC_VERSION {
                    return Err(invalid());
                }
                metadata(reveal_limit)?;
                let mut seen = BTreeSet::new();
                for (items, kind, source) in [
                    (profile_items, "profile", Some("wiki_profile")),
                    (doc_items, "excerpt", Some("doc")),
                    (scene_items, "scene_note", Some("tl_scene")),
                    (other_items, "term", None),
                ] {
                    for item in items {
                        if !(item.item_kind == kind || source.is_none() && item.item_kind == "free")
                            || item.source_kind.as_deref() != source
                            || item.source_id.is_some() != source.is_some()
                            || !seen.insert(item.position)
                            || serde_json::from_str::<Value>(&item.approved_snapshot).is_err()
                        {
                            return Err(invalid());
                        }
                    }
                }
            }
        }
        Ok(())
    }
    fn insert(&self, db: &Connection) -> Result<(), AppError> {
        match self {
            Self::Term {
                id,
                scope_id,
                profile_id,
                profile_kind,
                source_lang,
                source_text,
                target_lang,
                target_text,
                status,
                note,
                ..
            } => {
                db.execute(
                    "INSERT INTO tr_terms(term_id, scope_id, profile_id, profile_kind, source_lang,
            source_text, target_lang, target_text, status, note) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7,
            ?8, ?9, ?10)",
                    params![
                        id.as_bytes(),
                        scope_id.as_bytes(),
                        profile_id.as_ref().map(Uuid::as_bytes),
                        profile_kind,
                        source_lang,
                        source_text,
                        target_lang,
                        target_text,
                        status,
                        note
                    ],
                )?;
            }
            Self::Package {
                id,
                context_id,
                recipient,
                reveal_limit,
                created_utc_ms,
                exported_utc_ms,
                profile_items,
                doc_items,
                scene_items,
                other_items,
                ..
            } => {
                db.execute(
"INSERT INTO tr_context_packages(package_id, context_id, recipient, reveal_limit,
            created_utc_ms, exported_utc_ms) VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
 params![
 id.as_bytes(),context_id.as_bytes(),recipient,reveal_limit,created_utc_ms,exported_utc_ms])?;
                for item in profile_items
                    .iter()
                    .chain(doc_items)
                    .chain(scene_items)
                    .chain(other_items)
                {
                    db.execute(
"INSERT INTO tr_context_items(package_id, item_no, item_kind, source_id, source_kind,
            approved_snapshot) VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
 params![
 id.as_bytes(),item.position,item.item_kind,item.source_id.as_ref().map(Uuid::as_bytes),item.source_kind,item.approved_snapshot])?;
                }
            }
        }
        Ok(())
    }
}

fn read(db: &Connection, id: Uuid, term: bool) -> Result<Extra, AppError> {
    if term {
        return Ok(db.query_row(
            "SELECT scope_id, profile_id, profile_kind, source_lang, source_text, target_lang,
            target_text, status, note FROM tr_terms WHERE term_id=?1",
            [id.as_bytes()],
            |r| {
                Ok(Extra::Term {
                    id,
                    codec_version: TR_CODEC_VERSION,
                    scope_id: Uuid::from_bytes(r.get(0)?),
                    profile_id: r.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                    profile_kind: r.get(2)?,
                    source_lang: r.get(3)?,
                    source_text: r.get(4)?,
                    target_lang: r.get(5)?,
                    target_text: r.get(6)?,
                    status: r.get(7)?,
                    note: r.get(8)?,
                })
            },
        )?);
    }
    let (context_id, recipient, reveal_limit, created_utc_ms, exported_utc_ms): (
        _,
        _,
        String,
        _,
        _,
    ) = db.query_row(
        "SELECT context_id, recipient, reveal_limit, created_utc_ms, exported_utc_ms FROM
            tr_context_packages WHERE package_id=?1",
        [id.as_bytes()],
        |r| {
            Ok((
                Uuid::from_bytes(r.get(0)?),
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
            ))
        },
    )?;
    let mut profile_items = vec![];
    let mut doc_items = vec![];
    let mut scene_items = vec![];
    let mut other_items = vec![];
    let mut stmt = db.prepare_cached(
        "SELECT item_no, item_kind, source_id, source_kind, approved_snapshot FROM
            tr_context_items WHERE package_id=?1 ORDER BY item_no",
    )?;
    let mut rows = stmt.query([id.as_bytes()])?;
    while let Some(r) = rows.next()? {
        let item = Entry {
            position: r.get(0)?,
            item_kind: r.get(1)?,
            source_id: r.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
            source_kind: r.get(3)?,
            approved_snapshot: r.get(4)?,
        };
        match item.item_kind.as_str() {
            "profile" => profile_items.push(item),
            "excerpt" => doc_items.push(item),
            "scene_note" => scene_items.push(item),
            _ => other_items.push(item),
        }
    }
    let (doc_id, revision_id) = metadata(&reveal_limit)?;
    Ok(Extra::Package {
        id,
        codec_version: TR_CODEC_VERSION,
        context_id,
        doc_id,
        revision_id,
        recipient,
        reveal_limit,
        created_utc_ms,
        exported_utc_ms,
        profile_items,
        doc_items,
        scene_items,
        other_items,
    })
}

pub(super) fn capture(
    db: &Connection,
    selection: &PackageSelection,
    records: &mut Vec<Value>,
) -> Result<(), AppError> {
    let mut stmt = db.prepare(
        "SELECT term_id, scope_id, 1 FROM tr_terms UNION ALL SELECT package_id, scope_id, 0 FROM
            tr_context_packages JOIN contexts USING(context_id) ORDER BY 1",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        if selection.contains_scope(Uuid::from_bytes(r.get(1)?)) {
            let record = read(db, Uuid::from_bytes(r.get(0)?), r.get(2)?)?;
            record.check()?;
            records.push(serde_json::to_value(record).map_err(|_| invalid())?);
        }
    }
    Ok(())
}

fn parse(value: &Value) -> Result<Extra, AppError> {
    let mut extra: Extra = serde_json::from_value(value.clone()).map_err(|_| invalid())?;
    extra.check()?;
    // N1 chỉ đổi tham chiếu khai ở tầng ngoài. Dùng cùng siêu dữ liệu khi nạp và kiểm lại.
    if let Extra::Package {
        doc_id,
        revision_id,
        reveal_limit,
        ..
    } = &mut extra
        && metadata(reveal_limit)? != (*doc_id, *revision_id)
    {
        let mut meta: Value = serde_json::from_str(reveal_limit).map_err(|_| invalid())?;
        meta["doc_id"] = Value::String(doc_id.to_string());
        meta["revision_id"] = Value::String(revision_id.to_string());
        *reveal_limit = meta.to_string();
    }
    Ok(extra)
}
pub(super) fn validate(value: &Value) -> Result<(), AppError> {
    if !matches!(
        value["kind"].as_str(),
        Some("tr_term" | "tr_context_package")
    ) {
        parse_record(value).map(drop)
    } else {
        parse(value).map(drop)
    }
}
pub(super) fn verify(db: &Connection, value: &Value) -> Result<(), AppError> {
    let expected = parse(value)?;
    if read(db, expected.id(), matches!(expected, Extra::Term { .. }))? != expected {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn load(
    db: &Connection,
    records: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<(), AppError> {
    let incoming = records
        .iter()
        .filter(|r| r["kind"] != TR_SOURCE_KIND && r["kind"] != super::review::KIND)
        .map(parse)
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(ctx) = context {
        // Xóa cả mục chỉ có ở máy khi cha lấy bản gói, kể cả nhóm con rỗng.
        let mut stmt = db.prepare("SELECT DISTINCT scope_id FROM tr_terms")?;
        let mut rows = stmt.query([])?;
        let mut scopes = vec![];
        while let Some(row) = rows.next()? {
            let id = Uuid::from_bytes(row.get(0)?);
            if ctx.takes_incoming(id) {
                scopes.push(id)
            }
        }
        for id in scopes {
            db.execute("DELETE FROM tr_terms WHERE scope_id=?1", [id.as_bytes()])?;
        }
        let mut stmt = db.prepare(
            "SELECT package_id, reveal_limit FROM tr_context_packages WHERE reveal_limit IS NOT
            NULL",
        )?;
        let mut rows = stmt.query([])?;
        let mut packages = vec![];
        while let Some(row) = rows.next()? {
            if let Ok((doc, _)) = metadata(&row.get::<_, String>(1)?)
                && ctx.takes_incoming(doc)
            {
                packages.push(Uuid::from_bytes(row.get(0)?))
            }
        }
        for id in packages {
            db.execute(
                "DELETE FROM tr_context_items WHERE package_id=?1",
                [id.as_bytes()],
            )?;
            db.execute(
                "DELETE FROM tr_context_packages WHERE package_id=?1",
                [id.as_bytes()],
            )?;
        }
    }
    for record in incoming {
        record.insert(db)?
    }
    Ok(())
}
