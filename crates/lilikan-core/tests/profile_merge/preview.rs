//! Nghiệm thu P-G32: xem trước, gộp theo dấu, danh sách lượt gộp với đủ điểm nối trên kho thật.
use super::*;
use lilikan_core::{
    contracts::wiki::v1::{LinkedProfilesRequest, WikiProvider},
    foundation::{
        n1_vault::archive::ArchiveOperation,
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            anchor::Boundary,
        },
    },
    modules::{
        m02_wiki::{
            WikiAnchorSave,
            catalog::initialize_scope,
            definition::{NewDefinition, ValueKind, create_definition},
            section::{add_catalog_section, create_section_body},
            text_links::{DecideTextLink, LinkDecision, LinkPlace, TextSpan, decide_text_link_in},
            value::{AttributeValue, SetAttribute, set_attribute},
        },
        m06_prop::{
            CreateProposition, NarrativePlace, PropositionMerge, add_profile_answer,
            create_proposition,
        },
    },
};
use rusqlite::trace::TraceEventCodes;
use std::cell::Cell as Counter;

const PANE: &str = "main";

/// Bản văn đang mở để gõ tiếp.
struct Page {
    editor: Editor,
    target: DocTarget,
    token: Uuid,
    rev: Uuid,
}

impl Page {
    fn open(f: &Case, target: DocTarget) -> Self {
        let editor = Editor::new_with_anchor_hooks(f.v.clone(), vec![Box::new(WikiAnchorSave)]);
        let token = editor.acquire_edit_rights(target, PANE).unwrap();
        let rev = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: PANE.into(),
                is_main_pane: true,
                workspace_key: None,
            })
            .unwrap()
            .revision_id;
        Self {
            editor,
            target,
            token,
            rev,
        }
    }
    fn save(&mut self, text: &str) {
        self.rev = self
            .editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target: self.target,
                pane_id: PANE.into(),
                edit_token: self.token,
                expected_rev: self.rev,
                save_kind: SaveKind::Auto,
                content: json!({"type": "doc", "content": [{
                    "type": "paragraph", "attrs": {"id": "p0"},
                    "content": [{"type": "text", "text": text}]
                }]}),
            })
            .unwrap()
            .revision_id;
    }
    /// Quyết định cho chữ thứ `nth` của bản văn chỉ gồm các chữ «Sáu » liền nhau.
    fn decide(&self, tx: &Transaction, nth: usize, decision: LinkDecision) {
        let boundary = |offset: usize| Boundary {
            paragraph_id: "p0".into(),
            offset: offset as i64,
        };
        let place = LinkPlace::New(TextSpan {
            start: boundary(nth * 4),
            end: boundary(nth * 4 + 3),
        });
        decide_text_link_in(
            tx,
            &DecideTextLink {
                op_id: OpId::new(),
                target: self.target,
                expected_rev: self.rev,
                place,
                decision,
            },
            10,
        )
        .unwrap();
    }
}

