//! Nghiệm thu P-A97: dời nhiều Bản thảo một lượt, xếp chỗ, hoàn tác cả lượt.
use std::num::NonZeroUsize;

use super::{
    archive_commands::{get, rejects, save},
    *,
};
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n2_library::{
        DraftMove, DraftSort, LibDraftsMoveReq, LibDraftsMoveUndoReq, VaultArchiveReq,
        VolumeDeleteMode, draft_moves::DRAFTS_PER_MOVE, lib_drafts_move, lib_drafts_move_undo,
        vault_archive,
    },
};

struct Shelf {
    test: TestVault,
    story: StoryId,
    context: ContextId,
    library: ContextId,
    first: VolumeId,
    second: VolumeId,
}

impl Shelf {
    fn new() -> Self {
        let test = TestVault::new();
        let v = test.vault();
        let story = story(v);
        let context = main_context(v, story);
        let first = volume(v, story);
        // Quyển trống thì lần tạo sau mở lại chính nó, nên đặt sẵn một Chương.
        chapter(v, story, Some(first));
        let second = volume(v, story);
        chapter(v, story, Some(second));
        Self {
            story,
            context,
            library: library_context(v),
            first,
            second,
            test,
        }
    }

    fn v(&self) -> &Vault {
        self.test.vault()
    }

    /// Các bản có tên, vì bản còn trống và không tên thì lần tạo sau mở lại chính nó.
    fn drafts(&self, context: ContextId, volume: Option<VolumeId>, count: usize) -> Vec<DocId> {
        (0..count)
            .map(|n| create_draft(self.v(), context, volume, &format!("Nháp {n}")))
            .collect()
    }

    fn req(
        &self,
        from: ContextId,
        volume: Option<VolumeId>,
        moves: &[(DocId, Option<DocId>)],
    ) -> LibDraftsMoveReq {
        LibDraftsMoveReq {
            op_id: OpId::new(),
            from_context_id: from,
            story_id: self.story,
            volume_id: volume,
            moves: moves
                .iter()
                .map(|&(doc_id, before_doc_id)| DraftMove {
                    doc_id,
                    before_doc_id,
                })
                .collect(),
        }
    }

    fn run(&self, req: &LibDraftsMoveReq) -> Result<OpId, AppError> {
        lib_drafts_move(&Editor::new(self.v().clone()), req.clone(), 20, &[]).map(|res| {
            assert_eq!(res.context_id, self.context);
            req.op_id
        })
    }

    /// Dời trong Truyện.
    fn shift(&self, volume: Option<VolumeId>, moves: &[(DocId, Option<DocId>)]) -> OpId {
        self.run(&self.req(self.context, volume, moves)).unwrap()
    }

    /// Đưa từ Thư viện vào cuối nơi nhận, theo đúng dãy.
    fn bring(&self, volume: Option<VolumeId>, docs: &[DocId]) -> OpId {
        let moves: Vec<_> = docs.iter().map(|doc| (*doc, None)).collect();
        self.run(&self.req(self.library, volume, &moves)).unwrap()
    }

    fn undo(&self, move_op_id: OpId) -> Result<(), AppError> {
        self.undo_with(&Editor::new(self.v().clone()), move_op_id)
    }

    fn undo_with(&self, editor: &Editor, move_op_id: OpId) -> Result<(), AppError> {
        let req = LibDraftsMoveUndoReq {
            op_id: OpId::new(),
            move_op_id,
        };
        lib_drafts_move_undo(editor, req, 30, &[]).map(|_| ())
    }

    /// Lượt bị từ chối không ghi gì. Trả các bản được nêu tên và lý do.
    fn refused(
        &self,
        code: &str,
        run: impl FnOnce() -> Result<(), AppError>,
    ) -> Vec<(String, String)> {
        let before = table_snapshot(self.v());
        let error = run().unwrap_err();
        assert_eq!(error.code, code, "{error:?}");
        assert_eq!(table_snapshot(self.v()), before);
        error
            .fields
            .unwrap_or_default()
            .into_iter()
            .map(|field| (field.field, field.reason_key))
            .collect()
    }

    fn order(&self, volume: Option<VolumeId>) -> Vec<DocId> {
        self.page(volume, None, None)
    }

