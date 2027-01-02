//! Nghiệm thu P-M94: đưa ý vào hồ sơ trong một giao dịch và đọc lại theo ý.
//! Bộ thử của M2 không gọi M1, nên ý ở đây chỉ gồm hàng sổ đối tượng và Doc nội dung;
//! ca chạy cùng M1 thật ở `crates/lilikan-core/tests/idea_adoption.rs`.

use rusqlite::{params, types::Value};
use serde_json::json;
use uuid::Uuid;

use super::{TestDirectory, sample_vault, set_wiki_level};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, LibraryId, OpId, StoryId},
    },
    contracts::{
        fixture::FixtureProvider,
        wiki::v1::{
            AnchorAttachment, IdeaAdoption, IdeaAdoptionsRequest, ProfileGetRequest, WikiProvider,
        },
    },
    foundation::{
        n1_vault::{
            archive::{self, ArchiveOperation},
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq,
            anchor::{AnchorSaveHook, Boundary},
            body, create_doc,
        },
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        AdoptIdea, AdoptedField, AdoptedIdea, AdoptionSource, AdoptionTarget, FieldMode, IdeaPart,
        SeenDoc, WikiAnchorSave, WikiReadProvider, adopt_idea,
        catalog::initialize_scope,
        definition::{NewDefinition, ValueKind, create_definition},
        lifecycle::{merge_profiles, purge_profile, undo_merge},
        profile::{NewProfile, archive_profile, create_profile, get_profile},
        scope::reference_profile,
        section::{add_catalog_section, list_sections},
        value::{AttributeValue, SetAttribute, get_attribute, set_attribute},
    },
};

mod removal;

const QUOTE: &str = "Ông Sáu giấu thư vì sợ Hạnh bỏ đi";
const BODY: &str = "Mưa. Ông Sáu giấu thư vì sợ Hạnh bỏ đi. Hết.";
const NOW: i64 = 100;
const SECRET: &str = "secret";
const KNOWS: &str = "knows";

struct Case {
    dir: TestDirectory,
    vault: Vault,
    library: Uuid,
    story: Uuid,
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.into())
}

fn part_of(body: &str, quote: &str) -> IdeaPart {
    let start = body[..body.find(quote).unwrap()].chars().count() as i64;
    let boundary = |offset| Boundary {
        paragraph_id: "p0".into(),
        offset,
    };
    IdeaPart {
        start: boundary(start),
        end: boundary(start + quote.chars().count() as i64),
    }
}

fn code<T>(result: Result<T, AppError>) -> String {
    result.err().expect("operation must fail").code
}

/// Mã lỗi, tên trường và lý do.
fn field_error<T>(result: Result<T, AppError>) -> (String, String, String) {
    let error = result.err().expect("operation must fail");
    let field = error.fields.unwrap().remove(0);
    (error.code, field.field, field.reason_key)
}

fn triple(code: &str, field: &str, reason: &str) -> (String, String, String) {
    (code.into(), field.into(), reason.into())
}

impl Case {
    fn new() -> Self {
        let dir = TestDirectory::new();
        let vault = dir.open();
        let mut case = Self {
            dir,
            vault,
            library: Uuid::nil(),
            story: Uuid::nil(),
        };
        // Kho mới chưa có Thư viện; N2 tạo cùng Truyện đầu tiên.
        case.story = case.add_story();
        case.library = case
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                    [],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap();
        case.enable(ScopeTarget::Library(LibraryId(case.library)), case.library);
        case
    }

