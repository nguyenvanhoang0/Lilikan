//! Ghép các gói Truyện và bản thảo rời mới hơn vào gói Toàn Thư viện trước khi dựng (P-G72).
//!
//! Gói đi theo thứ tự `snapshot_commit_seq` tăng dần nên mục nào cũng nhận bản chụp sau cùng.
//! Mỗi lúc chỉ giữ bộ đã ghép và một gói đang đọc.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};
use uuid::Uuid;

use super::super::package::{
    PackageFile, PackageFileKind, PackageScope, RestorePackage,
    identity::{record_id_field, record_uuid},
};

/// Trường chỉ về bản ghi mang chủ, theo thứ tự ưu tiên khi bản ghi không tự khai phạm vi.
const PARENTS: [&str; 12] = [
    "target_id",
    "holder_id",
    "profile_id",
    "kept_profile_id",
    "merged_profile_id",
    "chapter_id",
    "dest_object_id",
    "root_object_id",
    "op_id",
    "asset_id",
    "set_id",
    // Lượt rà bản dịch đi theo liên kết nguồn của nó.
    "source_binding_id",
];
/// Phạm vi khai thẳng trong bản ghi.
const SCOPES: [&str; 5] = [
    "owner_scope_id",
    "context_id",
    "using_scope_id",
    "story_id",
    "scope_id",
];
const CONTENT_ASSET: &str = "content_asset";
/// Danh mục Wiki trong gói Truyện chỉ có loại và mục mà hồ sơ của gói dùng tới.
const CATALOG: &str = "wiki_catalog";
const CATALOG_LISTS: [(&str, &str); 2] = [("types", "type_code"), ("sections", "section_code")];

/// Chủ của một bản ghi, và mục mà nó đi theo khi chủ là Thư viện.
struct Slot {
    /// `None` là Thư viện.
    story: Option<Uuid>,
    item: (String, String),
    /// Gói Truyện có thể mang mục mà thiếu bản ghi phụ này, nên vắng mặt không có nghĩa là đã xóa.
    loose: bool,
}

/// Tra chủ trong chính gói chứa bản ghi.
struct Owners {
    library: Option<Uuid>,
    /// Phạm vi của ngữ cảnh, đối tượng và bản ghi có khóa riêng.
    scopes: BTreeMap<Uuid, Uuid>,
    /// Doc của phiên bản, mốc, neo.
    docs: BTreeMap<Uuid, Uuid>,
}