    fn page(
        &self,
        volume: Option<VolumeId>,
        offset: Option<i64>,
        limit: Option<i64>,
    ) -> Vec<DocId> {
        let req = LibDraftListReq {
            context_id: self.context,
            volume_id: volume,
            offset,
            limit: limit.or(Some(500)),
            sort: Some(DraftSort::Manual),
        };
        let listed = lib_draft_list(self.v(), req).unwrap().drafts;
        listed.into_iter().map(|draft| draft.doc_id).collect()
    }

    fn in_library(&self) -> i64 {
        let req = LibDraftListReq {
            context_id: self.library,
            volume_id: None,
            offset: None,
            limit: None,
            sort: None,
        };
        lib_draft_list(self.v(), req).unwrap().total
    }

    fn delete(&self, volume: VolumeId) -> OpId {
        let req = delete_req(self.story, volume, Some(VolumeDeleteMode::MoveToStory));
        lib_volume_delete(self.v(), req, 25).unwrap();
        req.op_id
    }

    fn undo_delete(&self, deletion: OpId) {
        undo_volume_delete(self.v(), OpId::new(), deletion, 40, &[]).unwrap();
    }

    fn undo_restore(&self, doc: DocId, restore: OpId) -> Result<(), AppError> {
        let req = VaultArchiveReq {
            op_id: OpId::new(),
            object_id: doc.0,
            undo_of_op_id: Some(restore),
            hide_turns: None,
        };
        vault_archive(self.v(), &Editor::new(self.v().clone()), req, 50, &[], &[]).map(|_| ())
    }

    fn execute(&self, sql: &str, params: impl rusqlite::Params) {
        self.v()
            .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, params)?))
            .unwrap();
    }

    fn rescue(&self, context: ContextId, doc: DocId) {
        self.execute(
            "INSERT INTO local_rescue_buffers (workspace_key, pane_id, doc_id, context_id,
                                               base_revision_id, content, saved_utc_ms)
             SELECT 'main-1', 'draft', doc_id, context_id, working_revision_id, '{}', 9
             FROM doc_heads WHERE doc_id = ?1 AND context_id = ?2",
            params![doc.to_bytes(), context.to_bytes()],
        );
    }

    /// Hai bản ở ngoài Quyển trùng khóa, như sau khi xóa hai Quyển. Trả lượt xóa của từng Quyển.
    fn delete_both(&self) -> (OpId, OpId) {
        let deletions = (self.delete(self.first), self.delete(self.second));
        let keys = self.keys(None);
        assert!(keys.windows(2).any(|pair| pair[0] == pair[1]), "{keys:?}");
        deletions
    }

    fn keys(&self, volume: Option<VolumeId>) -> Vec<String> {
        self.order(volume)
            .into_iter()
            .filter_map(|doc| draft_placement(self.v(), self.context, doc))
            .map(|(_, key)| key)
            .collect()
    }
}

fn blocked(doc: DocId, reason: &str) -> (String, String) {
    (doc.0.to_string(), reason.into())
}

// Ca 1: 35 bản theo thứ tự đã chọn, không theo thứ tự tạo; hoàn tác cả lượt.
#[test]
fn case_01_moves_35_drafts_in_the_chosen_order_and_back() {
    let mut s = Shelf::new();
    let mut docs = s.drafts(s.library, None, 35);
    docs.reverse();
    docs.swap(3, 20);
    let texts: Vec<_> = docs
        .iter()
        .map(|doc| doc_snapshot(s.v(), s.library, *doc))
        .collect();
    let op = s.bring(Some(s.first), &docs);
    s.test.reopen();
    assert_eq!(s.order(Some(s.first)), docs);
    assert!(list_drafts(s.v(), s.library, None).is_empty());
    let recorded: (i64, i64) = s
        .v()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(DISTINCT op_id), count(*) FROM structure_op_items
                 WHERE object_kind = 'doc'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(recorded, (1, 35));

    s.undo(op).unwrap();
    s.test.reopen();
    assert!(s.order(Some(s.first)).is_empty());
    assert_eq!(s.in_library(), 35);
    for (doc, text) in docs.iter().zip(texts) {
        assert_eq!(draft_placement(s.v(), s.library, *doc), None);
        assert_eq!(doc_snapshot(s.v(), s.library, *doc), text);
    }
}