    fn add_story(&self) -> Uuid {
        let story = lib_story_create(&self.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        self.enable(ScopeTarget::Story(story), story.0);
        story.0
    }

    fn enable(&self, target: ScopeTarget, scope: Uuid) {
        set_wiki_level(&self.vault, target, ModuleLevel::Basic);
        initialize_scope(&self.vault, scope, 2).unwrap();
        for (code, kind) in [(SECRET, ValueKind::Text), (KNOWS, ValueKind::Ref)] {
            create_definition(
                &self.vault,
                scope,
                &NewDefinition {
                    code,
                    name: code,
                    kind,
                    unit: None,
                    time_varying: false,
                    sort: 9,
                },
                &[],
                2,
            )
            .unwrap();
        }
    }

    fn profile(&self, scope_id: Uuid, title: &str) -> Uuid {
        create_profile(
            &self.vault,
            &NewProfile {
                op_id: OpId::new(),
                scope_id,
                title,
                type_codes: &["character"],
            },
            3,
        )
        .unwrap()
    }

    fn context(&self, scope: Uuid) -> ContextId {
        self.vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT context_id FROM contexts
                     WHERE scope_id = ?1 AND context_kind IN ('main', 'library')",
                    [scope.as_bytes()],
                    |row| row.get(0).map(ContextId::from_bytes),
                )?)
            })
            .unwrap()
    }

    /// Ý chỉ có tiêu đề.
    fn bare_idea(&self, scope: Uuid) -> AdoptionSource {
        let idea_id = Uuid::new_v4();
        self.vault
            .write(DbFile::Workspace, |tx| {
                create_object(tx, idea_id, "idea", Some(scope), 3)
            })
            .unwrap();
        AdoptionSource {
            idea_id,
            doc: None,
            part: None,
        }
    }

    fn idea(&self, scope: Uuid, content: &str) -> AdoptionSource {
        let mut source = self.bare_idea(scope);
        let context_id = self.context(scope);
        let doc = self
            .vault
            .write(DbFile::Workspace, |tx| {
                let doc_id = create_doc(
                    tx,
                    EdDocCreateReq {
                        op_id: OpId::new(),
                        context_id,
                        volume_id: None,
                        title: String::new(),
                        doc_kind: DocKind::Body,
                        language_tag: "vi".into(),
                    },
                )?
                .doc_id;
                let target = DocTarget { context_id, doc_id };
                Ok(SeenDoc {
                    doc_id,
                    revision_id: body::read(tx, target)?.revision_id,
                })
            })
            .unwrap();
        source.doc = Some(doc);
        source.doc = Some(self.edit(scope, &source, content, &[]));
        source
    }

    fn edit(
        &self,
        scope: Uuid,
        source: &AdoptionSource,
        content: &str,
        hooks: &[&dyn AnchorSaveHook],
    ) -> SeenDoc {
        let doc = source.doc.unwrap();
        let target = DocTarget {
            context_id: self.context(scope),
            doc_id: doc.doc_id,
        };
        let tree = json!({"type": "doc", "content": [{
            "type": "paragraph", "attrs": {"id": "p0"},
            "content": [{"type": "text", "text": content}],
        }]});
        let revision_id = self
            .vault
            .write(DbFile::Workspace, |tx| {
                let head = body::read(tx, target)?.revision_id;
                body::save(tx, target, OpId::new(), head, tree, hooks, 50)
            })
            .unwrap();
        SeenDoc { revision_id, ..doc }
    }

    fn quoted_idea(&self, scope: Uuid) -> AdoptionSource {
        let mut source = self.idea(scope, BODY);
        source.part = Some(part_of(BODY, QUOTE));
        source
    }

    fn adopt(
        &self,
        op_id: OpId,
        source: &AdoptionSource,
        profile_id: Uuid,
        fields: &[AdoptedField<'_>],
    ) -> Result<AdoptedIdea, AppError> {
        adopt_idea(
            &self.vault,
            &AdoptIdea {
                op_id,
                source,
                target: AdoptionTarget::Existing { profile_id },
                fields,
                aliases: &[],
            },
            NOW,
        )
    }

    fn adopt_field(
        &self,
        profile_id: Uuid,
        field: AdoptedField<'_>,
    ) -> Result<AdoptedIdea, AppError> {
        self.adopt(
            OpId::new(),
            &self.idea(self.story, BODY),
            profile_id,
            &[field],
        )
    }

    fn seed(&self, id: Uuid, profile_id: Uuid, code: &str, value: &AttributeValue) {
        if !list_sections(&self.vault, profile_id, true)
            .unwrap()
            .iter()
            .any(|section| section.code == "overview")
        {
            add_catalog_section(&self.vault, profile_id, "overview", 0).unwrap();
        }
        set_attribute(
            &self.vault,
            &SetAttribute {
                id,
                profile_id,
                section_code: "overview",
                attribute_code: code,
                position: 0,
                value,
            },
            4,
        )
        .unwrap();
    }

    fn value(&self, id: Uuid) -> AttributeValue {
        get_attribute(&self.vault, id).unwrap().value
    }

    /// Đọc theo ý, kiểm đầu ra bằng schema của hợp đồng.
    fn read(&self, idea_ids: Vec<Uuid>) -> Result<Vec<IdeaAdoption>, AppError> {
        let result = self.vault.read(DbFile::Workspace, |conn| {
            WikiReadProvider.idea_adoptions(conn, IdeaAdoptionsRequest { idea_ids })
        })?;
        validate(&result);
        Ok(result)
    }

    /// Mọi hàng mà một lượt đưa vào có thể ghi.
    fn dump(&self) -> Vec<(&'static str, Vec<Vec<Value>>)> {
        let conn = self.dir.workspace();
        [
            "objects",
            "wiki_profiles",
            "wiki_profile_types",
            "wiki_names",
            "wiki_sections",
            "wiki_attributes",
            "wiki_attribute_refs",
            "wiki_adoptions",
            "text_anchors",
            "anchor_revisions",
            "scope_shared_refs",
            "core_events",
        ]
        .map(|table| {
            let rows = conn
                .prepare(&format!("SELECT * FROM {table}"))
                .unwrap()
                .query_map([], |row| {
                    (0..row.as_ref().column_count())
                        .map(|index| row.get(index))
                        .collect()
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            (table, rows)
        })
        .into()
    }

    fn count(&self, sql: &str) -> i64 {
        self.dir
            .workspace()
            .query_row(sql, [], |row| row.get(0))
            .unwrap()
    }

    fn archive_idea(&self, idea_id: Uuid) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                archive::archive(tx, &operation(idea_id), &[])
            })
            .unwrap();
    }
}