impl Case {
    fn hooked<T>(&self, run: impl FnOnce(&[&dyn ProfileMergeHook]) -> T) -> T {
        run(&[
            &RelationMerge(&WikiReadProvider),
            &PropositionMerge,
            &facts::FactsMerge(&self.timeline),
        ])
    }
    fn preview(&self, a: usize, b: usize) -> MergePreview {
        self.hooked(|hooks| preview_merge(&self.v, self.p[a], self.p[b], hooks))
            .unwrap()
    }
    fn commit(&self, a: usize, b: usize, op: OpId, stamp: &str) -> Result<MergeOutcome, AppError> {
        self.hooked(|hooks| {
            merge_previewed(&self.v, op, self.p[a], self.p[b], stamp, &[], 5, hooks)
        })
    }
    /// Xem trước rồi gộp ngay.
    fn join(&self, a: usize, b: usize) -> MergeOutcome {
        self.commit(a, b, OpId::new(), &self.preview(a, b).stamp)
            .unwrap()
    }
    fn unjoin(&self, id: Uuid) -> Result<(), AppError> {
        self.hooked(|hooks| undo_merge_with_hooks(&self.v, id, 6, hooks))
    }
    fn ask(&self, question: &str, people: &[usize]) -> Uuid {
        create_proposition(
            &self.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            &CreateProposition {
                op_id: OpId::new(),
                context_id: self.c,
                question: question.into(),
                note: String::new(),
                answers: vec!["Không ai cả".into()],
                participants: people
                    .iter()
                    .map(|&who| (self.p[who], "asker".into()))
                    .collect(),
                start: NarrativePlace::Chapter(self.ch[0]),
            },
            3,
        )
        .unwrap()
    }
    fn answer(&self, id: Uuid, who: usize) {
        let (p, op) = (self.p[who], OpId::new());
        add_profile_answer(&self.v, &WikiReadProvider, self.c, id, op, p, 4).unwrap();
    }
    fn page(&self, text: &str) -> Page {
        let editor = Editor::new(self.v.clone());
        let doc_id = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: self.c,
                volume_id: None,
                title: "Bến Gió".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        let context_id = self.c;
        let mut page = Page::open(self, DocTarget { doc_id, context_id });
        page.save(text);
        page
    }
    /// Gắn `count` chữ đầu với hồ sơ.
    fn links(&self, who: usize, count: usize) -> Page {
        let page = self.page(&"Sáu ".repeat(count + 3));
        self.v
            .write(DbFile::Workspace, |tx| {
                for nth in 0..count {
                    let profile_id = self.p[who];
                    page.decide(tx, nth, LinkDecision::Confirm { profile_id });
                }
                Ok(())
            })
            .unwrap();
        page
    }
    /// Trường «Kẻ thù» của `owner` trỏ tới `target`.
    fn enemy(&self, id: Uuid, owner: usize, target: usize) {
        set_attribute(
            &self.v,
            &SetAttribute {
                id,
                profile_id: self.p[owner],
                section_code: "overview",
                attribute_code: "enemy",
                position: 0,
                value: &AttributeValue::Ref(vec![self.p[target]]),
            },
            5,
        )
        .unwrap();
    }
    fn section(&self, who: usize, code: &str) {
        initialize_scope(&self.v, self.s.0, 4).unwrap();
        add_catalog_section(&self.v, self.p[who], code, 4).unwrap();
    }
    /// Bài có chữ ở một mục.
    fn write_body(&self, who: usize, code: &str) {
        self.section(who, code);
        let target = create_section_body(&self.v, OpId::new(), self.p[who], code, 5).unwrap();
        Page::open(self, target).save("Ông Sáu chống sào.");
    }
    fn enemy_field(&self) {
        let definition = NewDefinition {
            code: "enemy",
            name: "Kẻ thù",
            kind: ValueKind::Ref,
            unit: None,
            time_varying: false,
            sort: 0,
        };
        create_definition(&self.v, self.s.0, &definition, &[], 4).unwrap();
        for who in 0..self.p.len() {
            self.section(who, "overview");
        }
    }
    fn number(&self, sql: &str, args: impl rusqlite::Params) -> u32 {
        self.v
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(sql, args, |r| r.get(0))?)
            })
            .unwrap()
    }
    fn exec(&self, sql: &str, args: impl rusqlite::Params) {
        self.v
            .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, args)?))
            .unwrap();
    }
    fn stale(&self, stamp: &str) {
        let before = self.number("SELECT count(*) FROM wiki_merges", []);
        let error = self.commit(0, 1, OpId::new(), stamp).unwrap_err();
        assert_eq!(error.code, "conflict.stale");
        assert_eq!(self.number("SELECT count(*) FROM wiki_merges", []), before);
        assert_eq!(resolve_profile(&self.v, self.p[0]).unwrap(), self.p[0]);
    }
}