// Bất biến 2: ngắt trước commit, ở cả hai chiều, thì không bản nào đổi chỗ.
#[test]
fn interrupted_move_or_undo_changes_nothing() {
    let s = Shelf::new();
    let docs = s.drafts(s.library, None, 3);
    let moves: Vec<_> = docs.iter().map(|doc| (*doc, None)).collect();
    let stopped = |point, run: &dyn Fn() -> Result<(), AppError>| {
        let before = table_snapshot(s.v());
        let (result, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], run).unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), point));
        assert_eq!(table_snapshot(s.v()), before);
    };
    stopped("n2.drafts_move.before_commit", &|| {
        s.run(&s.req(s.library, Some(s.first), &moves)).map(|_| ())
    });
    let op = s.bring(Some(s.first), &docs);
    stopped("n2.drafts_move_undo.before_commit", &|| s.undo(op));
    s.undo(op).unwrap();
}

// Ca 2: dời trong cùng Truyện chỉ đổi chỗ xếp, Doc và ngữ cảnh giữ nguyên.
#[test]
fn case_02_moves_inside_the_story_without_touching_docs() {
    let s = Shelf::new();
    let docs = s.drafts(s.context, Some(s.first), 3);
    save_draft_with_resume(s.v(), s.context, docs[1], "Nước lên");
    let before = doc_snapshot(s.v(), s.context, docs[1]);
    let op = s.shift(Some(s.second), &[(docs[1], None), (docs[2], Some(docs[1]))]);
    assert_eq!(s.order(Some(s.first)), [docs[0]]);
    assert_eq!(s.order(Some(s.second)), [docs[2], docs[1]]);
    let out = s.shift(None, &[(docs[1], None)]);
    assert_eq!(s.order(None), [docs[1]]);
    assert_eq!(doc_snapshot(s.v(), s.context, docs[1]), before);
    // Đã dời tiếp thì lượt trước không hoàn tác được, và nêu đúng bản đó.
    assert_eq!(
        s.refused("conflict.state", || s.undo(op)),
        [blocked(docs[1], "moved")]
    );
    s.undo(out).unwrap();
    s.undo(op).unwrap();
    assert_eq!(s.order(Some(s.first)), docs);
}

// Ca 3: chưa sửa thì về Thư viện; có mốc viết trong Truyện thì nêu đúng bản đó, kể cả gõ lại như cũ.
#[test]
fn case_03_undo_refuses_drafts_written_in_the_story() {
    let s = Shelf::new();
    let docs = s.drafts(s.library, None, 3);
    save_draft_with_resume(s.v(), s.library, docs[1], "Nước lên");
    let before = doc_snapshot(s.v(), s.library, docs[1]);
    let op = s.bring(Some(s.first), &docs);
    s.undo(op).unwrap();
    assert_eq!(doc_snapshot(s.v(), s.library, docs[1]), before);
    let owners: i64 = s
        .v()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM docs d JOIN objects o ON o.object_id = d.doc_id
                   OR o.object_id IN (SELECT version_id FROM doc_versions v WHERE v.doc_id = d.doc_id)
                 WHERE d.title LIKE 'Nháp%'
                   AND o.owner_scope_id <> (SELECT scope_id FROM contexts WHERE context_id = ?1)",
                [s.library.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(owners, 0);

    let op = s.bring(Some(s.first), &docs);
    save_draft_with_resume(s.v(), s.context, docs[1], "Nước xuống");
    save_draft_with_resume(s.v(), s.context, docs[1], "Nước lên");
    assert_eq!(
        s.refused("conflict.state", || s.undo(op)),
        [blocked(docs[1], "edited")]
    );
    // Vẫn dời được sang Quyển khác.
    s.shift(Some(s.second), &[(docs[1], None)]);
}

// Ca 4: mỗi bản còn dữ liệu của Truyện đều được nêu, không chỉ bản đầu.
#[test]
fn case_04_undo_names_every_draft_with_story_data() {
    let s = Shelf::new();
    let docs = s.drafts(s.library, None, 4);
    save_draft_with_resume(s.v(), s.library, docs[3], "Nước lên");
    let op = s.bring(None, &docs);
    for doc in &docs[1..3] {
        s.execute(
            "INSERT INTO wiki_suggestion_marks (context_id, doc_id, suggestion_key, mark)
             VALUES (?1, ?2, 'k', 'later')",
            params![s.context.to_bytes(), doc.to_bytes()],
        );
    }
    // Neo trên mốc cũ của Thư viện, căn cứ cho một đối tượng của Truyện.
    let anchor = read_anchor(s.v(), s.context, docs[3]);
    s.execute(
        "INSERT INTO relation_evidence (evidence_id, context_id, link_object_id, link_kind,
                                        anchor_id, binding_no, basis_role, created_utc_ms)
         VALUES (?1, ?2, ?3, 'volume', ?4, 1, 'source', 6)",
        params![
            Uuid::new_v4().as_bytes(),
            s.context.to_bytes(),
            s.first.to_bytes(),
            anchor.as_bytes()
        ],
    );
    assert_eq!(
        s.refused("conflict.state", || s.undo(op)),
        [1, 2, 3].map(|n| blocked(docs[n], "in_use"))
    );
}