impl Owners {
    fn read<'a>(records: impl Iterator<Item = &'a Value> + Clone) -> Self {
        let mut owners = Self {
            library: None,
            scopes: BTreeMap::new(),
            docs: BTreeMap::new(),
        };
        for record in records.clone() {
            match record["kind"].as_str() {
                Some("library") => owners.library = record_uuid(record, "id"),
                Some("context") => {
                    if let (Some(id), Some(scope)) =
                        (record_uuid(record, "id"), record_uuid(record, "scope_id"))
                    {
                        owners.scopes.insert(id, scope);
                    }
                }
                Some("scope") => {
                    if let Some(id) = record_uuid(record, "scope_id") {
                        owners.scopes.insert(id, id);
                    }
                }
                Some("doc_version" | "doc_revision" | "text_anchor") => {
                    if let (Some(id), Some(doc)) = (own_id(record), record_uuid(record, "doc_id")) {
                        owners.docs.insert(id, doc);
                    }
                }
                _ => {}
            }
        }
        // Cha có thể đứng sau con, nên nối dần tới khi không còn bản ghi nào tìm thêm được chủ.
        let mut pending: Vec<&Value> = records
            .filter(|record| record["kind"] != "context" && record["kind"] != "scope")
            .collect();
        loop {
            let before = pending.len();
            pending.retain(|record| {
                let Some(id) = own_id(record) else {
                    return false;
                };
                let Some(scope) = owners.scope(record) else {
                    return true;
                };
                owners.scopes.entry(id).or_insert(scope);
                false
            });
            if pending.len() == before {
                return owners;
            }
        }
    }

    fn doc(&self, record: &Value) -> Option<Uuid> {
        record_uuid(record, "doc_id").or_else(|| {
            ["version_id", "revision_id", "anchor_id"]
                .into_iter()
                .filter_map(|field| record_uuid(record, field))
                .find_map(|id| self.docs.get(&id).copied())
        })
    }

    fn scope(&self, record: &Value) -> Option<Uuid> {
        let known = |id: Uuid| self.scopes.get(&id).copied();
        let direct = |field: &str| {
            let id = record_uuid(record, field)?;
            if field == "context_id" {
                known(id)
            } else {
                Some(id)
            }
        };
        match record["kind"].as_str()? {
            "story" | "library" => return record_uuid(record, "id"),
            kind if follows_document(kind) => {
                if let Some(scope) = self.doc(record).and_then(known) {
                    return Some(scope);
                }
            }
            _ => {}
        }
        SCOPES.into_iter().find_map(direct).or_else(|| {
            PARENTS
                .into_iter()
                .chain(["doc_id"])
                .filter_map(|field| record_uuid(record, field))
                .find_map(known)
        })
    }

    fn slot(&self, record: &Value) -> Slot {
        let kind = record["kind"].as_str().unwrap_or_default();
        let story = self
            .scope(record)
            .filter(|scope| Some(*scope) != self.library);
        // Mục nhận ra theo cả loại: gói hỏng dùng lại ID của mục khác loại thì phép kiểm phải thấy
        // cả hai, không được âm thầm thay mục đang có.
        let own = own_id(record);
        let (space, id) = match kind {
            _ if follows_document(kind) => ("doc", self.doc(record)),
            // Dòng sổ của phiên bản đã bỏ đi theo Doc của nó.
            "object" => match own.and_then(|id| self.docs.get(&id)) {
                Some(doc) => ("doc", Some(*doc)),
                None => (record["object_kind"].as_str().unwrap_or_default(), own),
            },
            "asset_version" => ("asset", record_uuid(record, "asset_id")),
            "archive_op_item" => ("archive_op", record_uuid(record, "op_id")),
            "format_role_rule" => ("format_role_set", record_uuid(record, "set_id")),
            "asset_use" => (kind, record_uuid(record, "target_id")),
            "provenance" => (kind, record_uuid(record, "dest_object_id")),
            _ => (kind, own),
        };
        Slot {
            story,
            // Thiết lập và các dòng khóa ghép không có ID: chính bản ghi là khóa của nó.
            item: (
                space.to_owned(),
                id.map_or_else(|| record.to_string(), |id| id.to_string()),
            ),
            loose: matches!(kind, "asset_use" | "provenance" | CONTENT_ASSET),
        }
    }

    /// Truyện của một ngữ cảnh đã biết; `Some(None)` là ngữ cảnh Thư viện.
    fn story_of(&self, context: Uuid) -> Option<Option<Uuid>> {
        let scope = self.scopes.get(&context)?;
        Some(Some(*scope).filter(|scope| Some(*scope) != self.library))
    }
}

/// Bản ghi nền chỉ có nghĩa cùng Doc của nó.
fn follows_document(kind: &str) -> bool {
    matches!(
        kind,
        "doc_version"
            | "doc_revision"
            | "doc_head"
            | "doc_version_tip"
            | "doc_placement"
            | "chapter_doc"
            | "doc_checkpoint"
            | "doc_pin"
            | "text_anchor"
            | "anchor_revision"
            | "doc_note"
            | "relation_evidence"
    )
}

fn own_id(record: &Value) -> Option<Uuid> {
    record_uuid(record, record_id_field(record["kind"].as_str()?))
}

fn is_auto_revision(record: &Value) -> bool {
    record["kind"] == "doc_revision" && record["save_kind"] == "auto"
}

/// Khóa nhận ra cùng một bản ghi ở hai gói.
fn identity(record: &Value) -> Option<(String, Uuid)> {
    Some((record["kind"].as_str()?.to_owned(), own_id(record)?))
}

/// Bộ đang ghép. `None` ở tên codec là bản ghi nền.
pub(super) struct Merged {
    package: RestorePackage,
    records: Vec<(Option<String>, Value)>,
    /// Ảnh theo mã băm, kèm thư mục gói có tệp đó.
    assets: BTreeMap<String, (PathBuf, PackageFile)>,
}

/// Bộ đã ghép và nơi lấy từng ảnh.
pub(super) struct MergedSource {
    pub package: RestorePackage,
    pub assets: Vec<(PathBuf, PackageFile)>,
}