/// Bốn quan hệ (một nối thẳng hai hồ sơ), hai mệnh đề, bảy chỗ trong bản văn, một trường trỏ tới.
fn goal() -> (Case, Page) {
    let f = Case::new();
    f.feature("wiki.prop", true);
    f.enemy_field();
    for (name, a, b) in [
        ("sư phụ của", 0, 2),
        ("kính trọng", 0, 3),
        ("kính trọng", 4, 0),
        ("là một với", 0, 1),
    ] {
        f.edge(name, a, b, None);
    }
    // Cùng một mệnh đề có hồ sơ ở hai bảng chỉ đếm một.
    let first = f.ask("Ai lấy ấn?", &[0]);
    f.answer(first, 0);
    f.ask("Ai chở quan?", &[0, 1]);
    f.fact(0, 3, A);
    f.enemy(Uuid::new_v4(), 2, 0);
    let page = f.links(0, 7);
    // Một chỗ đã từ chối, một chỗ của hồ sơ khác và một chỗ đã mất vị trí thì không tính.
    f.v.write(DbFile::Workspace, |tx| {
        page.decide(tx, 7, LinkDecision::Reject);
        page.decide(tx, 8, LinkDecision::Confirm { profile_id: f.p[2] });
        let profile_id = f.p[0];
        page.decide(tx, 9, LinkDecision::Confirm { profile_id });
        tx.execute(
            "UPDATE anchor_revisions SET attachment_code='lost' WHERE anchor_id=(
               SELECT anchor_id FROM wiki_text_links ORDER BY rowid DESC LIMIT 1)",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    (f, page)
}

// Ca 1, 6, 10 và Nghiệm thu: số xem trước bằng số hàng thật đã chuyển ở cả bốn mô-đun.
#[test]
fn preview_counts_match_the_moved_rows() {
    let (f, page) = goal();
    let commits = "SELECT commit_seq FROM workspace_marks";
    let seq = f.number(commits, []);
    let seen = f.preview(0, 1);
    assert_eq!(f.number(commits, []), seq);
    let expected = MergeCounts {
        active_relations: 4,
        self_relations: 1,
        propositions: 2,
        facts: 1,
        text_places: 7,
        referring_fields: 1,
        ..Default::default()
    };
    assert_eq!(seen.totals.counts, expected);
    assert_eq!((seen.block, seen.totals.off_features.len()), (None, 0));
    assert_eq!(f.preview(0, 1), seen);

    let op = OpId::new();
    let done = f.commit(0, 1, op, &seen.stamp).unwrap();
    assert_eq!(done.totals, seen.totals);
    let parts = &f.log(done.merge_id)["parts"];
    assert_eq!(parts["m03_rel"].as_array().unwrap().len(), 4);
    assert_eq!(parts["m07_moc"].as_array().unwrap().len(), 1);
    assert_eq!(
        f.number(
            "SELECT count(*) FROM rel_relations JOIN objects ON object_id=relation_id
             WHERE source_id=target_id AND source_id=? AND lifecycle='archived'",
            [f.p[1].as_bytes()],
        ),
        1
    );
    let moved_propositions: std::collections::BTreeSet<_> = ["participants", "answers"]
        .iter()
        .flat_map(|key| parts["m06_prop"][key].as_array().unwrap())
        .map(|row| row["proposition"].to_string())
        .collect();
    assert_eq!(moved_propositions.len(), 2);
    let linked = |f: &Case, who: usize| {
        let request = LinkedProfilesRequest {
            doc_id: page.target.doc_id.0,
            revision_id: None,
        };
        f.v.read(DbFile::Workspace, |c| {
            WikiReadProvider.linked_profiles(c, request)
        })
        .unwrap()
        .into_iter()
        .find(|p| p.profile_id == f.p[who])
        .map(|p| p.link_count)
    };
    assert_eq!((linked(&f, 0), linked(&f, 1)), (None, Some(7)));

    let f = f.reopen();
    // Gửi lại đứng trước việc so dấu: hai hồ sơ nay đã khác lúc xem trước.
    assert_eq!(f.commit(0, 1, op, &seen.stamp).unwrap(), done);
    let entry = MergeEntry {
        merge_id: done.merge_id,
        source: f.p[0],
        source_title: Some("Ông lái đò".into()),
        merged_utc_ms: 5,
        can_undo: true,
        blocked_by: None,
    };
    assert_eq!(list_merges(&f.v, f.p[1]).unwrap(), [entry]);
    f.unjoin(done.merge_id).unwrap();
    assert_eq!(list_merges(&f.v, f.p[1]).unwrap(), []);
    // Dấu phủ mọi hàng của hai hồ sơ, nên bằng dấu cũ nghĩa là đã trả đủ.
    assert_eq!(f.preview(0, 1), seen);
    assert_eq!((linked(&f, 0), linked(&f, 1)), (Some(7), None));
    let error = f.commit(0, 1, op, &seen.stamp).unwrap_err();
    assert_eq!(error.code, "conflict.state");
}

// Nghiệm thu: bậc, kỹ năng và dữ kiện của quan hệ trùng, cả phần không chuyển được.
#[test]
fn rows_that_stay_behind_are_not_counted() {
    let f = Case::reviewed_for_preview();
    let (r, _) = f.duplicate_edges();
    let moved = f.state(r, 9, 11, r#""thân""#);
    // Hai bên cùng ghi một dữ kiện thì bản của nguồn ở lại; dữ kiện đã gỡ chuyển mà không đếm.
    f.fact(0, 3, A);
    f.fact(1, 3, A);
    let removed = f.facts(0, |mut x| {
        x.attribute_code = "other";
        x.record_from(OpId::new(), B, facts::Bound::Chapter(f.ch[5]), 4)
            .unwrap()
            .fact_id
    });
    f.exec(
        "UPDATE moc_fact_states SET removed_utc_ms=5 WHERE fact_id=?",
        [removed.as_bytes()],
    );
    let counts = f.preview(0, 1).totals.counts;
    assert_eq!((counts.rank_holdings, counts.learned_skills), (1, 1));
    assert_eq!(counts.facts, 1);
    assert_eq!(counts.active_relations, 3);
    let done = f.join(0, 1);
    assert_eq!(done.totals.counts, counts);
    let parts = &f.log(done.merge_id)["parts"];
    assert_eq!(parts["m03_rel"]["holdings"].as_array().unwrap().len(), 1);
    assert_eq!(parts["m03_rel"]["learned"].as_array().unwrap().len(), 1);
    assert_eq!(f.owner(moved), f.p_relation_kept(r));
    // Một dữ kiện hồ sơ đã gỡ và một dữ kiện quan hệ.
    assert_eq!(parts["m07_moc"].as_array().unwrap().len(), 2);
}

// P-K22 ca 6c: đích chưa có loại nhận loại của nguồn trước, nên kỹ năng theo về đủ.
#[test]
fn skills_follow_the_type_the_destination_gains() {
    let f = Case::reviewed_for_preview();
    f.exec(
        "DELETE FROM wiki_profile_types WHERE profile_id=?",
        [f.p[1].as_bytes()],
    );
    let learned = |who: usize| {
        f.number(
            "SELECT count(*) FROM rel_skill_learned WHERE learner_id=?",
            [f.p[who].as_bytes()],
        )
    };
    let before = (learned(0), learned(1));
    let seen = f.preview(0, 1);
    assert_eq!(seen.totals.counts.learned_skills, 1);
    let done = f.join(0, 1);
    assert_eq!(done.totals.counts, seen.totals.counts);
    assert_eq!((learned(0), learned(1)), (before.0 - 1, before.1 + 1));
    f.unjoin(done.merge_id).unwrap();
    assert_eq!((learned(0), learned(1)), before);
    assert_eq!(f.preview(0, 1), seen);
}

// P-K22: dữ kiện theo mốc dùng trường lượt gộp tạo ra thì hoàn tác không gỡ trường đó.
#[test]
fn a_fact_keeps_the_field_a_merge_created() {
    for recorded in [false, true] {
        let f = Case::new();
        f.section(0, "overview");
        f.section(1, "overview");
        let scar = NewDefinition {
            code: "scar",
            name: "Dấu vết",
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 0,
        };
        create_definition(&f.v, f.s.0, &scar, &[], 2).unwrap();
        for (who, value) in [(0, "cụt ngón út"), (1, "sẹo ở cằm")] {
            let request = SetAttribute {
                id: Uuid::new_v4(),
                profile_id: f.p[who],
                section_code: "overview",
                attribute_code: "scar",
                position: 0,
                value: &AttributeValue::Text(value.into()),
            };
            set_attribute(&f.v, &request, 4).unwrap();
        }
        let choice = MergeChoice {
            field: MergeField::Attribute {
                section_code: "overview".into(),
                attribute_code: "scar".into(),
            },
            pick: MergePick::Both,
        };
        let stamp = f.preview(0, 1).stamp;
        let merge = f
            .hooked(|hooks| {
                let (from, to) = (f.p[0], f.p[1]);
                merge_previewed(&f.v, OpId::new(), from, to, &stamp, &[choice], 5, hooks)
            })
            .unwrap()
            .merge_id;
        let code = f.log(merge)["profile"]["created_fields"][0]
            .as_str()
            .unwrap()
            .to_owned();
        if recorded {
            let code: &'static str = code.clone().leak();
            f.facts(1, |mut facts| {
                facts.attribute_code = code;
                let from = facts::Bound::Chapter(f.ch[5]);
                facts.record_from(OpId::new(), A, from, 6).unwrap();
            });
        }
        f.unjoin(merge).unwrap();
        let left = f.number(
            "SELECT count(*) FROM wiki_attribute_defs WHERE attribute_code=?",
            [&code],
        );
        assert_eq!(left, u32::from(recorded));
    }
}

impl Case {
    /// Nguồn có hai bậc và hai kỹ năng, một nửa trùng mốc với đích.
    fn reviewed_for_preview() -> Self {
        let f = Case::reviewed(true);
        let copy = |table: &str, id: &str, person: &str| {
            let columns: Vec<String> =
                f.v.read(DbFile::Workspace, |c| {
                    let mut query = c.prepare(&format!("SELECT * FROM {table}"))?;
                    let names = query.column_names().iter().map(|n| n.to_string()).collect();
                    query.query([])?.next()?;
                    Ok(names)
                })
                .unwrap();
            // Cùng hàng nhưng bắt đầu ở Chương khác nên không trùng mốc với ai.
            let values: Vec<_> = columns
                .iter()
                .map(|name| match name.as_str() {
                    n if n == id => "randomblob(16)".into(),
                    "from_mode" => "'chapter'".into(),
                    "from_chapter_id" => "?2".into(),
                    n => n.to_owned(),
                })
                .collect();
            f.exec(
                &format!(
                    "INSERT INTO {table} ({}) SELECT {} FROM {table} WHERE {person}=?1",
                    columns.join(","),
                    values.join(",")
                ),
                params![f.p[0].as_bytes(), f.ch[7].to_bytes()],
            );
        };
        copy("rel_rank_holdings", "holding_id", "holder_id");
        copy("rel_skill_learned", "learn_id", "learner_id");
        f
    }
    /// Quan hệ đang dùng còn lại của cặp trùng.
    fn p_relation_kept(&self, archived: Uuid) -> Uuid {
        self.v
            .read(DbFile::Workspace, |c| {
                Ok(Uuid::from_bytes(c.query_row(
                    "SELECT b.relation_id FROM rel_relations a JOIN rel_relations b
                       ON b.type_id=a.type_id AND b.source_id=a.source_id
                       AND b.target_id=a.target_id AND b.relation_id<>a.relation_id
                     JOIN objects ON object_id=b.relation_id
                     WHERE a.relation_id=? AND lifecycle='active'",
                    [archived.as_bytes()],
                    |r| r.get(0),
                )?))
            })
            .unwrap()
    }
}

// Ca 2 và bất biến 2: mỗi thay đổi ở một trong bốn mô-đun, ở bên nào cũng làm dấu cũ hết hiệu lực.
#[test]
fn any_change_after_the_preview_is_stale() {
    let (f, page) = goal();
    let question = f.ask("Ai gác bến?", &[2]);
    let field = Uuid::new_v4();
    let mut stamps = std::collections::BTreeSet::new();
    let mut step = |change: &dyn Fn()| {
        let stamp = f.preview(0, 1).stamp;
        change();
        f.stale(&stamp);
        assert!(stamps.insert(stamp));
    };
    step(&|| {
        f.edge("kính trọng", 0, 2, None);
    });
    step(&|| {
        f.edge("kính trọng", 1, 4, None);
    });
    step(&|| f.answer(question, 0));
    step(&|| f.answer(question, 1));
    step(&|| {
        f.fact(0, 8, B);
    });
    step(&|| {
        f.fact(1, 9, B);
    });
    step(&|| f.enemy(field, 3, 0));
    step(&|| f.enemy(field, 3, 1));
    step(&|| {
        f.enemy(Uuid::new_v4(), 0, 4);
    });
    step(&|| rename_profile(&f.v, OpId::new(), f.p[1], "Ông Sáu", 5).unwrap());
    step(&|| {
        add_alias(&f.v, OpId::new(), f.p[0], "Sáu lái đò", 5).unwrap();
    });
    step(&|| set_profile_types(&f.v, OpId::new(), f.p[0], &[], 5).unwrap());
    step(&|| {
        f.v.write(DbFile::Workspace, |tx| {
            page.decide(tx, 7, LinkDecision::Confirm { profile_id: f.p[0] });
            Ok(())
        })
        .unwrap()
    });
    step(&|| {
        f.join(4, 0);
    });
    // Vừa vào Lưu trữ thì tác giả phải xem lại, chứ không chỉ nhận lý do mới.
    step(&|| archive_profile(&f.v, &archive_op(f.p[0])).unwrap());
}

fn archive_op(root_object_id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now: 6,
    }
}

// Bất biến 2: sửa chữ trong bài không tính, thêm bài thì tính, bỏ bài rồi viết bài mới cũng tính.
#[test]
fn only_the_set_of_bodies_counts() {
    let f = Case::new();
    f.section(1, "overview");
    let before = f.preview(0, 1).stamp;
    let target = create_section_body(&f.v, OpId::new(), f.p[1], "overview", 5).unwrap();
    f.stale(&before);
    let stamp = f.preview(0, 1).stamp;
    let mut body = Page::open(&f, target);
    body.save("Ông Sáu chống sào.");
    assert_eq!(f.preview(0, 1).stamp, stamp);
    f.exec(
        "UPDATE wiki_sections SET body_doc_id=NULL WHERE profile_id=?",
        [f.p[1].as_bytes()],
    );
    create_section_body(&f.v, OpId::new(), f.p[1], "overview", 7).unwrap();
    f.stale(&stamp);
    f.join(0, 1);
}

// Ca 3: hai kiểu chuỗi đều nêu lượt đang chặn, và danh sách nói cùng một điều.
#[test]
fn a_blocked_undo_names_the_blocking_merge() {
    for through in [true, false] {
        let f = Case::new();
        f.fact(0, 3, A);
        let first = f.join(0, if through { 1 } else { 2 }).merge_id;
        let last = f.join(1, 2).merge_id;
        let error = f.unjoin(first).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail, Some(last.to_string()));
        let f = f.reopen();
        for asked in [1, 2] {
            let listed: Vec<_> = list_merges(&f.v, f.p[asked])
                .unwrap()
                .into_iter()
                .map(|e| (e.merge_id, e.can_undo, e.blocked_by))
                .collect();
            assert_eq!(listed, [(last, true, None), (first, false, Some(last))]);
        }
        f.unjoin(last).unwrap();
        f.unjoin(first).unwrap();
    }
}

// Ca 4: trường trỏ tới hồ sơ khác đã chuyển rồi bị sửa.
#[test]
fn a_replaced_field_blocks_undo() {
    let f = Case::new();
    f.enemy_field();
    let field = Uuid::new_v4();
    f.enemy(field, 2, 0);
    let id = f.join(0, 1).merge_id;
    f.enemy(field, 2, 3);
    assert_eq!(f.unjoin(id).unwrap_err().code, "conflict.state");
    assert_eq!(resolve_profile(&f.v, f.p[0]).unwrap(), f.p[1]);
    let entry = &list_merges(&f.v, f.p[1]).unwrap()[0];
    assert_eq!((entry.can_undo, entry.blocked_by), (false, None));
}

// Ca 5: công cụ tắt vẫn được đếm, vẫn chuyển và được nêu tên.
#[test]
fn disabled_tools_still_count_and_move() {
    let (f, _) = goal();
    let on = f.preview(0, 1);
    for key in ["wiki.prop", "wiki.rel"] {
        f.feature(key, false);
    }
    let seen = f.preview(0, 1);
    assert_eq!(seen.totals.counts, on.totals.counts);
    assert_eq!(seen.totals.off_features, ["wiki.rel", "wiki.prop"]);
    let op = OpId::new();
    let done = f.commit(0, 1, op, &seen.stamp).unwrap();
    assert_eq!(done.totals, seen.totals);
    for key in ["wiki.prop", "wiki.rel"] {
        f.feature(key, true);
    }
    // Kết quả gửi lại giữ điều đã nói lúc gộp, dù công cụ nay đã bật.
    assert_eq!(f.commit(0, 1, op, &seen.stamp).unwrap(), done);
    let left = "SELECT (SELECT count(*) FROM rel_relations WHERE ?1 IN (source_id, target_id))
        + (SELECT count(*) FROM prop_participants WHERE subject_id=?1)
        + (SELECT count(*) FROM prop_answers WHERE answer_profile_id=?1)";
    assert_eq!(f.number(left, [f.p[0].as_bytes()]), 0);
}

thread_local! { static STATEMENTS: Counter<usize> = const { Counter::new(0) }; }

/// Đứng đầu danh sách để đếm mọi câu SQL chạy sau nó trên cùng kết nối.
struct Trace;
impl ProfileMergeHook for Trace {
    fn part(&self) -> &'static str {
        "trace"
    }
    fn survey(
        &self,
        tx: &Transaction,
        _: Uuid,
        _: Uuid,
        _: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        tx.trace_v2(
            TraceEventCodes::SQLITE_TRACE_STMT,
            Some(|_| STATEMENTS.set(STATEMENTS.get() + 1)),
        );
        Ok(())
    }
    fn holdings(&self, _: &Transaction, _: Uuid) -> Result<Vec<&'static str>, AppError> {
        Ok(Vec::new())
    }
    fn merge(&self, _: &Transaction, _: &ProfileMerge) -> Result<MergePart, AppError> {
        unreachable!("only previews are traced")
    }
    fn undo(&self, _: &Transaction, _: &ProfileMerge, _: &Value) -> Result<(), AppError> {
        unreachable!("only previews are traced")
    }
}

