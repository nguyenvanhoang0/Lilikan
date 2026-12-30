//! Nghiệm thu P-A75. Sao chép cả Truyện qua codec thật của Ý tưởng, Wiki và Timeline.
use std::collections::{BTreeMap, BTreeSet};

use lilikan_core::{
    common::id::{ChapterId, VolumeId},
    foundation::{
        n1_vault::object_registry::create_object,
        n2_library::{LibVolumeCreateReq, lib_volume_create},
        n3_editor::anchor::{self, AnchorRange, Boundary},
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    },
    modules::{
        m01_idea::{
            CreateIdea, IdeaPackageCodec, create_idea, create_tag, link_tag, place_idea_in_volume,
        },
        m02_wiki::{WikiPackageCodec, WikiProfileRecord, load_wiki_profile},
        m04_tl::{
            ArcTarget, SceneFields, ScenePosition, TimelineCodec, add_arc_member, create_arc,
            create_scene, create_timeline,
        },
    },
};
use rusqlite::types::ValueRef;

use super::*;

// Bảng có hàng đi theo Truyện. Khóa của cả nền lẫn mô-đun đều phải tách.
const TABLES: [&str; 17] = [
    "stories",
    "volumes",
    "chapters",
    "chapter_placements",
    "wiki_profiles",
    "ideas",
    "idea_tags",
    "idea_tag_links",
    "idea_placements",
    "idea_uses",
    "tl_timelines",
    "tl_scenes",
    "tl_scene_parts",
    "tl_mentions",
    "tl_anchor_issues",
    "tl_arcs",
    "tl_arc_members",
];

type Rows = BTreeMap<&'static str, BTreeSet<Vec<String>>>;

struct Case {
    f: Fixture,
    story: StoryId,
    context: ContextId,
    volume: Uuid,
    chapter: Uuid,
}

fn capture_codecs() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs
}

fn restore_codecs() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs
}

fn get(f: &Fixture, sql: &str, id: Uuid) -> Uuid {
    f.read(|db| db.query_row(sql, [id.as_bytes()], |row| row.get(0).map(Uuid::from_bytes)))
}

fn exec(f: &Fixture, sql: &str, params: impl rusqlite::Params) {
    f.vault
        .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, params)?))
        .unwrap();
}

fn chapter(f: &Fixture, story: StoryId, volume: Option<Uuid>) -> Uuid {
    lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            volume_id: volume.map(VolumeId),
        },
        2,
    )
    .unwrap()
    .chapter_id
    .0
}

fn dump(f: &Fixture) -> Rows {
    f.read(|db| {
        TABLES
            .into_iter()
            .map(|table| {
                let mut query = db.prepare(&format!("SELECT * FROM {table}"))?;
                let width = query.column_count();
                let rows = query
                    .query_map([], |row| {
                        (0..width)
                            .map(|i| {
                                Ok(match row.get_ref(i)? {
                                    ValueRef::Blob(bytes) => {
                                        Uuid::from_slice(bytes).unwrap().to_string()
                                    }
                                    other => format!("{other:?}"),
                                })
                            })
                            .collect()
                    })?
                    .collect::<rusqlite::Result<_>>()?;
                Ok((table, rows))
            })
            .collect()
    })
}

fn ids(rows: &Rows) -> BTreeSet<Uuid> {
    rows.values()
        .flatten()
        .flatten()
        .filter_map(|value| Uuid::parse_str(value).ok())
        .collect()
}