fn take_records(package: &mut RestorePackage) -> Vec<(Option<String>, Value)> {
    let core = std::mem::take(&mut package.package.records)
        .into_iter()
        .map(|record| (None, record));
    let modules = std::mem::take(&mut package.module_records);
    core.chain(modules.into_iter().flat_map(|(name, records)| {
        records
            .into_iter()
            .map(move |record| (Some(name.clone()), record))
    }))
    .collect()
}

fn asset_files(
    package: &RestorePackage,
    directory: &Path,
) -> impl Iterator<Item = (String, (PathBuf, PackageFile))> {
    package
        .package
        .manifest
        .files
        .iter()
        .filter(|entry| entry.kind == PackageFileKind::Asset)
        .map(|entry| {
            let place = (directory.to_path_buf(), entry.clone());
            (entry.sha256.clone(), place)
        })
}

fn values(records: &[(Option<String>, Value)]) -> impl Iterator<Item = &Value> + Clone {
    records.iter().map(|(_, record)| record)
}

impl Merged {
    pub(super) fn new(mut library: RestorePackage, directory: &Path) -> Self {
        Self {
            assets: asset_files(&library, directory).collect(),
            records: take_records(&mut library),
            package: library,
        }
    }

    /// Lấy một gói chụp sau mọi gói đã ghép. Phần của Truyện đó thay trọn; mục Thư viện có
    /// trong gói thay bản cũ, trừ chỗ dùng ở Truyện khác.
    pub(super) fn apply(&mut self, mut newer: RestorePackage, directory: &Path) {
        let scope = newer.package.manifest.scope;
        let story = match scope {
            PackageScope::Story(id) => Some(id),
            PackageScope::LibraryItem(_) | PackageScope::Library => None,
        };
        for (hash, place) in asset_files(&newer, directory) {
            self.assets.entry(hash).or_insert(place);
        }
        let incoming = take_records(&mut newer);
        let old = Owners::read(values(&self.records));
        let new = Owners::read(values(&incoming));

        // Doc của Truyện khác chỉ đi theo làm nguồn dịch, không làm chủ.
        let mut taken = Vec::new();
        let mut items = BTreeSet::new();
        let mut identities = BTreeSet::new();
        for (codec, record) in incoming {
            let slot = new.slot(&record);
            if slot.story.is_some() && slot.story != story && record["kind"] != CONTENT_ASSET {
                continue;
            }
            if !slot.loose {
                items.insert(slot.item);
            }
            identities.extend(identity(&record));
            taken.push((codec, record));
        }

        let mut replaced = BTreeMap::new();
        let mut history = Vec::new();
        for (codec, mut record) in std::mem::take(&mut self.records) {
            let slot = old.slot(&record);
            let known = identity(&record);
            // Mốc cũ còn giữ có thể vẫn dùng ảnh; `finish` bỏ dòng nào không còn ai nhắc tới.
            if record["kind"] == CONTENT_ASSET {
                self.records.push((codec, record));
                continue;
            }
            let mine = slot.story.is_some() && slot.story == story;
            // Bản ghi phụ của mục Thư viện chỉ nhường cho chính nó ở gói mới, hoặc khi mục
            // đã thành của Truyện: lúc đó gói Truyện mang đủ.
            let moved = slot.loose
                && Uuid::parse_str(&slot.item.1)
                    .ok()
                    .and_then(|id| new.scopes.get(&id))
                    .is_some_and(|scope| Some(*scope) == story);
            let gone = if slot.loose {
                moved || known.as_ref().is_some_and(|key| identities.contains(key))
            } else {
                items.contains(&slot.item)
            };
            if mine || gone {
                if is_auto_revision(&record) {
                    history.push(record);
                } else if slot.story.is_none()
                    && let Some(key) = known
                {
                    replaced.insert(key, record);
                }
                continue;
            }
            if slot.story.is_none()
                && let Some(story) = story
            {
                // Truyện này không còn dùng mục đó, nên chỗ dùng cũ của nó cũng không còn.
                keep_elements(&mut record, |context| {
                    old.story_of(context) != Some(Some(story))
                });
            }
            self.records.push((codec, record));
        }
        for (codec, mut record) in taken {
            if let Some(previous) = identity(&record).and_then(|key| replaced.remove(&key)) {
                carry_elsewhere(&mut record, &previous, [&old, &new], story);
                if record["kind"] == CATALOG {
                    unite_catalog(&mut record, &previous);
                }
            }
            self.records.push((codec, record));
        }
        self.restore_history(history);

        for (key, content) in newer.package.content {
            self.package.package.content.entry(key).or_insert(content);
        }
        let manifest = &mut self.package.package.manifest;
        manifest.snapshot_commit_seq = manifest
            .snapshot_commit_seq
            .max(newer.package.manifest.snapshot_commit_seq);
        let unsupported = &mut self.package.package.unsupported_codecs;
        unsupported.extend(newer.package.unsupported_codecs);
        unsupported.sort();
        unsupported.dedup();
    }