fn operation(root_object_id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now: 60,
    }
}

fn validate(result: &[IdeaAdoption]) {
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../docs/phat-trien/hop-dong/json/wiki.v1.schema.json"
    ))
    .unwrap();
    let schema = json!({
        "$defs": schema["$defs"],
        "type": "array",
        "items": {"$ref": "#/$defs/IdeaAdoption"},
    });
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(&json!(result))
        .unwrap();
}

fn set(attribute_id: Uuid, value: &AttributeValue) -> AdoptedField<'_> {
    AdoptedField {
        attribute_id,
        section_code: "overview",
        attribute_code: match value {
            AttributeValue::Ref(_) => KNOWS,
            _ => SECRET,
        },
        value,
        mode: FieldMode::Set,
    }
}

fn replace<'a>(
    attribute_id: Uuid,
    seen: &'a AttributeValue,
    value: &'a AttributeValue,
) -> AdoptedField<'a> {
    AdoptedField {
        mode: FieldMode::Replace { seen },
        ..set(attribute_id, value)
    }
}

fn append(attribute_id: Uuid, value: &AttributeValue) -> AdoptedField<'_> {
    AdoptedField {
        mode: FieldMode::Append,
        ..set(attribute_id, value)
    }
}

#[test]
fn creates_a_profile_from_a_whole_idea() {
    // Nghiệm thu P-M94 ca 2 và 17 (vế đầu): hồ sơ mới chưa có mục vẫn nhận trường.
    let case = Case::new();
    let source = case.idea(case.story, BODY);
    let (op_id, attribute_id, value) = (OpId::new(), Uuid::new_v4(), text("sợ mất Hạnh"));
    let adopted = adopt_idea(
        &case.vault,
        &AdoptIdea {
            op_id,
            source: &source,
            target: AdoptionTarget::New {
                scope_id: case.story,
                title: "Ông Sáu",
                type_codes: &["character"],
                summary: Some("Người giấu thư"),
            },
            fields: &[set(attribute_id, &value)],
            aliases: &["ông lái đò", "Ông Lái Đò"],
        },
        NOW,
    )
    .unwrap();

    assert_eq!(adopted.profile_id, op_id.0);
    let profile = get_profile(&case.vault, adopted.profile_id).unwrap();
    assert_eq!(profile.title, "Ông Sáu");
    assert_eq!(profile.type_codes, ["character"]);
    // Hai bí danh chỉ khác chữ hoa chỉ thành một, như add_alias.
    assert_eq!(profile.aliases.len(), 1);
    assert_eq!(case.value(attribute_id), value);
    let card = case
        .vault
        .read(DbFile::Workspace, |conn| {
            WikiReadProvider.profile_get(
                conn,
                ProfileGetRequest {
                    ids: vec![adopted.profile_id],
                },
            )
        })
        .unwrap();
    assert_eq!(card.profiles[0].summary.as_deref(), Some("Người giấu thư"));
    assert_eq!(
        case.read(vec![source.idea_id]).unwrap(),
        [IdeaAdoption {
            idea_id: source.idea_id,
            adoption_id: adopted.adoption_id,
            profile_id: adopted.profile_id,
            adopted_utc_ms: NOW,
            anchor: None,
        }]
    );
    assert_eq!(case.count("SELECT count(*) FROM text_anchors"), 0);
    assert_eq!(
        case.count("SELECT count(*) FROM core_events WHERE event_kind = 'wiki.profile_changed'"),
        1
    );
}

#[test]
fn a_failing_last_write_leaves_nothing_behind() {
    // Nghiệm thu P-M94 ca 3: lỗi ở từng câu ghi cuối, sau khi mọi thứ khác đã ghi.
    let case = Case::new();
    let source = case.quoted_idea(case.story);
    let value = text("sợ mất Hạnh");
    let request = AdoptIdea {
        op_id: OpId::new(),
        source: &source,
        target: AdoptionTarget::New {
            scope_id: case.library,
            title: "Ông Sáu",
            type_codes: &["character"],
            summary: None,
        },
        fields: &[set(Uuid::new_v4(), &value)],
        aliases: &["ông lái đò"],
    };
    let before = case.dump();
    for (table, when) in [
        (
            "core_events",
            "WHEN new.event_kind = 'wiki.profile_changed'",
        ),
        ("wiki_adoptions", ""),
    ] {
        let conn = case.dir.workspace();
        conn.execute_batch(&format!(
            "CREATE TRIGGER fail_last BEFORE INSERT ON {table} {when}
             BEGIN SELECT RAISE(ABORT, 'test last write'); END;"
        ))
        .unwrap();
        let error = adopt_idea(&case.vault, &request, NOW).unwrap_err();
        assert!(error.detail.unwrap().contains("test last write"), "{table}");
        assert_eq!(case.dump(), before, "{table}");
        conn.execute_batch("DROP TRIGGER fail_last").unwrap();
    }
    adopt_idea(&case.vault, &request, NOW).unwrap();
    let written: Vec<_> = case
        .dump()
        .into_iter()
        .zip(before)
        .filter(|(after, before)| after != before)
        .map(|(after, _)| after.0)
        .collect();
    // Lượt thành công chạm mọi bảng trừ đích trỏ, nên so ở trên không bỏ sót bảng nào.
    assert_eq!(written.len(), 11, "{written:?}");
}