// Ca 5: lên, xuống, tới một chỗ bất kỳ, ở Truyện và ở Quyển, bền sau khi mở lại.
#[test]
fn case_05_places_drafts_anywhere_and_keeps_the_order() {
    let mut s = Shelf::new();
    for volume in [None, Some(s.first)] {
        s.drafts(s.context, volume, 5);
        // Bản tạo cùng mili giây xếp theo ID, nên lấy dãy đang hiện làm gốc.
        let d = s.order(volume);
        s.shift(volume, &[(d[3], Some(d[2]))]);
        assert_eq!(s.order(volume), [d[0], d[1], d[3], d[2], d[4]]);
        s.shift(volume, &[(d[0], Some(d[3]))]);
        assert_eq!(s.order(volume), [d[1], d[0], d[3], d[2], d[4]]);
        s.shift(volume, &[(d[1], None), (d[4], Some(d[0]))]);
        // Bất biến 4: sửa chữ không đổi thứ tự.
        save_draft_with_resume(s.v(), s.context, d[2], "Sửa sau cùng");
        s.test.reopen();
        assert_eq!(s.order(volume), [d[4], d[0], d[3], d[2], d[1]]);
    }
}

// Ca 5b: chèn vào giữa hai bản trùng khóa; hoàn tác xóa Quyển sau đó vẫn đưa bản thảo về Quyển.
#[test]
fn case_05b_inserts_between_equal_keys_and_keeps_volume_undo() {
    let s = Shelf::new();
    let a = s.drafts(s.context, Some(s.first), 3);
    let b = s.drafts(s.context, Some(s.second), 3);
    let (_, second) = s.delete_both();
    let mut order = s.order(None);
    let new = s.drafts(s.library, None, 1)[0];
    s.run(&s.req(s.library, None, &[(new, Some(order[1]))]))
        .unwrap();
    order.insert(1, new);
    assert_eq!(s.order(None), order);
    s.undo_delete(second);
    assert_eq!(s.order(Some(s.second)), b);
    order.retain(|doc| !b.contains(doc));
    assert_eq!(s.order(None), order);
    assert_eq!(order.len(), a.len() + 1);
}

// Ca 5b, kề bên: cấp lại khóa không làm lượt dời trước đó mất hoàn tác, kể cả bản đã rời chỗ chứa này.
#[test]
fn case_05b_renewed_keys_keep_earlier_moves_undoable() {
    let s = Shelf::new();
    s.drafts(s.context, Some(s.first), 3);
    s.drafts(s.context, Some(s.second), 3);
    let third = volume(s.v(), s.story);
    chapter(s.v(), s.story, Some(third));
    let brought = s.drafts(s.library, None, 3);
    let arrival = s.bring(None, &brought);
    let place = |doc| draft_placement(s.v(), s.context, doc).unwrap();
    let old_key = place(brought[1]).1;
    let departure = s.shift(Some(third), &[(brought[1], None)]);
    s.delete_both();
    // Chỗ đúng của bản đã đi, khi chưa cấp lại khóa: theo khóa cũ rồi theo ID.
    let mut expected: Vec<_> = s.keys(None).into_iter().zip(s.order(None)).collect();
    let anchor = expected[1].1;
    expected.push((old_key.clone(), brought[1]));
    expected.sort_by_key(|(key, doc)| (key.clone(), doc.to_bytes()));

    let last = s.drafts(s.library, None, 1)[0];
    s.run(&s.req(s.library, None, &[(last, Some(anchor))]))
        .unwrap();
    s.undo(departure).unwrap();
    assert_ne!(place(brought[1]).1, old_key, "keys must have been renewed");
    let mut order = s.order(None);
    order.retain(|doc| *doc != last);
    let expected: Vec<_> = expected.into_iter().map(|(_, doc)| doc).collect();
    assert_eq!(order, expected);
    s.undo(arrival).unwrap();
    assert_eq!(s.in_library(), 3);
}