    /// Gói Truyện tự động lược bớt mốc `auto`. Mốc nào gói trước còn giữ thì vẫn giữ, miễn Doc,
    /// phiên bản và ngữ cảnh của nó còn đó, và hai gói cùng ghi thứ tự.
    fn restore_history(&mut self, history: Vec<Value>) {
        if history.is_empty() {
            return;
        }
        let mut present = BTreeSet::new();
        let mut sequences = BTreeSet::new();
        let mut unordered = BTreeSet::new();
        for record in values(&self.records) {
            match record["kind"].as_str() {
                Some("doc" | "doc_version" | "context") => present.extend(own_id(record)),
                Some("doc_revision") => {
                    present.extend(own_id(record));
                    let doc = record_uuid(record, "doc_id");
                    if let Some(seq) = record["write_seq"].as_i64() {
                        sequences.insert((doc, seq));
                    } else {
                        unordered.insert(doc);
                    }
                }
                _ => {}
            }
        }
        for record in history {
            let doc = record_uuid(&record, "doc_id");
            let placed = ["doc_id", "version_id", "context_id"]
                .into_iter()
                .all(|field| record_uuid(&record, field).is_some_and(|id| present.contains(&id)));
            let known = own_id(&record).is_none_or(|id| present.contains(&id));
            let Some(seq) = record["write_seq"].as_i64() else {
                continue;
            };
            if placed && !known && !unordered.contains(&doc) && sequences.insert((doc, seq)) {
                self.records.push((None, record));
            }
        }
    }

    /// Bỏ thứ không còn ai nhắc tới, rồi trả bộ bản ghi cho phép kiểm và lượt dựng.
    pub(super) fn finish(mut self) -> MergedSource {
        self.settle_archive();
        self.settle_references();

        let mut keys = BTreeSet::new();
        let mut hashes = BTreeSet::new();
        let mut asset_ids = BTreeSet::new();
        for record in values(&self.records) {
            match record["kind"].as_str() {
                Some("doc_revision") => {
                    keys.extend(record["content_key"].as_str().map(str::to_owned));
                }
                Some("asset" | "asset_version") => {
                    hashes.extend(record["sha256"].as_str().map(str::to_owned));
                    if record["kind"] == "asset" {
                        asset_ids.extend(own_id(record));
                    }
                }
                _ => {}
            }
        }
        let mut linked = BTreeSet::new();
        self.records.retain(|(_, record)| {
            if record["kind"] != CONTENT_ASSET {
                return true;
            }
            let key = record["content_key"].as_str().unwrap_or_default();
            let asset = record_uuid(record, "asset_id");
            keys.contains(key)
                && asset.is_some_and(|id| asset_ids.contains(&id))
                && linked.insert((key.to_owned(), asset))
        });
        self.package
            .package
            .content
            .retain(|key, _| keys.contains(key));
        let assets: Vec<_> = self
            .assets
            .into_iter()
            .filter(|(hash, _)| hashes.contains(hash))
            .map(|(_, place)| place)
            .collect();
        self.package.package.manifest.files =
            assets.iter().map(|(_, entry)| entry.clone()).collect();
        for (codec, record) in self.records {
            match codec {
                Some(name) => self
                    .package
                    .module_records
                    .entry(name)
                    .or_default()
                    .push(record),
                None => self.package.package.records.push(record),
            }
        }
        MergedSource {
            package: self.package,
            assets,
        }
    }

    /// Thao tác Lưu trữ chỉ còn nghĩa khi còn mục nó đang giữ.
    fn settle_archive(&mut self) {
        let mut ledger = BTreeSet::new();
        let mut holding = BTreeSet::new();
        for record in values(&self.records) {
            if record["kind"] == "object" {
                ledger.extend(own_id(record));
                holding.extend(record_uuid(record, "archive_op_id"));
            }
        }
        self.records.retain(|(_, record)| {
            let holds = || record_uuid(record, "op_id").is_some_and(|op| holding.contains(&op));
            match record["kind"].as_str() {
                Some("archive_op") => holds(),
                Some("archive_op_item") => {
                    holds()
                        && record_uuid(record, "object_id").is_some_and(|id| ledger.contains(&id))
                }
                _ => true,
            }
        });
    }