#[test]
fn replays_the_same_operation_after_the_world_moved_on() {
    // Nghiệm thu P-M94 ca 4: ý đã sửa, đích đã gộp, Wiki đã tắt giữa hai lượt gửi.
    let case = Case::new();
    let [old, current, other] =
        ["Sáu", "Ông Sáu", "Hạnh"].map(|title| case.profile(case.story, title));
    let source = case.quoted_idea(case.story);
    let op_id = OpId::new();
    let value = text("sợ mất Hạnh");
    let attribute_id = Uuid::new_v4();
    let fields = [set(attribute_id, &value)];
    let first = case.adopt(op_id, &source, old, &fields).unwrap();
    assert_eq!(first.profile_id, old);

    let moved = format!("Đêm ấy. {BODY}");
    case.edit(case.story, &source, &moved, &[&WikiAnchorSave]);
    merge_profiles(&case.vault, OpId::new(), old, current, 70).unwrap();
    set_wiki_level(
        &case.vault,
        ScopeTarget::Story(StoryId(case.story)),
        ModuleLevel::Off,
    );
    case.archive_idea(source.idea_id);
    let before = case.dump();
    for destination in [old, current] {
        assert_eq!(
            case.adopt(op_id, &source, destination, &fields).unwrap(),
            first
        );
    }

    let mut other_part = source.clone();
    other_part.part = Some(part_of(BODY, "Mưa"));
    let mut whole = source.clone();
    whole.part = None;
    let mut other_revision = source.clone();
    other_revision.doc = other_revision.doc.map(|doc| SeenDoc {
        revision_id: Uuid::new_v4(),
        ..doc
    });
    let mut other_idea = source.clone();
    other_idea.idea_id = Uuid::new_v4();
    assert_eq!(
        code(case.adopt(op_id, &source, other, &fields)),
        "conflict.state"
    );
    for changed in [other_part, whole, other_revision, other_idea] {
        assert_eq!(
            code(case.adopt(op_id, &changed, old, &fields)),
            "conflict.state",
            "{changed:?}"
        );
    }
    assert_eq!(case.dump(), before);
}

#[test]
fn a_new_profile_operation_replays_and_never_reuses_an_id() {
    // Nghiệm thu P-M94 ca 4 với hồ sơ mới: ID hồ sơ lấy theo lượt ghi.
    let case = Case::new();
    let source = case.idea(case.story, BODY);
    let adopt = |op_id| {
        adopt_idea(
            &case.vault,
            &AdoptIdea {
                op_id,
                source: &source,
                target: AdoptionTarget::New {
                    scope_id: case.story,
                    title: "Ông Sáu",
                    type_codes: &[],
                    summary: None,
                },
                fields: &[],
                aliases: &[],
            },
            NOW,
        )
    };
    let op_id = OpId::new();
    let first = adopt(op_id).unwrap();
    let before = case.dump();
    assert_eq!(adopt(op_id).unwrap(), first);
    // ID đã thuộc một hồ sơ tạo bằng lượt khác.
    let existing = case.profile(case.story, "Hạnh");
    let with_existing = case.dump();
    assert_ne!(with_existing, before);
    assert_eq!(code(adopt(OpId(existing))), "conflict.state");
    assert_eq!(case.dump(), with_existing);
}

#[test]
fn set_only_fills_an_empty_field() {
    // Nghiệm thu P-M94 ca 5: tính theo mã trường, không theo ID hàng.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let (row, first, second) = (Uuid::new_v4(), text("giấu thư"), text("sợ mất Hạnh"));
    case.adopt_field(profile, set(row, &first)).unwrap();
    assert_eq!(case.value(row), first);

    let before = case.dump();
    for id in [row, Uuid::new_v4()] {
        let source = case.idea(case.story, BODY);
        let clean = case.dump();
        assert_eq!(
            field_error(case.adopt(OpId::new(), &source, profile, &[set(id, &second)])),
            triple("input.invalid", "fields.secret", "exists")
        );
        assert_eq!(case.dump(), clean);
    }
    // Trùng giá trị thì nhận mà không thêm hay sửa hàng nào của trường.
    case.adopt_field(profile, set(Uuid::new_v4(), &first))
        .unwrap();
    let attributes = |dump: Vec<(&'static str, Vec<Vec<Value>>)>| {
        dump.into_iter()
            .find(|(table, _)| *table == "wiki_attributes")
            .unwrap()
    };
    assert_eq!(attributes(case.dump()), attributes(before));
}