// Ca 5b, kề bên: Quyển trở lại sau khi cấp khóa vẫn dùng dãy khóa của nó, nên bản dời đi trước lúc xóa về đúng giữa.
#[test]
fn case_05b_restored_volume_keeps_its_own_keys() {
    let s = Shelf::new();
    let third = volume(s.v(), s.story);
    chapter(s.v(), s.story, Some(third));
    let a = s.drafts(s.context, Some(s.first), 7);
    s.drafts(s.context, Some(s.second), 7);
    let departure = s.shift(Some(third), &[(a[5], None)]);
    let (first, _) = s.delete_both();
    let new = s.drafts(s.library, None, 1)[0];
    let anchor = s.order(None)[1];
    s.run(&s.req(s.library, None, &[(new, Some(anchor))]))
        .unwrap();
    s.undo_delete(first);
    s.undo(departure).unwrap();
    assert_eq!(s.order(Some(s.first)), a);
}

// Ca 5b, kề bên: hoàn tác lượt khôi phục ra ngoài Quyển trả bản thảo về đúng chỗ trong Quyển.
#[test]
fn case_05b_renewed_keys_keep_outside_restore_undoable() {
    let s = Shelf::new();
    let a = s.drafts(s.context, Some(s.first), 3);
    let b = s.drafts(s.context, Some(s.second), 3);
    save(s.v(), a[1].0).unwrap();
    let group = delete_req(s.story, s.first, Some(VolumeDeleteMode::Archive));
    lib_volume_delete(s.v(), group, 10).unwrap();
    let restore = OpId::new();
    get(s.v(), a[1].0, restore, true).unwrap();
    s.delete(s.second);
    // a[1] và b[1] trùng khóa ở ngoài Quyển.
    let new = s.drafts(s.library, None, 1)[0];
    s.run(&s.req(s.library, None, &[(new, Some(b[2]))]))
        .unwrap();
    assert_eq!(s.order(None).len(), 5);
    s.undo_restore(a[1], restore).unwrap();
    let keys = a
        .iter()
        .map(|doc| draft_placement(s.v(), s.context, *doc).unwrap())
        .collect::<Vec<_>>();
    assert!(keys.iter().all(|(volume, _)| *volume == Some(s.first)));
    assert!(keys[0].1 < keys[1].1 && keys[1].1 < keys[2].1, "{keys:?}");
}

// Ca 5b2: lượt xóa Quyển không tính là lượt dời; lượt dời nhiều bản thì tính.
#[test]
fn case_05b2_restore_undo_ignores_volume_deletion_but_not_moves() {
    for is_moved in [false, true] {
        let s = Shelf::new();
        let doc = s.drafts(s.context, Some(s.first), 1)[0];
        save(s.v(), doc.0).unwrap();
        let restore = OpId::new();
        get(s.v(), doc.0, restore, false).unwrap();
        if is_moved {
            s.shift(Some(s.second), &[(doc, None)]);
            rejects(s.v(), "conflict.state", || s.undo_restore(doc, restore));
        } else {
            s.delete(s.first);
            s.undo_restore(doc, restore).unwrap();
        }
    }
}

// Ca 5b3: bản đã dời khỏi chỗ lượt xóa để lại thì ở nguyên chỗ mới, kể cả khi chỉ xếp lại ngoài Quyển.
#[test]
fn case_05b3_volume_undo_leaves_moved_drafts_alone() {
    let s = Shelf::new();
    let d = s.drafts(s.context, Some(s.first), 3);
    let deletion = s.delete(s.first);
    s.shift(Some(s.second), &[(d[0], None)]);
    s.shift(None, &[(d[2], Some(d[1]))]);
    s.undo_delete(deletion);
    assert_eq!(s.order(Some(s.second)), [d[0]]);
    assert_eq!(s.order(Some(s.first)), [d[1]]);
    assert_eq!(s.order(None), [d[2]]);

    // Rời đi rồi trở lại đúng khóa cũ vẫn là đã dời: Quyển hoàn tác không kéo theo.
    let s = Shelf::new();
    let doc = s.drafts(s.context, Some(s.first), 1)[0];
    let deletion = s.delete(s.first);
    let place = draft_placement(s.v(), s.context, doc);
    s.shift(Some(s.second), &[(doc, None)]);
    s.shift(None, &[(doc, None)]);
    assert_eq!(draft_placement(s.v(), s.context, doc), place);
    s.undo_delete(deletion);
    assert_eq!(s.order(None), [doc]);
}