// Bất biến 1: hàng cũ còn nguyên, hàng mới đủ số và không mang ID nào của bản có trước.
fn added(before: &Rows, after: &Rows, source: &Rows, shared: &[Uuid]) -> Rows {
    let new: Rows = after
        .iter()
        .map(|(table, rows)| {
            assert!(before[table].is_subset(rows), "{table} changed");
            (*table, rows - &before[table])
        })
        .collect();
    let count = |rows: &Rows| {
        rows.iter()
            .map(|(table, rows)| (*table, rows.len()))
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(count(&new), count(source));
    let kept: BTreeSet<_> = &ids(&new) & &ids(before);
    assert_eq!(kept, shared.iter().copied().collect());
    new
}

impl Case {
    fn new() -> Self {
        let f = Fixture::new();
        let story = f.story();
        let volume = lib_volume_create(
            &f.vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: story,
            },
            2,
        )
        .unwrap()
        .volume_id
        .0;
        let chapter = chapter(&f, story, Some(volume));
        exec(&f, "UPDATE stories SET title='Mùa gió chướng'", []);
        exec(&f, "UPDATE chapters SET title='Đêm trên đò'", []);
        let context = ContextId(get(
            &f,
            "SELECT context_id FROM contexts WHERE scope_id=?1",
            story.0,
        ));
        cfg_module_set(
            &f.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Feature {
                    feature_key: "idea.quick".into(),
                    enabled: true.into(),
                },
            },
            2,
        )
        .unwrap();
        Self {
            f,
            story,
            context,
            volume,
            chapter,
        }
    }

    // Cảnh có Phần, việc Cần gắn lại, Có mặt ở cảnh và ở Chương; Arc có hai thành viên.
    fn scene(&self) {
        let vault = &self.f.vault;
        let key = create_timeline(vault, self.context, OpId::new(), "Tuyến kể")
            .unwrap()
            .key;
        let scene = create_scene(
            vault,
            key,
            OpId::new(),
            SceneFields {
                title: "Đêm trên đò",
                summary: None,
                type_code: None,
            },
            ScenePosition {
                volume_id: None,
                before_scene_id: None,
            },
            3,
        )
        .unwrap();
        let arc = create_arc(vault, self.context, OpId::new(), "Tuyến Hạnh", None, 3).unwrap();
        for target in [
            ArcTarget::Scene(scene),
            ArcTarget::Chapter(ChapterId(self.chapter)),
        ] {
            add_arc_member(vault, self.context, arc, OpId::new(), target).unwrap();
        }
        let hanh = Uuid::new_v4();
        let part = Uuid::new_v4();
        let context = self.context.to_bytes();
        let anchor = self.anchor("m04_tl");
        vault
            .write(DbFile::Workspace, |tx| {
                load_wiki_profile(
                    tx,
                    &WikiProfileRecord::from_package_record(&json!({
                        "kind": "wiki_profile", "codec_version": 1, "id": hanh,
                        "owner_scope_id": self.story, "title": "Hạnh",
                        "profile_type": "character", "created_utc_ms": 1, "updated_utc_ms": 7
                    }))?,
                )?;
                tx.execute(
                    "INSERT INTO tl_scene_parts(context_id, scene_part_id, scene_id, part_order,
                     description) VALUES(?1, ?2, ?3, 1, 'Hạnh lên đò')",
                    params![context, part.as_bytes(), scene.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO tl_anchor_issues(issue_id, context_id, scene_part_id, anchor_role,
                     original_anchor_id, original_binding_no, issue_code, created_utc_ms)
                     VALUES(?1, ?2, ?3, 'prose', ?4, 1, 'lost', 5)",
                    params![
                        Uuid::new_v4().as_bytes(),
                        context,
                        part.as_bytes(),
                        anchor.as_bytes()
                    ],
                )?;
                for (chapter, scene, part) in [
                    (None, Some(scene), Some(part)),
                    (Some(self.chapter), None, None),
                ] {
                    tx.execute(
                        "INSERT INTO tl_mentions(mention_id, context_id, subject_id, subject_kind,
                         mention_code, chapter_id, scene_id, scene_part_id)
                         VALUES(?1, ?2, ?3, 'wiki_profile', 'present', ?4, ?5, ?6)",
                        params![
                            Uuid::new_v4().as_bytes(),
                            context,
                            hanh.as_bytes(),
                            chapter.map(Uuid::into_bytes),
                            scene.map(Uuid::into_bytes),
                            part.map(Uuid::into_bytes)
                        ],
                    )?;
                }
                Ok(())
            })
            .unwrap();
    }

    // Neo trên bản văn thật của Chương, để cả lần gắn cũng đi qua gói.
    fn anchor(&self, owner: &str) -> Uuid {
        let doc = DocId(get(
            &self.f,
            "SELECT doc_id FROM chapter_docs WHERE chapter_id=?1",
            self.chapter,
        ));
        let target = DocTarget {
            doc_id: doc,
            context_id: self.context,
        };
        let pane = "pane";
        let editor = Editor::new(self.f.vault.clone());
        let revision = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: pane.into(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap()
            .revision_id;
        let revision = editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: pane.into(),
                edit_token: editor.acquire_edit_rights(target, pane).unwrap(),
                expected_rev: revision,
                save_kind: SaveKind::Auto,
                content: json!({"type":"doc","content":[{"type":"paragraph",
                    "attrs":{"id":"p"},
                    "content":[{"type":"text","text":format!("Lá thư trong mái chèo, {owner}.")}]}]}),
            })
            .unwrap()
            .revision_id;
        let at = |offset| Boundary {
            paragraph_id: "p".into(),
            offset,
        };
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                anchor::create(
                    tx,
                    target,
                    "prose",
                    owner,
                    &AnchorRange {
                        revision_id: revision,
                        start: at(1),
                        end: at(6),
                    },
                    4,
                )
            })
            .unwrap()
    }

    fn idea(&self, title: &str) -> Uuid {
        create_idea(
            &self.f.vault,
            CreateIdea {
                op_id: OpId::new(),
                scope_id: self.story.0,
                title: Some(title),
                body: "Hạnh giấu thư trong mái chèo.",
            },
            3,
        )
        .unwrap()
    }

    fn tag(&self, ideas: &[Uuid]) -> Uuid {
        let tag = create_tag(&self.f.vault, OpId::new(), self.story.0, "Lá thư")
            .unwrap()
            .id;
        for &idea in ideas {
            link_tag(&self.f.vault, OpId::new(), idea, tag, true, 3).unwrap();
        }
        exec(&self.f, "UPDATE idea_tags SET color='amber'", []);
        tag
    }

    fn use_in(&self, idea: Uuid, target: Uuid, kind: &str, anchor: Option<Uuid>) -> Uuid {
        let id = Uuid::new_v4();
        exec(
            &self.f,
            "INSERT INTO idea_uses(use_id, idea_id, context_id, target_id, target_kind, use_code,
             anchor_id, binding_no, operation_id, created_utc_ms)
             VALUES(?1, ?2, ?3, ?4, ?5, 'used', ?6, CASE WHEN ?6 IS NOT NULL THEN 1 END, ?7, 7)",
            params![
                id.as_bytes(),
                idea.as_bytes(),
                self.context.to_bytes(),
                target.as_bytes(),
                kind,
                anchor.map(Uuid::into_bytes),
                Uuid::new_v4().as_bytes()
            ],
        );
        id
    }

    // Ý và thẻ của Thư viện, đã dùng ở Truyện.
    fn shared_idea(&self) -> Uuid {
        let library = self.f.read(|db| {
            db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind='library'",
                [],
                |row| row.get(0).map(Uuid::from_bytes),
            )
        });
        let idea = Uuid::new_v4();
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                create_object(tx, idea, "idea", Some(library), 3)?;
                tx.execute(
                    "INSERT INTO ideas(idea_id, title, created_utc_ms, updated_utc_ms)
                     VALUES(?1, 'Ý dùng chung', 3, 3)",
                    [idea.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO idea_tags(tag_id, scope_id, name) VALUES(?1, ?2, 'Lá thư')",
                    params![Uuid::new_v4().as_bytes(), library.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO idea_tag_links SELECT ?1, tag_id FROM idea_tags",
                    [idea.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        self.use_in(idea, self.story.0, "story", None);
        idea
    }

    // Cả ba phần của Mục tiêu cùng một Truyện.
    fn full() -> Self {
        let c = Self::new();
        c.scene();
        let ideas = [c.idea("Lá thư trong mái chèo"), c.idea("Người đưa đò")];
        c.tag(&ideas);
        c.use_in(ideas[0], c.story.0, "story", None);
        c.use_in(ideas[0], c.chapter, "chapter", None);
        place_idea_in_volume(
            &c.f.vault,
            OpId::new(),
            ideas[0],
            c.context,
            VolumeId(c.volume),
            3,
        )
        .unwrap();
        c
    }

    fn package(&self) -> PathBuf {
        self.f.package(self.story, &capture_codecs())
    }

    fn copy(&self) -> Result<ImportResult, AppError> {
        self.f.import_with_owner(
            &self.package(),
            &restore_codecs(),
            &[(self.story.0, "copy")],
            false,
        )
    }

    fn copied_story(&self) -> Uuid {
        get(
            &self.f,
            "SELECT story_id FROM stories WHERE story_id<>?1",
            self.story.0,
        )
    }
}

// Bản sao trỏ vào nhau, không chỉ khác ID: đếm hàng nối đúng trong phạm vi của bản sao.
fn assert_linked(f: &Fixture, story: Uuid) {
    let count =
        |sql: &str| -> i64 { f.read(|db| db.query_row(sql, [story.as_bytes()], |row| row.get(0))) };
    for (what, expected, sql) in [
        (
            "part, issue, mention",
            1,
            "SELECT count(*) FROM tl_scene_parts p JOIN contexts c USING(context_id)
             JOIN tl_mentions m ON m.scene_part_id=p.scene_part_id AND m.scene_id=p.scene_id
             JOIN tl_anchor_issues i ON i.scene_part_id=p.scene_part_id
             JOIN objects o ON o.object_id=m.subject_id AND o.owner_scope_id=c.scope_id
             WHERE c.scope_id=?1",
        ),
        (
            "chapter mention",
            1,
            "SELECT count(*) FROM tl_mentions m JOIN chapters h USING(chapter_id)
             JOIN objects o ON o.object_id=m.subject_id AND o.owner_scope_id=h.story_id
             WHERE h.story_id=?1",
        ),
        (
            "arc members",
            2,
            "SELECT count(*) FROM tl_arc_members JOIN contexts USING(context_id) WHERE scope_id=?1",
        ),
        (
            "one tag for two ideas",
            2,
            "SELECT count(*) FROM idea_tag_links JOIN idea_tags t USING(tag_id)
             JOIN objects o ON o.object_id=idea_id AND o.owner_scope_id=t.scope_id
             WHERE t.scope_id=?1 AND color='amber'",
        ),
        (
            "uses",
            2,
            "SELECT count(*) FROM idea_uses u JOIN contexts c USING(context_id)
             JOIN objects o ON o.object_id=u.target_id AND o.kind=u.target_kind
             WHERE c.scope_id=?1 AND (o.object_id=?1 OR o.owner_scope_id=?1)",
        ),
        (
            "placement",
            1,
            "SELECT count(*) FROM idea_placements JOIN volumes USING(volume_id)
             JOIN contexts USING(context_id) WHERE story_id=?1 AND scope_id=?1",
        ),
    ] {
        assert_eq!(count(sql), expected, "{what}");
    }
}

fn reopen(f: Fixture) -> Fixture {
    let Fixture { vault, root } = f;
    drop(vault);
    Fixture {
        vault: Vault::open(root.0.join("workspace")).unwrap(),
        root,
    }
}

// Ca 1: ca ở Mục tiêu, đọc lại sau khi mở lại kho.
#[test]
fn a75_story_copy_is_complete_and_separate() {
    let mut c = Case::full();
    let before = dump(&c.f);
    c.copy().unwrap();
    c.f = reopen(c.f);
    added(&before, &dump(&c.f), &before, &[]);
    assert_linked(&c.f, c.story.0);
    assert_linked(&c.f, c.copied_story());
}

// Ca 2, 4: chỉ có dữ liệu Timeline để lỗi của Ý tưởng không che lỗi của cảnh.
#[test]
fn a75_scene_children_follow_the_story() {
    let c = Case::new();
    c.scene();
    let before = dump(&c.f);
    c.copy().unwrap();
    added(&before, &dump(&c.f), &before, &[]);
}

// Ca 3: lượt sau so với cả Truyện gốc lẫn bản sao trước.
#[test]
fn a75_two_copies_have_disjoint_ids() {
    let c = Case::full();
    let source = dump(&c.f);
    let package = c.package();
    let copy = || {
        c.f.import_with_owner(&package, &restore_codecs(), &[(c.story.0, "copy")], false)
            .unwrap()
    };
    copy();
    let first = dump(&c.f);
    added(&source, &first, &source, &[]);
    copy();
    added(&first, &dump(&c.f), &source, &[]);
    assert_eq!(c.f.number("SELECT count(*) FROM stories"), 3);
}

// Ca 6: không có lượt dùng, nên chỉ thẻ quyết định kết quả.
#[test]
fn a75_shared_tag_is_copied_once() {
    let c = Case::new();
    let ideas = [c.idea("Lá thư trong mái chèo"), c.idea("Người đưa đò")];
    let tag = c.tag(&ideas);
    let before = dump(&c.f);
    c.copy().unwrap();
    added(&before, &dump(&c.f), &before, &[]);
    let copied = get(
        &c.f,
        "SELECT tag_id FROM idea_tags WHERE scope_id=?1 AND name='Lá thư' AND color='amber'",
        c.copied_story(),
    );
    assert_ne!(copied, tag);
    assert_eq!(
        c.f.read(|db| db.query_row(
            "SELECT count(*) FROM idea_tag_links WHERE tag_id=?1",
            [copied.as_bytes()],
            |row| row.get::<_, i64>(0),
        )),
        2
    );
}

// Ca 7: neo của lượt dùng ở Chương cũng phải là neo của bản sao.
#[test]
fn a75_uses_point_at_the_copy_except_outside_targets() {
    let c = Case::new();
    let idea = c.idea("Lá thư trong mái chèo");
    let other = c.f.story();
    let outside = chapter(&c.f, other, None);
    c.use_in(idea, c.story.0, "story", None);
    c.use_in(idea, c.chapter, "chapter", Some(c.anchor("m01_idea")));
    c.use_in(idea, outside, "chapter", None);
    let before = dump(&c.f);
    c.copy().unwrap();
    let after = dump(&c.f);
    let copy = get(
        &c.f,
        "SELECT owner_scope_id FROM objects JOIN ideas ON idea_id=object_id WHERE idea_id<>?1",
        idea,
    );
    let targets: BTreeSet<_> = after["idea_uses"]
        .difference(&before["idea_uses"])
        .map(|row| (row[2].clone(), row[3].clone()))
        .collect();
    let context = get(
        &c.f,
        "SELECT context_id FROM contexts WHERE scope_id=?1",
        copy,
    )
    .to_string();
    let chapter = get(
        &c.f,
        "SELECT chapter_id FROM chapters WHERE story_id=?1",
        copy,
    );
    assert_eq!(
        targets,
        [copy, chapter, outside]
            .map(|id| (context.clone(), id.to_string()))
            .into()
    );
    assert_eq!(
        c.f.read(|db| db.query_row(
            "SELECT count(*) FROM idea_uses u JOIN text_anchors a USING(anchor_id)
             JOIN chapter_docs d ON d.doc_id=a.doc_id AND d.chapter_id=u.target_id
             JOIN chapters h ON h.chapter_id=d.chapter_id WHERE h.story_id=?1",
            [copy.as_bytes()],
            |row| row.get::<_, i64>(0),
        )),
        1
    );
    for (table, rows) in &before {
        assert!(rows.is_subset(&after[table]), "{table} changed");
    }
}

// Ca 8: cùng Truyện thì thẻ giữ nguyên, chỉ lượt dùng cần ID mới.
#[test]
fn a75_copying_only_an_idea_reuses_the_tag() {
    let c = Case::new();
    let idea = c.idea("Lá thư trong mái chèo");
    let tag = c.tag(&[idea]);
    c.use_in(idea, c.chapter, "chapter", None);
    let package = c.package();
    exec(&c.f, "UPDATE ideas SET title='Bản ở máy'", []);
    let before = dump(&c.f);
    c.f.import_with_owner(
        &package,
        &restore_codecs(),
        &[(idea, "copy"), (c.story.0, "keep_local")],
        false,
    )
    .unwrap();
    let after = dump(&c.f);
    for table in TABLES {
        let extra = usize::from(["ideas", "idea_tag_links", "idea_uses"].contains(&table));
        assert!(before[table].is_subset(&after[table]), "{table} changed");
        assert_eq!(after[table].len(), before[table].len() + extra, "{table}");
    }
    let copied = get(&c.f, "SELECT idea_id FROM ideas WHERE idea_id<>?1", idea);
    assert_eq!(
        c.f.read(|db| db.query_row(
            "SELECT tag_id, target_id FROM idea_tag_links JOIN idea_uses USING(idea_id)
             WHERE idea_id=?1",
            [copied.as_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?))),
        )),
        (tag, c.chapter)
    );
}

