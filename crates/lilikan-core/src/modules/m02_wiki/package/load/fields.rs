//! Hòa giải định nghĩa và tùy chọn trong phạm vi đích, rồi giữ ref hợp lệ.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::super::lifecycle::record_replacement,
    super::records::{
        Attribute, AttributeDef, Definition, FieldOption, Profile, RefState, Reference,
    },
    PROFILE_KIND, require_written, unreadable,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n2_library::{
        review::{
            OutsideWikiRefReview, WikiRefReview, enqueue_outside_wiki_ref_review,
            enqueue_wiki_ref_review,
        },
        shared_refs::add_shared_ref,
    },
};

/// Nạp một trường. Trả các đích không dùng được: ở ngoài gói hoặc đã dọn.
pub(super) fn load(
    tx: &Transaction<'_>,
    profile: &Profile,
    field: &Attribute,
    now: UtcMs,
    options: &mut Options,
) -> Result<Vec<Uuid>, AppError> {
    let scope = profile.owner_scope_id.as_bytes();
    ensure_definition(
        tx,
        profile.owner_scope_id,
        &field.attribute_code,
        &field.definition,
    )?;

    let value = match &field.option {
        Some(option) => Value::String(
            options
                .resolve(tx, scope, &field.attribute_code, option)?
                .to_string(),
        ),
        None => field.value.clone(),
    };
    // Nhận bản của gói cũng là sửa: giá trị khác đi thì hoàn tác gộp không được đổi nó nữa.
    let replaced = tx
        .prepare_cached("SELECT value FROM wiki_attributes WHERE attribute_id=?1")?
        .query_row([field.attribute_id.as_bytes()], |row| {
            row.get::<_, String>(0)
        })
        .optional()?
        .is_some_and(|local| serde_json::from_str::<Value>(&local).ok().as_ref() != Some(&value));
    if replaced {
        record_replacement(tx, field.attribute_id)?;
    }
    let written = tx.execute(
        "INSERT INTO wiki_attributes (attribute_id,profile_id,section_code,attribute_code,value,position,updated_utc_ms)
         VALUES (?1,?2,?3,?4,?5,?6,?7)
         ON CONFLICT(attribute_id) DO UPDATE SET section_code=excluded.section_code,
            attribute_code=excluded.attribute_code,value=excluded.value,position=excluded.position,
            updated_utc_ms=excluded.updated_utc_ms
         WHERE profile_id=excluded.profile_id",
        params![field.attribute_id.as_bytes(),profile.id.as_bytes(),field.section_code,field.attribute_code,
            value.to_string(),field.position,field.updated_utc_ms],
    )?;
    require_written(written, "field", field.attribute_id)?;

    let mut missing = Vec::new();
    let mut purged = Vec::new();
    for link in &field.refs {
        match load_reference(tx, profile, field.attribute_id, link)? {
            Availability::Present => {}
            Availability::OutsidePackage => {
                missing.push(link.target_id);
                enqueue_outside_wiki_ref_review(
                    tx,
                    &OutsideWikiRefReview {
                        scope_id: profile.owner_scope_id,
                        owner_id: profile.id,
                        attribute_id: field.attribute_id,
                        outside_profile_id: link.target_id,
                    },
                    now,
                )?;
            }
            Availability::Purged => purged.push(link.target_id),
        }
    }
    if let Some(&first) = purged.first() {
        enqueue_wiki_ref_review(
            tx,
            &WikiRefReview {
                scope_id: profile.owner_scope_id,
                owner_id: profile.id,
                attribute_id: field.attribute_id,
                purged_profile_id: first,
                referenced_profiles: &purged,
            },
            field.updated_utc_ms,
        )?;
    }
    missing.extend(purged);
    Ok(missing)
}

/// Thêm định nghĩa còn thiếu, trả đúng khi vừa thêm. Khác kiểu với máy thì trả `conflict.state`.
fn ensure_definition(
    tx: &Transaction<'_>,
    scope: Uuid,
    code: &str,
    definition: &Definition,
) -> Result<bool, AppError> {
    if let Some(local) = local_field(tx, scope, code)? {
        if local.value_kind != definition.value_kind {
            return Err(AppError::new("conflict.state").with_detail(format!(
                "Wiki attribute definition has a different value kind: {code}"
            )));
        }
        return Ok(false);
    }
    tx.execute(
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,ref_kind,unit,
           function_key,time_varying,hidden,builtin,sort,created_utc_ms,many)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
        params![
            scope.as_bytes(),
            code,
            definition.name,
            definition.value_kind,
            definition.ref_kind,
            definition.unit,
            definition.function_key,
            definition.time_varying,
            definition.hidden,
            definition.builtin,
            definition.sort,
            definition.created_utc_ms,
            definition.many
        ],
    )?;
    Ok(true)
}