    /// Dấu «ngoài gói» của liên kết trong hồ sơ tính theo gói lẻ, nên tính lại theo cả bộ.
    fn settle_references(&mut self) {
        let present: BTreeSet<_> = values(&self.records).filter_map(identity).collect();
        for (codec, record) in &mut self.records {
            if codec.is_some() {
                settle_states(record, &present);
            }
        }
    }
}

fn settle_states(value: &mut Value, present: &BTreeSet<(String, Uuid)>) {
    match value {
        Value::Array(items) => {
            for item in items {
                settle_states(item, present);
            }
        }
        Value::Object(_) => {
            let target = record_uuid(value, "target_id")
                .zip(value["target_kind"].as_str())
                .map(|(id, kind)| (kind.to_owned(), id));
            if let Some(target) = target {
                let found = present.contains(&target);
                if value["state"] == "outside_package" && found {
                    value["state"] = "in_package".into();
                } else if value["state"] == "in_package" && !found {
                    value["state"] = "outside_package".into();
                }
            }
            if let Some(fields) = value.as_object_mut() {
                for (_, field) in fields {
                    settle_states(field, present);
                }
            }
        }
        _ => {}
    }
}

/// Danh sách mà mỗi phần tử thuộc một ngữ cảnh, như chỗ dùng của ý hay chỗ xếp của hồ sơ.
fn scoped_lists(record: &Map<String, Value>) -> Vec<String> {
    record
        .iter()
        .filter(|(_, value)| {
            value
                .as_array()
                .and_then(|items| items.first())
                .is_some_and(|item| item.get("context_id").is_some())
        })
        .map(|(field, _)| field.clone())
        .collect()
}

fn keep_elements(record: &mut Value, keep: impl Fn(Uuid) -> bool) {
    let Some(fields) = record.as_object_mut() else {
        return;
    };
    for field in scoped_lists(fields) {
        if let Some(items) = fields.get_mut(&field).and_then(Value::as_array_mut) {
            items.retain(|item| record_uuid(item, "context_id").is_none_or(&keep));
        }
    }
}

/// Mục Thư viện: phần chung theo gói mới, chỗ dùng ngoài phạm vi của gói (Truyện khác, hay bản thảo độc lập khi
/// gói là của một Truyện) theo bộ đã ghép trước đó. Đích đã vào chính Truyện này thì gói mới mang chỗ dùng của nó.
fn carry_elsewhere(
    record: &mut Value,
    previous: &Value,
    [old, new]: [&Owners; 2],
    story: Option<Uuid>,
) {
    let elsewhere = |context: Uuid| old.story_of(context).is_some_and(|owner| owner != story);
    let moved_in = |item: &Value| {
        record_uuid(item, "target_id")
            .and_then(|id| new.scopes.get(&id))
            .is_some_and(|scope| Some(*scope) == story)
    };
    keep_elements(record, |context| !elsewhere(context));
    let (Some(fields), Some(before)) = (record.as_object_mut(), previous.as_object()) else {
        return;
    };
    for field in scoped_lists(before) {
        let Some(items) = before[&field].as_array() else {
            continue;
        };
        let kept = items.iter().filter(|item| {
            record_uuid(item, "context_id").is_some_and(elsewhere) && !moved_in(item)
        });
        if let Some(target) = fields.get_mut(&field).and_then(Value::as_array_mut) {
            target.extend(kept.cloned());
        }
    }
}

fn unite_catalog(record: &mut Value, previous: &Value) {
    for (field, key) in CATALOG_LISTS {
        let Some(before) = previous[field].as_array() else {
            continue;
        };
        if let Some(items) = record[field].as_array_mut() {
            let codes: BTreeSet<_> = items.iter().map(|item| item[key].to_string()).collect();
            let missing = before
                .iter()
                .filter(|item| !codes.contains(&item[key].to_string()));
            items.extend(missing.cloned());
        }
    }
    if let Some(before) = previous["outside_profile_ids"].as_array()
        && let Some(items) = record["outside_profile_ids"].as_array_mut()
    {
        for id in before {
            if !items.contains(id) {
                items.push(id.clone());
            }
        }
    }
}