#[test]
fn replace_needs_the_value_the_author_saw() {
    // Nghiệm thu P-M94 ca 6: giá trị đã đổi, hàng đã bị gỡ; ca 5 vế nhận giá trị trùng.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let row = Uuid::new_v4();
    let [current, stale, new] = ["hiện nay", "đã xem", "mới"].map(text);
    case.seed(row, profile, SECRET, &current);
    let source = case.idea(case.story, BODY);
    let before = case.dump();
    for field in [
        replace(row, &stale, &new),
        replace(Uuid::new_v4(), &current, &new),
    ] {
        assert_eq!(
            field_error(case.adopt(OpId::new(), &source, profile, &[field])),
            triple("conflict.stale", "fields.secret", "invalid")
        );
        assert_eq!(case.dump(), before);
    }
    case.adopt(
        OpId::new(),
        &source,
        profile,
        &[replace(row, &stale, &current)],
    )
    .unwrap();
    assert_eq!(case.value(row), current);
    case.adopt(
        OpId::new(),
        &source,
        profile,
        &[replace(row, &current, &new)],
    )
    .unwrap();
    assert_eq!(case.value(row), new);
}

#[test]
fn append_keeps_the_profiles_already_there() {
    // Nghiệm thu P-M94 ca 7: giữ Hạnh, thêm Bến Gió; đích cũ đã gộp không thành đích thứ hai.
    let case = Case::new();
    let [profile, hanh, place, old_hanh] =
        ["Ông Sáu", "Hạnh", "Bến Gió", "Hạnh nhỏ"].map(|title| case.profile(case.story, title));
    let row = Uuid::new_v4();
    case.seed(row, profile, KNOWS, &AttributeValue::Ref(vec![hanh]));
    merge_profiles(&case.vault, OpId::new(), old_hanh, hanh, 5).unwrap();

    let added = AttributeValue::Ref(vec![place, old_hanh]);
    case.adopt_field(profile, append(row, &added)).unwrap();
    assert_eq!(case.value(row), AttributeValue::Ref(vec![hanh, place]));

    let secret = text("giấu thư");
    assert_eq!(
        field_error(case.adopt_field(profile, append(Uuid::new_v4(), &secret))),
        triple("input.invalid", "fields.secret", "invalid")
    );
    // Hàng mới khi trường đã có hàng khác thì không rõ bổ sung vào đâu.
    assert_eq!(
        field_error(case.adopt_field(profile, append(Uuid::new_v4(), &added))),
        triple("input.invalid", "fields.knows", "exists")
    );
    let empty = Uuid::new_v4();
    case.adopt_field(hanh, append(empty, &AttributeValue::Ref(vec![place])))
        .unwrap();
    assert_eq!(case.value(empty), AttributeValue::Ref(vec![place]));
}

#[test]
fn follows_a_merged_target_and_refuses_an_archived_one() {
    // Nghiệm thu P-M94 ca 8 và 13.
    let case = Case::new();
    let [old, current] = ["Sáu", "Ông Sáu"].map(|title| case.profile(case.story, title));
    let source = case.idea(case.story, BODY);
    let profiles = |case: &Case| -> Vec<Uuid> {
        case.read(vec![source.idea_id])
            .unwrap()
            .iter()
            .map(|item| item.profile_id)
            .collect()
    };
    case.adopt(OpId::new(), &source, old, &[]).unwrap();
    let merge = merge_profiles(&case.vault, OpId::new(), old, current, 70).unwrap();
    assert_eq!(profiles(&case), [current]);
    let adopted = case.adopt(OpId::new(), &source, old, &[]).unwrap();
    assert_eq!(adopted.profile_id, current);
    undo_merge(&case.vault, merge, 71).unwrap();
    let mut after_undo = profiles(&case);
    after_undo.sort_unstable();
    let mut expected = vec![old, current];
    expected.sort_unstable();
    assert_eq!(after_undo, expected);

    archive_profile(&case.vault, &operation(current)).unwrap();
    let before = case.dump();
    assert_eq!(
        code(case.adopt(OpId::new(), &source, current, &[])),
        "notfound.archived"
    );
    assert_eq!(case.dump(), before);
    // Hồ sơ Lưu trữ sau khi đưa vào thì lượt vẫn còn; xóa vĩnh viễn thì hết.
    assert_eq!(profiles(&case).len(), 2);
    purge_profile(&case.vault, &operation(current)).unwrap();
    assert_eq!(profiles(&case), [old]);
}

#[test]
fn a_purged_merge_target_hides_the_adoptions_of_its_sources() {
    // Nghiệm thu P-M94, Bất biến 7: hàng của hồ sơ nguồn còn, nhưng đích không còn.
    let case = Case::new();
    let [old, current] = ["Sáu", "Ông Sáu"].map(|title| case.profile(case.story, title));
    let source = case.idea(case.story, BODY);
    case.adopt(OpId::new(), &source, old, &[]).unwrap();
    merge_profiles(&case.vault, OpId::new(), old, current, 70).unwrap();
    archive_profile(&case.vault, &operation(current)).unwrap();
    purge_profile(&case.vault, &operation(current)).unwrap();
    assert_eq!(case.count("SELECT count(*) FROM wiki_adoptions"), 1);
    assert_eq!(case.read(vec![source.idea_id]).unwrap(), []);
}