// Ca 7: số câu SQL như nhau với vài chỗ dùng và với 2.000 chỗ dùng, cả ở quan hệ trùng.
#[test]
fn statement_count_does_not_grow_with_uses() {
    let measure = |relations: usize, places: usize| {
        let f = Case::new();
        f.feature("wiki.prop", true);
        f.enemy_field();
        for n in 0..relations {
            let (r, kept) = f.duplicate_edges_at(n);
            f.state(r, 1, 2, &format!("{n}"));
            f.state(kept, 5, 6, &format!("{n}"));
            f.ask(&format!("Câu {n}?"), &[0]);
            f.enemy(Uuid::new_v4(), 2, 0);
        }
        for n in 1..relations.min(10) {
            f.fact(0, n, &format!("\"{n}\""));
        }
        let _page = f.links(0, places);
        STATEMENTS.set(0);
        let seen = f
            .hooked(|hooks| {
                let mut traced: Vec<&dyn ProfileMergeHook> = vec![&Trace];
                traced.extend(hooks);
                preview_merge(&f.v, f.p[0], f.p[1], &traced)
            })
            .unwrap();
        let counts = seen.totals.counts;
        assert_eq!(counts.active_relations as usize, relations);
        assert_eq!(counts.propositions as usize, relations);
        assert_eq!(counts.text_places as usize, places);
        (STATEMENTS.get(), seen.source.links)
    };
    let (few, _) = measure(2, 2);
    let (many, links) = measure(60, 1_800);
    assert!(few > 0);
    assert!(links >= 2_000, "{links}");
    assert_eq!(few, many);
}