// Bất biến 4: ý Dùng chung không được chép, nên lượt dùng ở Truyện gốc không đi theo bản sao
// và cũng không biến ý thành mục chưa giải quyết.
#[test]
fn a75_shared_idea_keeps_its_use_when_the_story_is_copied() {
    let c = Case::new();
    c.shared_idea();
    let before = dump(&c.f);
    let receipt = c.copy().unwrap().status.receipt.unwrap();
    assert_eq!(receipt["unresolved_items"], json!([]));
    let after = dump(&c.f);
    assert_eq!(before["ideas"], after["ideas"]);
    assert_eq!(before["idea_uses"], after["idea_uses"]);
}

// Ca 8 với ý Dùng chung từ kho khác: Thư viện chỉ có một, dù ID của nó khác ở kho này.
#[test]
fn a75_copying_a_shared_idea_keeps_the_library_tag() {
    let c = Case::new();
    let idea = c.shared_idea();
    let package = c.package();
    // Truyện sẵn có tạo Thư viện mang ID riêng của kho đích.
    let target = Fixture::new();
    target.story();
    let run = |decisions: &[(Uuid, &str)]| {
        target
            .import_with_owner(&package, &restore_codecs(), decisions, false)
            .unwrap()
    };
    run(&[]);
    let before = dump(&target);
    run(&[(idea, "copy"), (c.story.0, "keep_local")]);
    let after = dump(&target);
    assert_eq!(after["idea_tags"], before["idea_tags"]);
    for table in ["ideas", "idea_tag_links", "idea_uses"] {
        assert_eq!((before[table].len(), after[table].len()), (1, 2), "{table}");
    }
}