#[test]
fn refuses_an_idea_that_changed_since_it_was_read() {
    // Nghiệm thu P-M94 ca 9: vùng chọn và cả ý trên revision cũ.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let quoted = case.quoted_idea(case.story);
    case.edit(case.story, &quoted, "Đã viết lại.", &[]);
    let mut whole = quoted.clone();
    whole.part = None;
    let before = case.dump();
    for source in [quoted, whole] {
        assert_eq!(
            code(case.adopt(OpId::new(), &source, profile, &[])),
            "conflict.stale"
        );
    }
    assert_eq!(case.dump(), before);
}

#[test]
fn the_source_anchor_follows_its_sentence_until_it_is_deleted() {
    // Nghiệm thu P-M94 ca 10, ở ý của Truyện và của Thư viện.
    let case = Case::new();
    for scope in [case.story, case.library] {
        let profile = case.profile(scope, "Ông Sáu");
        let source = case.quoted_idea(scope);
        case.adopt(OpId::new(), &source, profile, &[]).unwrap();
        let read = || {
            let [item] = <[_; 1]>::try_from(case.read(vec![source.idea_id]).unwrap()).unwrap();
            assert_eq!(item.profile_id, profile);
            item.anchor.unwrap()
        };
        let first = read();
        assert_eq!(first.attachment, AnchorAttachment::Exact);
        let span = first.span.unwrap();
        assert_eq!((span.start.offset, span.end.offset), (5, 38));
        assert_eq!(span.revision_id, source.doc.unwrap().revision_id);

        let moved = case.edit(
            scope,
            &source,
            &format!("Đêm ấy. {BODY}"),
            &[&WikiAnchorSave],
        );
        let second = read();
        assert_eq!(second.anchor_id, first.anchor_id);
        assert_eq!(second.attachment, AnchorAttachment::Relinked);
        let span = second.span.unwrap();
        assert_eq!((span.start.offset, span.end.offset), (13, 46));
        assert_eq!(span.revision_id, moved.revision_id);

        case.edit(scope, &source, "Mưa. Hết.", &[&WikiAnchorSave]);
        let lost = read();
        assert_eq!(lost.attachment, AnchorAttachment::Lost);
        assert_eq!(lost.span, None);
    }
    // Hai câu y hệt: không đoán câu nào.
    let profile = case.profile(case.story, "Sáu");
    let source = case.quoted_idea(case.story);
    case.adopt(OpId::new(), &source, profile, &[]).unwrap();
    case.edit(
        case.story,
        &source,
        &format!("{QUOTE}. Rồi {QUOTE}. Lại {QUOTE}."),
        &[&WikiAnchorSave],
    );
    let read = case.read(vec![source.idea_id]).unwrap();
    assert_eq!(
        read[0].anchor.as_ref().unwrap().attachment,
        AnchorAttachment::Lost
    );
}

#[test]
fn an_idea_can_be_adopted_more_than_once() {
    // Nghiệm thu P-M94 ca 11: hai hồ sơ, rồi cùng câu vào cùng hồ sơ hai lần.
    let case = Case::new();
    let [first, second] = ["Ông Sáu", "Hạnh"].map(|title| case.profile(case.story, title));
    let source = case.quoted_idea(case.story);
    for profile in [first, second, second] {
        case.adopt(OpId::new(), &source, profile, &[]).unwrap();
    }
    let read = case.read(vec![source.idea_id, source.idea_id]).unwrap();
    assert_eq!(read.len(), 3);
    assert_eq!(
        read.iter().filter(|item| item.profile_id == second).count(),
        2
    );
}

#[test]
fn keeps_ideas_and_profiles_in_compatible_scopes() {
    // Nghiệm thu P-M94 ca 12, cho cả hồ sơ có sẵn và hồ sơ mới.
    let case = Case::new();
    let other_story = case.add_story();
    let from_library = case.idea(case.library, BODY);
    let from_story = case.idea(case.story, BODY);
    let target = case.profile(case.story, "Ông Sáu");
    let foreign = case.profile(other_story, "Ông Sáu");
    let before = case.dump();
    for (source, profile_id, scope_id) in [
        (&from_library, target, case.story),
        (&from_story, foreign, other_story),
    ] {
        for target in [
            AdoptionTarget::Existing { profile_id },
            AdoptionTarget::New {
                scope_id,
                title: "Mới",
                type_codes: &[],
                summary: None,
            },
        ] {
            let request = AdoptIdea {
                op_id: OpId::new(),
                source,
                target,
                fields: &[],
                aliases: &[],
            };
            assert_eq!(
                field_error(adopt_idea(&case.vault, &request, NOW)),
                triple("input.invalid", "destination", "invalid")
            );
        }
    }
    assert_eq!(case.dump(), before);
}