impl Case {
    /// Cặp trùng thứ `n`: hai hồ sơ cùng quan hệ với một người mới.
    fn duplicate_edges_at(&self, n: usize) -> (Uuid, Uuid) {
        let request = NewProfile {
            op_id: OpId::new(),
            scope_id: self.s.0,
            title: &format!("Người {n}"),
            type_codes: &["character"],
        };
        let other = create_profile(&self.v, &request, 1).unwrap();
        let edge = |who: usize| {
            let id = self.edge("trung thành với", who, 4, None);
            self.exec(
                "UPDATE rel_relations SET target_id=? WHERE relation_id=?",
                params![other.as_bytes(), id.as_bytes()],
            );
            id
        };
        (edge(0), edge(1))
    }
}

/// Lý do của lượt gộp thẳng phải là lý do xem trước đã nêu.
fn blocked(f: &Case, a: usize, b: usize, code: &str) {
    let seen = f.preview(a, b);
    assert_eq!(serde_json::to_value(seen.block).unwrap(), json!(code));
    let hooks: &[&dyn ProfileMergeHook] = &[];
    for error in [
        f.commit(a, b, OpId::new(), &seen.stamp).unwrap_err(),
        merge_profiles_with_hooks(&f.v, OpId::new(), f.p[a], f.p[b], 5, hooks).unwrap_err(),
    ] {
        assert_eq!(error.code, "conflict.state");
        let detail: Value = serde_json::from_str(&error.detail.unwrap()).unwrap();
        assert_eq!(detail, json!({"reason": code}));
    }
    assert_eq!(f.number("SELECT count(*) FROM wiki_merges", []), 0);
}