// Ca 5c: bản chưa có chỗ xếp đứng sau theo giờ tạo; bản đưa vào bằng lệnh mới đứng cuối thật.
#[test]
fn case_05c_unplaced_drafts_get_keys_on_the_first_move() {
    let s = Shelf::new();
    let placed = s.drafts(s.context, Some(s.first), 2);
    s.shift(None, &[(placed[0], None), (placed[1], None)]);
    // Bản rời đi giữ chỗ cũ trước các bản tạo sau nó.
    let departure = s.shift(Some(s.first), &[(placed[1], None)]);
    let loose = s.drafts(s.context, None, 3);
    for (n, doc) in loose.iter().enumerate() {
        s.execute(
            "UPDATE docs SET created_utc_ms = ?2 WHERE doc_id = ?1",
            params![doc.to_bytes(), 1_000 - i64::try_from(n).unwrap()],
        );
    }
    let loose = [loose[2], loose[1], loose[0]];
    assert_eq!(s.order(None), [&placed[..1], &loose[..]].concat());
    let new = s.drafts(s.library, None, 1);
    s.bring(None, &new);
    assert_eq!(s.order(None), [&placed[..1], &loose[..], &new[..]].concat());
    s.undo(departure).unwrap();
    assert_eq!(s.order(None), [&placed[..], &loose[..], &new[..]].concat());

    // Bản chưa có chỗ xếp rời đi rồi hoàn tác cũng về đúng giữa hai bản cũ.
    let s = Shelf::new();
    let loose = s.drafts(s.context, None, 3);
    let origin = s.order(None);
    let op = s.shift(Some(s.first), &[(origin[1], None)]);
    s.drafts(s.context, None, 1);
    s.undo(op).unwrap();
    assert_eq!(s.order(None)[..loose.len()], origin);
}

// Ca 6: hai cách xếp, phân trang không sót không lặp; Thư viện không có «Thứ tự của tôi».
#[test]
fn case_06_lists_by_both_orders_with_stable_pages() {
    let s = Shelf::new();
    let d = s.drafts(s.context, Some(s.first), 7);
    s.shift(Some(s.first), &[(d[6], Some(d[0]))]);
    s.execute("UPDATE docs SET updated_utc_ms = 5", []);
    s.execute(
        "UPDATE docs SET updated_utc_ms = 9 WHERE doc_id = ?1",
        [d[4].to_bytes()],
    );
    let pages: Vec<_> = (0..4)
        .flat_map(|page| s.page(Some(s.first), Some(page * 2), Some(2)))
        .collect();
    assert_eq!(pages, [&d[6..], &d[..6]].concat());
    assert_eq!(list_drafts(s.v(), s.context, Some(s.first))[0].doc_id, d[4]);
    let req = LibDraftListReq {
        context_id: s.library,
        volume_id: None,
        offset: None,
        limit: None,
        sort: Some(DraftSort::Manual),
    };
    let error = lib_draft_list(s.v(), req).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.fields.unwrap()[0].field, "sort");
}

