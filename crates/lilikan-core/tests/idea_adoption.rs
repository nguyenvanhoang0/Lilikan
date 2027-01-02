//! Nghiệm thu P-M94 ca 1 và 10 với Ý tưởng thật (M1) và Wiki (M2) qua API công khai.
//! Đặt ở đây vì bộ thử trong thư mục của M2 không được gọi M1.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use std::collections::BTreeMap;

use lilikan_core::{
    common::id::*,
    contracts::wiki::v1::{
        AnchorAttachment, IdeaAdoption, IdeaAdoptionsRequest, ProfileGetRequest, WikiProvider,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::*,
        n3_editor::{
            DocTarget,
            anchor::{self, Boundary},
        },
        n6_framework::configuration::*,
    },
    modules::{
        m01_idea::{CreateIdea, EditIdea, Idea, create_idea, edit_idea, read_idea},
        m02_wiki::{
            AdoptIdea, AdoptedField, AdoptionSource, AdoptionTarget, FieldMode, IdeaPart, SeenDoc,
            WikiAnchorSave, WikiReadProvider, adopt_idea,
            catalog::initialize_scope,
            definition::{NewDefinition, ValueKind, create_definition},
            profile::{NewProfile, create_profile},
            value::{AttributeValue, get_attribute},
        },
    },
};
use rusqlite::types::Value as Cell;
use uuid::Uuid;

const TITLE: &str = "Lá thư trong mái chèo";
const QUOTE: &str = "Ông Sáu giấu thư vì sợ Hạnh bỏ đi";
const BODY: &str = "Mưa suốt đêm.\nÔng Sáu giấu thư vì sợ Hạnh bỏ đi. Bến vắng.";