/// Nạp một dòng của từ điển, chưa gồm lựa chọn. Trả đúng khi kho đổi. Định nghĩa ở máy được giữ,
/// chỉ mở thêm «nhiều điều»: tắt nó thì các bản ghi của gói thành mâu thuẫn (P-K24 ca 5). Khác kiểu
/// thì bỏ qua, vì `conflicts` đã từ chối gói có dùng trường đó.
pub(super) fn load_definition(
    tx: &Transaction<'_>,
    scope: Uuid,
    field: &AttributeDef,
) -> Result<bool, AppError> {
    if clashes(tx, scope, field)? {
        return Ok(false);
    }
    if ensure_definition(tx, scope, &field.attribute_code, &field.definition)? {
        return Ok(true);
    }
    Ok(field.definition.many
        && tx.execute(
            "UPDATE wiki_attribute_defs SET many=1
             WHERE scope_id=?1 AND attribute_code=?2 AND many=0",
            params![scope.as_bytes(), field.attribute_code],
        )? != 0)
}

/// Máy có cùng mã trường nhưng khác kiểu.
pub(super) fn clashes(
    db: &Connection,
    scope: Uuid,
    field: &AttributeDef,
) -> Result<bool, AppError> {
    Ok(local_field(db, scope, &field.attribute_code)?
        .is_some_and(|local| local.value_kind != field.definition.value_kind))
}

/// Định nghĩa trường ở máy, phần cần để so với gói và gọi tên cho tác giả.
pub(in crate::modules::m02_wiki::package) struct LocalField {
    pub(in crate::modules::m02_wiki::package) name: String,
    pub(in crate::modules::m02_wiki::package) value_kind: String,
}

pub(in crate::modules::m02_wiki::package) fn local_field(
    db: &Connection,
    scope: Uuid,
    code: &str,
) -> Result<Option<LocalField>, AppError> {
    Ok(db
        .query_row(
            "SELECT name,value_kind FROM wiki_attribute_defs WHERE scope_id=?1 AND attribute_code=?2",
            params![scope.as_bytes(), code],
            |row| {
                Ok(LocalField {
                    name: row.get(0)?,
                    value_kind: row.get(1)?,
                })
            },
        )
        .optional()?)
}

pub(super) struct Options {
    importing: bool,
    mapped: BTreeMap<Uuid, Uuid>,
    inserted: BTreeSet<Uuid>,
}

impl Options {
    pub(super) fn new(importing: bool) -> Self {
        Self {
            importing,
            mapped: BTreeMap::new(),
            inserted: BTreeSet::new(),
        }
    }

    fn resolve(
        &mut self,
        tx: &Transaction<'_>,
        scope: &[u8; 16],
        code: &str,
        option: &FieldOption,
    ) -> Result<Uuid, AppError> {
        if let Some(&id) = self.mapped.get(&option.option_id) {
            return Ok(id);
        }
        if self.importing {
            match self.find_local(tx, scope, code, option)? {
                Local::Found(id) => {
                    self.mapped.insert(option.option_id, id);
                    return Ok(id);
                }
                Local::Ambiguous => {
                    return Err(AppError::new("conflict.state")
                        .with_detail("Wiki field option name is ambiguous"));
                }
                Local::Missing => {}
            }
        }
        self.insert(tx, scope, code, option)
    }

    /// Lựa chọn của từ điển: như `resolve`, nhưng chưa chắc có ai dùng nên không được chặn gói
    /// hay thêm lại một lựa chọn máy đã đổi tên.
    pub(super) fn adopt(
        &mut self,
        tx: &Transaction<'_>,
        scope: &[u8; 16],
        code: &str,
        option: &FieldOption,
    ) -> Result<Uuid, AppError> {
        if let Some(&id) = self.mapped.get(&option.option_id) {
            return Ok(id);
        }
        if self.importing
            && let Local::Found(id) = self.find_local(tx, scope, code, option)?
        {
            self.mapped.insert(option.option_id, id);
            return Ok(id);
        }
        self.insert(tx, scope, code, option)
    }