// Ca 7: đổi ngữ cảnh thì nêu đủ bản đang mở và bản vướng lý do khác; dời trong Truyện không xét quyền.
#[test]
fn case_07_names_open_and_rescued_drafts_when_leaving_a_context() {
    let s = Shelf::new();
    let docs = s.drafts(s.library, None, 3);
    let editor = Editor::new(s.v().clone());
    let moves: Vec<_> = docs.iter().map(|doc| (*doc, None)).collect();
    let hold = |context_id, doc_id| {
        editor
            .acquire_edit_rights(DocTarget { context_id, doc_id }, "draft")
            .unwrap()
    };
    let token = hold(s.library, docs[2]);
    s.rescue(s.library, docs[0]);
    let req = s.req(s.library, Some(s.first), &moves);
    let both = [blocked(docs[0], "rescue"), blocked(docs[2], "editing")];
    assert_eq!(
        s.refused("conflict.edit_rights", || {
            lib_drafts_move(&editor, req.clone(), 20, &[]).map(|_| ())
        }),
        both
    );
    editor.release_edit_rights(token).unwrap();
    assert_eq!(
        s.refused("conflict.state", || {
            lib_drafts_move(&editor, req.clone(), 20, &[]).map(|_| ())
        }),
        both[..1]
    );
    s.execute("DELETE FROM local_rescue_buffers", []);
    lib_drafts_move(&editor, req.clone(), 20, &[]).unwrap();

    hold(s.context, docs[2]);
    s.rescue(s.context, docs[0]);
    let inside = s.req(s.context, Some(s.first), &[(docs[2], Some(docs[0]))]);
    lib_drafts_move(&editor, inside.clone(), 20, &[]).unwrap();
    s.undo_with(&editor, inside.op_id).unwrap();
    assert_eq!(
        s.refused("conflict.edit_rights", || s.undo_with(&editor, req.op_id)),
        both
    );
}

// Ca 8: gửi lại cùng mã trả kết quả cũ; khác danh sách, kể cả chỉ khác thứ tự, thì từ chối.
#[test]
fn case_08_replays_the_same_request_only() {
    let s = Shelf::new();
    let docs = s.drafts(s.library, None, 2);
    let req = s.req(
        s.library,
        Some(s.first),
        &[(docs[0], None), (docs[1], None)],
    );
    s.run(&req).unwrap();
    let after = table_snapshot(s.v());
    s.run(&req).unwrap();
    assert_eq!(table_snapshot(s.v()), after);
    let swapped = LibDraftsMoveReq {
        moves: req.moves.iter().rev().copied().collect(),
        ..req.clone()
    };
    s.refused("conflict.state", || s.run(&swapped).map(|_| ()));
    let elsewhere = LibDraftsMoveReq {
        volume_id: Some(s.second),
        ..req.clone()
    };
    s.refused("conflict.state", || s.run(&elsewhere).map(|_| ()));
    // `lib_draft_move` không nhận nhầm mã của lượt nhiều bản.
    let single = LibDraftMoveReq {
        op_id: req.op_id,
        doc_id: docs[0],
        from_context_id: s.library,
        story_id: s.story,
        volume_id: Some(s.first),
    };
    s.refused("conflict.state", || {
        lib_draft_move(&Editor::new(s.v().clone()), single, 20, &[]).map(|_| ())
    });

    let undo = LibDraftsMoveUndoReq {
        op_id: OpId::new(),
        move_op_id: req.op_id,
    };
    let editor = Editor::new(s.v().clone());
    lib_drafts_move_undo(&editor, undo, 30, &[]).unwrap();
    let after = table_snapshot(s.v());
    lib_drafts_move_undo(&editor, undo, 31, &[]).unwrap();
    assert_eq!(table_snapshot(s.v()), after);
    s.refused("conflict.state", || s.undo(req.op_id));
}

// Ca 9, hồi quy: gói mang chỗ xếp nên phục hồi giữ thứ tự, kể cả bản chưa có chỗ xếp.
#[test]
fn case_09_backup_and_restore_keep_the_order() {
    let test = TestVault::new();
    let (restored, (context_id, order)) = restore_from_files(&test, |source| {
        let story_id = story(source);
        let context_id = main_context(source, story_id);
        let docs: Vec<_> = (0..4)
            .map(|n| create_draft(source, context_id, None, &format!("Nháp {n}")))
            .collect();
        let req = LibDraftsMoveReq {
            op_id: OpId::new(),
            from_context_id: context_id,
            story_id,
            volume_id: None,
            moves: vec![DraftMove {
                doc_id: docs[3],
                before_doc_id: Some(docs[0]),
            }],
        };
        lib_drafts_move(&Editor::new(source.clone()), req, 20, &[]).unwrap();
        create_draft(source, context_id, None, "Tạo sau");
        (context_id, manual(source, context_id))
    });
    assert_eq!(order.len(), 5);
    assert_eq!(manual(&restored, context_id), order);
}

fn manual(v: &Vault, context_id: ContextId) -> Vec<DocId> {
    let req = LibDraftListReq {
        context_id,
        volume_id: None,
        offset: None,
        limit: None,
        sort: Some(DraftSort::Manual),
    };
    let drafts = lib_draft_list(v, req).unwrap().drafts;
    drafts.into_iter().map(|draft| draft.doc_id).collect()
}