#[test]
fn a_disabled_wiki_blocks_writes_but_still_lists_adoptions() {
    // Nghiệm thu P-M94 ca 14, ngoại lệ ở khi_tat của wiki.v1.toml.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let source = case.quoted_idea(case.story);
    case.adopt(OpId::new(), &source, profile, &[]).unwrap();
    let expected = case.read(vec![source.idea_id]).unwrap();
    set_wiki_level(
        &case.vault,
        ScopeTarget::Story(StoryId(case.story)),
        ModuleLevel::Off,
    );
    let before = case.dump();
    assert_eq!(
        code(case.adopt(OpId::new(), &source, profile, &[])),
        "module.off"
    );
    // Ngữ cảnh thực thi là Truyện, nên hồ sơ Dùng chung cũng không nhận khi Truyện tắt Wiki.
    let shared = case.profile(case.library, "Hạnh");
    assert_eq!(
        code(case.adopt(OpId::new(), &source, shared, &[])),
        "module.off"
    );
    assert_ne!(case.dump(), before);
    assert_eq!(case.count("SELECT count(*) FROM wiki_adoptions"), 1);
    assert_eq!(case.read(vec![source.idea_id]).unwrap(), expected);
    let card = case.vault.read(DbFile::Workspace, |conn| {
        WikiReadProvider.profile_get(conn, ProfileGetRequest { ids: vec![profile] })
    });
    assert_eq!(code(card), "contract.provider_off");
}

#[test]
fn refuses_archived_ideas_and_selections_without_text() {
    // Nghiệm thu P-M94 ca 16 và hai vùng chọn không tô được: rỗng, chỉ có khoảng trắng.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let archived = case.idea(case.story, BODY);
    case.archive_idea(archived.idea_id);
    let mut title_only = case.bare_idea(case.story);
    let whole_title = title_only.clone();
    title_only.part = Some(part_of(BODY, QUOTE));
    let mut empty = case.idea(case.story, BODY);
    let mut blank = empty.clone();
    empty.part = Some(part_of(BODY, ""));
    blank.part = Some(part_of(BODY, " "));
    let mut outside = blank.clone();
    outside.part.as_mut().unwrap().end.offset = 999;
    let before = case.dump();
    assert_eq!(
        code(case.adopt(OpId::new(), &archived, profile, &[])),
        "notfound.archived"
    );
    for (source, field) in [
        (title_only, "part"),
        (empty, "part"),
        (blank, "part"),
        (outside, "end"),
    ] {
        assert_eq!(
            field_error(case.adopt(OpId::new(), &source, profile, &[])),
            triple("input.invalid", field, "invalid")
        );
    }
    // Một hồ sơ không phải là ý.
    let mut not_an_idea = whole_title.clone();
    not_an_idea.idea_id = profile;
    assert_eq!(
        code(case.adopt(OpId::new(), &not_an_idea, profile, &[])),
        "notfound.object"
    );
    assert_eq!(case.dump(), before);
    case.adopt(OpId::new(), &whole_title, profile, &[]).unwrap();
}

#[test]
fn adds_a_catalog_section_with_its_field() {
    // Nghiệm thu P-M94 ca 17: mục có trong danh mục, mục lạ.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let value = text("giấu thư");
    let source = case.idea(case.story, BODY);
    let before = case.dump();
    let unknown = AdoptedField {
        section_code: "no_such_section",
        ..set(Uuid::new_v4(), &value)
    };
    assert_eq!(
        field_error(case.adopt(OpId::new(), &source, profile, &[unknown])),
        triple("input.invalid", "fields.secret", "invalid")
    );
    assert_eq!(case.dump(), before);

    let row = Uuid::new_v4();
    case.adopt(OpId::new(), &source, profile, &[set(row, &value)])
        .unwrap();
    let sections = list_sections(&case.vault, profile, true).unwrap();
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].code, "overview");
    assert_eq!(
        get_attribute(&case.vault, row).unwrap().section_code,
        "overview"
    );
}

#[test]
fn replaces_only_the_named_row_of_a_repeated_field() {
    // Nghiệm thu P-M94 ca 18: hàng kia và thứ tự trên trang giữ nguyên.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let rows = [(); 3].map(|()| Uuid::new_v4());
    let [first, second, third, new] = ["một", "hai", "ba", "mới"].map(text);
    for (position, (id, value)) in (0_i64..).zip(rows.iter().zip([&first, &second, &third])) {
        case.seed(*id, profile, SECRET, value);
        case.dir
            .workspace()
            .execute(
                "UPDATE wiki_attributes SET position = ?2 WHERE attribute_id = ?1",
                params![id.as_bytes(), position],
            )
            .unwrap();
    }
    let read = || rows.map(|id| get_attribute(&case.vault, id).unwrap());
    let before = read();
    case.adopt_field(profile, replace(rows[1], &second, &new))
        .unwrap();
    let after = read();
    assert_eq!(after[0], before[0]);
    assert_eq!(after[2], before[2]);
    assert_eq!((&after[1].value, after[1].position), (&new, 1));
}