    /// Lựa chọn ở máy ứng với lựa chọn của gói: cùng mã có sẵn, rồi đúng ID ở cùng trường dù đã
    /// đổi tên, rồi mới tới tên. Chỉ đọc; nạp, so và hậu kiểm dùng chung luật này.
    pub(super) fn find_local(
        &self,
        db: &Connection,
        scope: &[u8; 16],
        code: &str,
        option: &FieldOption,
    ) -> Result<Local, AppError> {
        let key = accepted_key(db, scope, code, option)?;
        if let Some(key) = key
            && let Some(id) = builtin_option(db, scope, code, key)?
        {
            return Ok(Local::Found(id));
        }
        let own = db
            .prepare_cached(
                "SELECT 1 FROM wiki_attribute_options
                 WHERE option_id=?1 AND scope_id=?2 AND attribute_code=?3",
            )?
            .exists(params![option.option_id.as_bytes(), scope, code])?;
        if own {
            return Ok(Local::Found(option.option_id));
        }
        Ok(
            match self.match_name(db, scope, code, &option.name, key)?[..] {
                [] => Local::Missing,
                [id] => Local::Found(id),
                _ => Local::Ambiguous,
            },
        )
    }

    fn insert(
        &mut self,
        tx: &Transaction<'_>,
        scope: &[u8; 16],
        code: &str,
        option: &FieldOption,
    ) -> Result<Uuid, AppError> {
        let key = if self.importing {
            accepted_key(tx, scope, code, option)?
        } else {
            option.builtin_code.as_deref()
        };
        let mut id = option.option_id;
        if self.importing {
            let mut occupied =
                tx.prepare_cached("SELECT 1 FROM wiki_attribute_options WHERE option_id=?1")?;
            let mut attempt = 0_u64;
            while occupied.exists([id.as_bytes()])? {
                attempt += 1;
                id = Uuid::new_v5(&option.option_id, &attempt.to_be_bytes());
            }
        }
        let inserted = tx.execute(
            "INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name,sort,hidden,builtin,builtin_code)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8) ON CONFLICT(option_id) DO NOTHING",
            params![id.as_bytes(),scope,code,option.name,option.sort,option.hidden,option.builtin && (option.builtin_code.is_none() || key.is_some()),key],
        )?;
        if inserted != 0 {
            self.inserted.insert(id);
        }
        self.mapped.insert(option.option_id, id);
        Ok(id)
    }

    fn match_name(
        &self,
        db: &Connection,
        scope: &[u8; 16],
        code: &str,
        name: &str,
        key: Option<&str>,
    ) -> Result<Vec<Uuid>, AppError> {
        // Gói cũ không có mã vẫn khớp theo tên với mọi lựa chọn.
        let mut query = db.prepare_cached(
            "SELECT option_id FROM wiki_attribute_options WHERE scope_id=?1 AND attribute_code=?2 AND name=?3 AND (?4 IS NULL OR builtin_code IS NULL)",
        )?;
        let options = query.query_map(params![scope, code, name, key], |row| {
            row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)
        })?;
        let mut matched = options.collect::<Result<Vec<_>, _>>()?;
        // Tùy chọn vừa tạo trong lô không thuộc tập tùy chọn có sẵn của kho.
        matched.retain(|id| !self.inserted.contains(id));
        Ok(matched)
    }

    pub(super) fn added(&self) -> usize {
        self.inserted.len()
    }
}

/// Lựa chọn ở máy ứng với một lựa chọn của gói.
pub(super) enum Local {
    Found(Uuid),
    Missing,
    /// Phải dùng tên mà máy có nhiều dòng cùng tên.
    Ambiguous,
}

fn builtin_option(
    db: &Connection,
    scope: &[u8; 16],
    code: &str,
    key: &str,
) -> Result<Option<Uuid>, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT option_id FROM wiki_attribute_options
             WHERE scope_id=?1 AND attribute_code=?2 AND builtin_code=?3",
        )?
        .query_row(params![scope, code, key], |row| {
            row.get(0).map(Uuid::from_bytes)
        })
        .optional()?)
}

// Trường của tác giả chỉ nhận tên. Phục hồi giữ nguyên bản ghi nguồn nên không đi qua đây.
fn accepted_key<'o>(
    db: &Connection,
    scope: &[u8; 16],
    code: &str,
    option: &'o FieldOption,
) -> Result<Option<&'o str>, AppError> {
    let Some(key) = option.builtin_code.as_deref() else {
        return Ok(None);
    };
    Ok(db
        .prepare_cached(
            "SELECT 1 FROM wiki_attribute_defs WHERE scope_id=?1 AND attribute_code=?2 AND builtin=1",
        )?
        .exists(params![scope, code])?
        .then_some(key))
}