// Ca 8.
#[test]
fn blocked_pairs_name_the_same_reason_everywhere() {
    let mut f = Case::new();
    let set = |f: &Case, who: usize, types: &[&str]| {
        set_profile_types(&f.v, OpId::new(), f.p[who], types, 5).unwrap();
    };
    set(&f, 0, &["character", "creature"]);
    set(&f, 1, &["place", "item"]);
    blocked(&f, 0, 1, "other_type");
    // Có một loại chung, hoặc ít nhất một bên chưa có loại, thì không vướng.
    set(&f, 1, &["place", "creature"]);
    assert_eq!(f.preview(0, 1).block, None);
    set(&f, 1, &[]);
    assert_eq!(f.preview(0, 1).block, None);
    assert_eq!(f.preview(1, 0).block, None);
    set(&f, 0, &[]);
    assert_eq!(f.preview(0, 1).block, None);

    // P-K09: nguồn có bài thì vẫn gộp được, xem trước đếm bài sẽ chuyển.
    f.write_body(0, "overview");
    let seen = f.preview(0, 1);
    assert_eq!((seen.block, seen.totals.counts.bodies), (None, 1));
    // Bài ở hồ sơ giữ lại thì không phải chuyển.
    let turned = f.preview(1, 0);
    assert_eq!((turned.block, turned.totals.counts.bodies), (None, 0));

    archive_profile(&f.v, &archive_op(f.p[2])).unwrap();
    blocked(&f, 2, 3, "archived");
    blocked(&f, 3, 2, "archived");

    let story = lib_story_create(&f.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    cfg_module_set(
        &f.v,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story),
            change: ModuleChange::Feature {
                feature_key: "wiki.prof".into(),
                enabled: true.into(),
            },
        },
        2,
    )
    .unwrap();
    f.p[4] = create_profile(
        &f.v,
        &NewProfile {
            op_id: OpId::new(),
            scope_id: story.0,
            title: "Ông Sáu",
            type_codes: &["character"],
        },
        1,
    )
    .unwrap();
    blocked(&f, 3, 4, "other_scope");
}