// Ca 10: kho đích chưa có gì để trùng, nên chỉ N1 biết đây là Sao chép.
#[test]
fn a75_original_can_follow_a_copy_into_an_empty_vault() {
    let c = Case::full();
    let source = dump(&c.f);
    let package = c.package();
    let target = Fixture::new();
    let empty = dump(&target);
    let run = |decisions: &[(Uuid, &str)]| {
        target
            .import_with_owner(&package, &restore_codecs(), decisions, false)
            .unwrap()
    };
    run(&[(c.story.0, "copy")]);
    let copied = dump(&target);
    assert!((&ids(&copied) & &ids(&source)).is_empty());
    added(&empty, &copied, &source, &[]);
    run(&[]);
    let both = dump(&target);
    for table in TABLES {
        assert_eq!(&both[table] - &copied[table], source[table], "{table}");
    }
}

// Ca 12: phục hồi vẫn so bằng ID trong gói, kể cả với hàng của bản sao.
#[test]
fn a75_backup_with_original_and_copy_restores() {
    let c = Case::full();
    c.copy().unwrap();
    let package = c.f.capture_scope(PackageScope::Library, &capture_codecs());
    let vault_id = c.f.read(|db| {
        db.query_row("SELECT vault_id FROM vault_info", [], |row| {
            row.get(0).map(Uuid::from_bytes)
        })
    });
    let restored = Fixture::from_package_with(&package, vault_id, &restore_codecs()).unwrap();
    assert_eq!(dump(&restored), dump(&c.f));
}

mod idea_scenes;