struct Dir(std::path::PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Doc nội dung và ID đoạn theo dòng của ý. Lệnh Tauri sẽ lấy Doc từ M1; bộ thử đọc thẳng.
fn body_of(vault: &Vault, idea: &Idea) -> (DocId, BTreeMap<String, usize>) {
    vault
        .read(DbFile::Workspace, |conn| {
            let target = conn.query_row(
                "SELECT i.body_doc_id, c.context_id FROM ideas i
                 JOIN contexts c ON c.scope_id = ?2 AND c.context_kind = 'main'
                 WHERE i.idea_id = ?1",
                [idea.id.as_bytes(), idea.scope_id.as_bytes()],
                |row| {
                    Ok(DocTarget {
                        doc_id: DocId(Uuid::from_bytes(row.get(0)?)),
                        context_id: ContextId(Uuid::from_bytes(row.get(1)?)),
                    })
                },
            )?;
            Ok((target.doc_id, anchor::paragraph_order(conn, target)?))
        })
        .unwrap()
}

/// Chữ mà màn Ý tưởng sẽ tô theo vùng trong hợp đồng.
fn highlighted(vault: &Vault, adoption: &IdeaAdoption) -> Option<String> {
    let span = adoption.anchor.as_ref()?.span.as_ref()?;
    let idea = read_idea(vault, adoption.idea_id).unwrap();
    let (_, lines) = body_of(vault, &idea);
    assert_eq!(span.start.paragraph_id, span.end.paragraph_id);
    let line = idea
        .body
        .split('\n')
        .nth(lines[&span.start.paragraph_id])
        .unwrap();
    let start = usize::try_from(span.start.offset).unwrap();
    let end = usize::try_from(span.end.offset).unwrap();
    Some(line.chars().skip(start).take(end - start).collect())
}

fn adoptions(vault: &Vault, idea_id: Uuid) -> Vec<IdeaAdoption> {
    vault
        .read(DbFile::Workspace, |conn| {
            WikiReadProvider.idea_adoptions(
                conn,
                IdeaAdoptionsRequest {
                    idea_ids: vec![idea_id],
                },
            )
        })
        .unwrap()
}

/// Mọi hàng M1 giữ cho ý, để thấy Wiki không ghi gì sang đó.
fn idea_rows(vault: &Vault) -> Vec<Vec<Cell>> {
    vault
        .read(DbFile::Workspace, |conn| {
            let mut rows = Vec::new();
            for table in ["ideas", "idea_uses", "idea_tag_links", "doc_revisions"] {
                let mut statement = conn.prepare(&format!("SELECT * FROM {table}"))?;
                let found = statement.query_map([], |row| {
                    (0..row.as_ref().column_count())
                        .map(|index| row.get(index))
                        .collect::<Result<Vec<_>, _>>()
                })?;
                rows.extend(found.collect::<Result<Vec<_>, _>>()?);
            }
            Ok(rows)
        })
        .unwrap()
}

#[test]
fn an_adopted_sentence_survives_reopening_and_follows_edits_of_the_idea() {
    let dir = Dir(std::env::temp_dir().join(format!("lilikan-adoption-{}", Uuid::new_v4())));
    template::seed(&dir.0);
    let vault = Vault::open(&dir.0).unwrap();
    let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    for feature_key in ["idea.quick", "wiki.prof"] {
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Feature {
                    feature_key: feature_key.into(),
                    enabled: true.into(),
                },
            },
            1,
        )
        .unwrap();
    }
    initialize_scope(&vault, story.0, 1).unwrap();
    create_definition(
        &vault,
        story.0,
        &NewDefinition {
            code: "secret",
            name: "Bí mật",
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 9,
        },
        &[],
        1,
    )
    .unwrap();
    let profile = create_profile(
        &vault,
        &NewProfile {
            op_id: OpId::new(),
            scope_id: story.0,
            title: "Ông Sáu",
            type_codes: &["character"],
        },
        2,
    )
    .unwrap();
    let idea_id = create_idea(
        &vault,
        CreateIdea {
            op_id: OpId::new(),
            scope_id: story.0,
            title: Some(TITLE),
            body: BODY,
        },
        3,
    )
    .unwrap();

    let idea = read_idea(&vault, idea_id).unwrap();
    let (doc_id, lines) = body_of(&vault, &idea);
    let (paragraph_id, _) = lines.into_iter().find(|(_, line)| *line == 1).unwrap();
    let boundary = |offset: usize| Boundary {
        paragraph_id: paragraph_id.clone(),
        offset: i64::try_from(offset).unwrap(),
    };
    let source = AdoptionSource {
        idea_id,
        doc: Some(SeenDoc {
            doc_id,
            revision_id: idea.revision_id.unwrap(),
        }),
        part: Some(IdeaPart {
            start: boundary(0),
            end: boundary(QUOTE.chars().count()),
        }),
    };
    let value = AttributeValue::Text(QUOTE.into());
    let attribute_id = Uuid::new_v4();
    let request = AdoptIdea {
        op_id: OpId::new(),
        source: &source,
        target: AdoptionTarget::Existing {
            profile_id: profile,
        },
        fields: &[AdoptedField {
            attribute_id,
            section_code: "overview",
            attribute_code: "secret",
            value: &value,
            mode: FieldMode::Set,
        }],
        aliases: &[],
    };
    let before = idea_rows(&vault);
    let adopted = adopt_idea(&vault, &request, 4).unwrap();
    assert_eq!(idea_rows(&vault), before);
    drop(vault);

    // Ca 1: mở lại kho vẫn thấy đúng câu, đúng hồ sơ, đúng trường.
    let vault = Vault::open(&dir.0).unwrap();
    assert_eq!(get_attribute(&vault, attribute_id).unwrap().value, value);
    let [read] = <[_; 1]>::try_from(adoptions(&vault, idea_id)).unwrap();
    assert_eq!(
        (read.adoption_id, read.profile_id),
        (adopted.adoption_id, profile)
    );
    assert_eq!(highlighted(&vault, &read).as_deref(), Some(QUOTE));
    let card = vault
        .read(DbFile::Workspace, |conn| {
            WikiReadProvider.profile_get(
                conn,
                ProfileGetRequest {
                    ids: vec![read.profile_id],
                },
            )
        })
        .unwrap();
    assert_eq!(card.profiles[0].title, "Ông Sáu");
    assert_eq!(adopt_idea(&vault, &request, 5).unwrap(), adopted);

    // Ca 10: thêm chữ trước câu thì theo; xóa đúng câu thì mất chỗ mà vẫn nêu hồ sơ.
    for (body, expected, attachment) in [
        (
            format!(
                "Đêm ấy, {}",
                BODY.replace("Ông Sáu giấu", "Khuya, Ông Sáu giấu")
            ),
            Some(QUOTE),
            AnchorAttachment::Relinked,
        ),
        (
            "Đêm ấy, mưa suốt.\nBến vắng.".to_owned(),
            None,
            AnchorAttachment::Lost,
        ),
    ] {
        let seen = read_idea(&vault, idea_id).unwrap();
        edit_idea(
            &vault,
            EditIdea {
                op_id: OpId::new(),
                id: idea_id,
                expected_rev: seen.revision_id.unwrap(),
                expected_title: TITLE,
                title: Some(TITLE),
                body: &body,
            },
            &[&WikiAnchorSave],
            6,
        )
        .unwrap();
        let [read] = <[_; 1]>::try_from(adoptions(&vault, idea_id)).unwrap();
        assert_eq!(read.profile_id, profile);
        assert_eq!(read.anchor.as_ref().unwrap().attachment, attachment);
        assert_eq!(highlighted(&vault, &read).as_deref(), expected);
    }
}