#[test]
fn forty_fields_make_one_event() {
    // Nghiệm thu P-M94 ca 19, ở đúng cận của miền hỗ trợ.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let codes: Vec<_> = (0..40).map(|index| format!("field_{index:02}")).collect();
    for code in &codes {
        create_definition(
            &case.vault,
            case.story,
            &NewDefinition {
                code,
                name: code,
                kind: ValueKind::Text,
                unit: None,
                time_varying: false,
                sort: 20,
            },
            &[],
            2,
        )
        .unwrap();
    }
    let value = text("có");
    let fields: Vec<_> = codes
        .iter()
        .map(|attribute_code| AdoptedField {
            attribute_code,
            ..set(Uuid::new_v4(), &value)
        })
        .collect();
    let source = case.idea(case.story, BODY);
    let events =
        || case.count("SELECT count(*) FROM core_events WHERE event_kind = 'wiki.profile_changed'");
    let before = events();
    case.adopt(OpId::new(), &source, profile, &fields).unwrap();
    assert_eq!(events(), before + 1);
    // Trường ghi sau đứng sau, theo thứ tự bên gọi đưa.
    let order: Vec<i64> = fields
        .iter()
        .map(|field| {
            get_attribute(&case.vault, field.attribute_id)
                .unwrap()
                .position
        })
        .collect();
    assert_eq!(order, (0..40).collect::<Vec<_>>());
}

#[test]
fn reads_a_batch_from_one_scope_only() {
    // Nghiệm thu P-M94 ca 20: 500 ý, lẫn phạm vi, ID không phải ý, cận lô.
    let case = Case::new();
    let profile = case.profile(case.story, "Ông Sáu");
    let source = case.idea(case.story, BODY);
    case.adopt(OpId::new(), &source, profile, &[]).unwrap();
    let mut ids = vec![source.idea_id, profile, Uuid::new_v4()];
    ids.resize_with(500, Uuid::new_v4);
    assert_eq!(case.read(ids.clone()).unwrap().len(), 1);

    let shared = case.bare_idea(case.library).idea_id;
    ids[499] = shared;
    assert_eq!(code(case.read(ids.clone())), "input.invalid");
    ids[499] = source.idea_id;
    ids.push(source.idea_id);
    assert_eq!(code(case.read(ids)), "input.invalid");
    assert_eq!(code(case.read(Vec::new())), "input.invalid");
    assert_eq!(case.read(vec![shared]).unwrap(), []);
}

#[test]
fn a_shared_profile_becomes_visible_in_the_story() {
    // Nghiệm thu P-M94 ca 21: quan hệ thêm cùng lượt, không lặp khi đã có qua ID trước khi gộp.
    let case = Case::new();
    let source = case.idea(case.story, BODY);
    let shared = case.profile(case.library, "Ông Sáu");
    let refs = || case.count("SELECT count(*) FROM scope_shared_refs");
    for _ in 0..2 {
        case.adopt(OpId::new(), &source, shared, &[]).unwrap();
        assert_eq!(refs(), 1);
    }
    let [old, current] = ["Hạnh nhỏ", "Hạnh"].map(|title| case.profile(case.library, title));
    reference_profile(&case.vault, case.story, old, 5).unwrap();
    merge_profiles(&case.vault, OpId::new(), old, current, 6).unwrap();
    case.adopt(OpId::new(), &source, current, &[]).unwrap();
    assert_eq!(refs(), 2);

    let request = AdoptIdea {
        op_id: OpId::new(),
        source: &source,
        target: AdoptionTarget::New {
            scope_id: case.library,
            title: "Bến Gió",
            type_codes: &["place"],
            summary: None,
        },
        fields: &[],
        aliases: &[],
    };
    adopt_idea(&case.vault, &request, NOW).unwrap();
    assert_eq!(refs(), 3);
}

#[test]
fn matches_the_published_fixture_on_sample_data() {
    // Hợp đồng wiki.v1: bên cung cấp thật trả đúng bản giả trên kho mẫu.
    let (_dir, vault) = sample_vault();
    let fixtures: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../docs/phat-trien/hop-dong/gia/wiki.v1.json"
    ))
    .unwrap();
    let cases: Vec<_> = fixtures["ca"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["phuong_thuc"] == "idea_adoptions")
        .collect();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let request: IdeaAdoptionsRequest =
            serde_json::from_value(case["tham_so"].clone()).unwrap();
        let actual = vault
            .read(DbFile::Workspace, |conn| {
                WikiReadProvider.idea_adoptions(conn, request.clone())
            })
            .unwrap();
        validate(&actual);
        assert_eq!(json!(actual), case["ket_qua"]);
        let fixture = FixtureProvider::new()
            .unwrap()
            .idea_adoptions(&(), request)
            .unwrap();
        assert_eq!(actual, fixture);
    }
}