// Hợp đồng: bài đang hiện mà mục cùng mã ở đích đang ẩn thì xem trước nêu riêng.
#[test]
fn a_body_landing_in_a_hidden_section_is_counted_apart() {
    let f = Case::new();
    for section in ["overview", "personality"] {
        f.write_body(0, section);
        f.section(1, section);
    }
    f.exec(
        "UPDATE wiki_sections SET hidden=1 WHERE profile_id=? AND section_code='personality'",
        [f.p[1].as_bytes()],
    );
    let seen = f.preview(0, 1);
    let counts = &seen.totals.counts;
    assert_eq!((counts.bodies, counts.bodies_into_hidden), (2, 1));
    // Viết thêm một bài ở nguồn sau lúc xem trước thì phải xem lại.
    f.write_body(0, "abilities");
    f.stale(&seen.stamp);
    let seen = f.preview(0, 1);
    let op = OpId::new();
    let done = f.commit(0, 1, op, &seen.stamp).unwrap();
    assert_eq!(done.totals, seen.totals);
    assert_eq!(done.totals.counts.bodies, 3);
    // Gửi lại trả y kết quả cũ, kể cả mục đang ẩn.
    assert_eq!(done.hidden_bodies.len(), 1);
    assert_eq!(f.commit(0, 1, op, &seen.stamp).unwrap(), done);
}