enum Availability {
    Present,
    OutsidePackage,
    Purged,
}

fn load_reference(
    tx: &Transaction<'_>,
    profile: &Profile,
    attribute: Uuid,
    link: &Reference,
) -> Result<Availability, AppError> {
    let target = tx
        .query_row(
            "SELECT o.kind,o.lifecycle,o.presence,s.scope_kind,
            EXISTS(SELECT 1 FROM wiki_profiles WHERE profile_id=o.object_id)
         FROM objects o LEFT JOIN scopes s ON s.scope_id=o.owner_scope_id WHERE o.object_id=?1",
            [link.target_id.as_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, bool>(4)?,
                ))
            },
        )
        .optional()?;
    let Some((kind, lifecycle, presence, owner_kind, has_profile)) = target else {
        // N1 phải nạp đích ngoài gói trước bước ghi ref của M2.
        let reason = match link.state {
            RefState::OutsidePackage | RefState::PurgedStub => {
                "Wiki reference requires an N1 object placeholder"
            }
            _ => "Wiki reference requires its profile before loading",
        };
        return Err(unreadable(format!("{reason}: {}", link.target_id)));
    };
    if kind != PROFILE_KIND {
        return Err(
            AppError::new("db.integrity").with_detail("Wiki reference target has a different kind")
        );
    }
    let purged = lifecycle == "purged_stub";
    let outside = presence == "outside_package";
    if !purged && !outside && (presence != "present" || !has_profile) {
        return Err(unreadable("Wiki reference target is missing profile data"));
    }
    if !purged
        && !outside
        && (link.state == RefState::Library || owner_kind.as_deref() == Some("library"))
        && tx
            .prepare_cached("SELECT 1 FROM scopes WHERE scope_id=?1 AND scope_kind='story'")?
            .exists([profile.owner_scope_id.as_bytes()])?
    {
        add_shared_ref(
            tx,
            profile.owner_scope_id,
            link.target_id,
            PROFILE_KIND,
            profile.updated_utc_ms,
        )?;
    }
    tx.execute(
        "INSERT INTO wiki_attribute_refs (attribute_id,position,target_id,target_kind) VALUES (?1,?2,?3,?4)",
        params![attribute.as_bytes(),link.position,link.target_id.as_bytes(),link.target_kind],
    )?;
    Ok(if purged {
        Availability::Purged
    } else if outside {
        Availability::OutsidePackage
    } else {
        Availability::Present
    })
}

/// Các trường của gói có giống ở máy không, `target` là bản đang có. Lựa chọn giống khi bước nạp
/// sẽ nhận ra đúng lựa chọn mà máy đang dùng.
pub(super) fn equivalent(
    db: &Connection,
    scope: &[u8; 16],
    source: &[Attribute],
    target: &[Attribute],
    preserve_ids: bool,
) -> Result<bool, AppError> {
    let options = Options::new(true);
    if source.len() != target.len() {
        return Ok(false);
    }
    for (left, right) in source.iter().zip(target) {
        let same = left.attribute_id == right.attribute_id
            && left.section_code == right.section_code
            && left.attribute_code == right.attribute_code
            && left.position == right.position
            && left.updated_utc_ms == right.updated_utc_ms
            && left.definition.value_kind == right.definition.value_kind
            && match (&left.option, &right.option) {
                (Some(left), Some(right)) if preserve_ids => left == right,
                (Some(incoming), Some(local)) => {
                    match options.find_local(db, scope, &left.attribute_code, incoming)? {
                        Local::Found(id) => id == local.option_id,
                        // Không phân biệt được thì cùng tên coi như giống, để gói không bị chặn vô cớ.
                        Local::Ambiguous => incoming.name == local.name,
                        Local::Missing => false,
                    }
                }
                (None, None) => left.value == right.value,
                _ => false,
            }
            && left
                .refs
                .iter()
                .map(ref_key)
                .eq(right.refs.iter().map(ref_key));
        if !same {
            return Ok(false);
        }
    }
    Ok(true)
}

fn ref_key(link: &Reference) -> (i64, Uuid, &str) {
    (link.position, link.target_id, &link.target_kind)
}