// Hợp đồng: trần một lượt, yêu cầu sai, bản làm mốc đã đi chỗ khác, một bản hỏng thì cả lượt không ghi.
#[test]
fn rejects_bad_requests_without_writing() {
    let limits: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    assert_eq!(
        limits["thu_vien"]["ban_thao_doi_moi_luot"]["gia_tri"].as_integer(),
        i64::try_from(DRAFTS_PER_MOVE).ok()
    );
    let s = Shelf::new();
    let docs = s.drafts(s.library, None, 3);
    let own = s.drafts(s.context, Some(s.second), 1)[0];
    let many: Vec<_> = (0..=DRAFTS_PER_MOVE)
        .map(|_| (DocId::new(), None))
        .collect();
    for moves in [
        &[][..],
        &[(docs[0], None), (docs[0], None)],
        &[(docs[0], Some(docs[0]))],
        &many,
    ] {
        let named = s.refused("input.invalid", || {
            s.run(&s.req(s.library, None, moves)).map(|_| ())
        });
        assert_eq!(named, [("moves".into(), "invalid".into())]);
    }
    // Đủ trần thì qua phép kiểm số lượng, chỉ vướng vì ID không có thật.
    s.refused("notfound.object", || {
        s.run(&s.req(s.library, None, &many[1..])).map(|_| ())
    });
    let named = s.refused("conflict.stale", || {
        let moves = [(docs[0], None), (docs[1], Some(own))];
        s.run(&s.req(s.library, Some(s.first), &moves)).map(|_| ())
    });
    assert_eq!(named, [blocked(own, "moved")]);
    let named = s.refused("input.invalid", || {
        s.run(&s.req(s.library, None, &[(docs[0], None), (own, None)]))
            .map(|_| ())
    });
    assert_eq!(named[0].0, "from_context_id");
    let other = story(s.v());
    let foreign = volume(s.v(), other);
    s.refused("input.invalid", || {
        s.run(&s.req(s.library, Some(foreign), &[(docs[0], None)]))
            .map(|_| ())
    });
    save(s.v(), docs[1].0).unwrap();
    let named = s.refused("notfound.archived", || {
        s.run(&s.req(s.library, None, &[(docs[0], None), (docs[1], None)]))
            .map(|_| ())
    });
    assert_eq!(named, [blocked(docs[1], "invalid")]);
}

// Bất biến 3: Quyển cũ đã xóa, bản đã vào Lưu trữ, bản đã thành Chương đều được nêu trong một lần từ chối.
#[test]
fn undo_names_every_draft_that_cannot_return() {
    let s = Shelf::new();
    let a = s.drafts(s.context, Some(s.first), 4);
    let moves: Vec<_> = a.iter().map(|doc| (*doc, None)).collect();
    let op = s.shift(Some(s.second), &moves);
    save(s.v(), a[1].0).unwrap();
    let chapter = LibDraftToChapterReq {
        op_id: OpId::new(),
        context_id: s.context,
        doc_id: a[2],
        volume_id: None,
        after_chapter_id: None,
    };
    lib_draft_to_chapter(s.v(), chapter, 22).unwrap();
    s.delete(s.first);
    assert_eq!(
        s.refused("conflict.state", || s.undo(op)),
        [
            blocked(a[0], "volume_gone"),
            blocked(a[1], "moved"),
            blocked(a[2], "moved"),
            blocked(a[3], "volume_gone")
        ]
    );
}

// Miền hỗ trợ: 2.000 bản thảo, một lượt đủ trần, vào chỗ chứa phải cấp lại khóa.
#[test]
#[ignore = "2000 drafts, timing only"]
fn moves_200_of_2000_drafts() {
    let s = Shelf::new();
    let docs = s.drafts(s.library, None, DRAFTS_PER_MOVE);
    s.drafts(s.context, Some(s.first), 900);
    s.drafts(s.context, Some(s.second), 900);
    s.delete_both();
    let started = std::time::Instant::now();
    let op = s.bring(None, &docs);
    let moved = started.elapsed();
    s.undo(op).unwrap();
    eprintln!(
        "move: {moved:?}, undo: {:?}",
        started.elapsed().saturating_sub(moved)
    );
}