// Ca 9 và 11.
#[test]
fn sides_and_warning_signs() {
    let f = Case::new();
    f.enemy_field();
    f.enemy(Uuid::new_v4(), 1, 3);
    f.enemy(Uuid::new_v4(), 2, 0);
    let _page = f.links(1, 3);
    let seen = f.preview(0, 1);
    let sides = |p: &MergePreview| [&p.source, &p.destination].map(|s| (s.fields, s.links));
    assert_eq!(sides(&seen), [(0, 1), (1, 3)]);
    assert_eq!(seen.fields_left, 0);
    let turned = f.preview(1, 0);
    assert_eq!(sides(&turned), [(1, 3), (0, 1)]);
    // P-K22: trường sang đích hoặc chờ chọn, không còn trường nào ở lại.
    assert_eq!((turned.fields_left, turned.added.len()), (0, 1));

    // «Ông lái đò» và «Lão Lục» không chung từ nào, và chưa có quan hệ.
    assert!(seen.unrelated && seen.no_shared_word);
    // «ĐÒ dọc» bỏ dấu chung từ «do» với «Ông lái đò».
    add_alias(&f.v, OpId::new(), f.p[1], "ĐÒ dọc", 5).unwrap();
    f.edge("là một với", 1, 0, None);
    let seen = f.preview(0, 1);
    assert!(!seen.unrelated && !seen.no_shared_word);
}
