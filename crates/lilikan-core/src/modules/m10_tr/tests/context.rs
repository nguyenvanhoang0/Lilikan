use super::*;
use crate::common::file_ops::TempDir;
use crate::contracts::wiki::v1::*;

struct Wiki {
    cards: Vec<ProfileCard>,
    revision: Uuid,
    off: bool,
}
impl WikiProvider<Connection> for Wiki {
    fn idea_adoptions(
        &self,
        _: &Connection,
        _: IdeaAdoptionsRequest,
    ) -> Result<Vec<IdeaAdoption>, AppError> {
        unreachable!()
    }
    fn attribute_definitions(
        &self,
        _: &Connection,
        _: AttributeDefinitionsRequest,
    ) -> Result<AttributeDefinitionsResult, AppError> {
        unreachable!()
    }
    fn linked_profiles(
        &self,
        _: &Connection,
        r: LinkedProfilesRequest,
    ) -> Result<Vec<LinkedProfile>, AppError> {
        assert_eq!(r.revision_id, Some(self.revision));
        if self.off {
            return Err(AppError::new("contract.provider_off"));
        }
        Ok(self
            .cards
            .iter()
            .take(2)
            .map(|c| LinkedProfile {
                profile_id: c.id,
                link_count: 1,
            })
            .collect())
    }
    fn profile_get(
        &self,
        _: &Connection,
        r: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        if self.off {
            return Err(AppError::new("contract.provider_off"));
        }
        Ok(ProfileGetResult {
            profiles: self
                .cards
                .iter()
                .filter(|c| {
                    r.ids.contains(&c.id) || c.redirected_from.is_some_and(|x| r.ids.contains(&x))
                })
                .cloned()
                .collect(),
            missing: vec![],
        })
    }
    fn resolve(&self, _: &Connection, _: ResolveRequest) -> Result<Uuid, AppError> {
        unreachable!()
    }
    fn find_by_name(
        &self,
        _: &Connection,
        _: FindByNameRequest,
    ) -> Result<Vec<NameMatch>, AppError> {
        unreachable!()
    }
    fn profiles_list(
        &self,
        _: &Connection,
        _: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        unreachable!()
    }
}
fn term(profile_id: Option<Uuid>, text: &str) -> TermInput {
    TermInput {
        profile_id,
        source_lang: "vi".into(),
        target_lang: "en".into(),
        source_text: "Kiếm Tâm".into(),
        target_text: text.into(),
        note: None,
    }
}
fn setup() -> (Fixture, Wiki, Selection) {
    let f = Fixture::new();
    f.set_level(ModuleLevel::Adv);
    let revision = f.save(f.vi_doc, "Chương 3 bí mật");
    let cards = ["Hạnh", "Lão Lục", "Hồ Tâm"].map(|title| ProfileCard {
        id: Uuid::new_v4(),
        title: title.into(),
        summary: None,
        types: vec![],
        names: vec![],
        lifecycle: Lifecycle::Active,
        gender: None,
        redirected_from: None,
    });
    f.vault
        .write(DbFile::Workspace, |tx| {
            for c in &cards {
                tx.execute(
"INSERT INTO objects(object_id, kind, owner_part, owner_scope_id, created_utc_ms,
            updated_utc_ms) VALUES(?1, 'wiki_profile', 'm02_wiki', ?2, 1, 1)",
 params![
 c.id.as_bytes(),f.story_id.to_bytes()])?;
            }
            Ok(())
        })
        .unwrap();
    let req = Selection {
        context_id: f.context_id,
        doc_id: f.vi_doc,
        revision_id: revision,
        target_lang: "en".into(),
        recipient: "A".into(),
        range: Some(0..8),
        scope_note: None,
        items: vec![],
    };
    (
        f,
        Wiki {
            cards: cards.into(),
            revision,
            off: false,
        },
        req,
    )
}

// Nghiệm thu P-M30: chỉ xuất mục được chọn, giữ bản chốt qua sửa và tắt tính năng.
#[test]
fn approved_snapshot_survives_edits() {
    let (f, w, mut r) = setup();
    let story = f.story_id;
    let (id, draft, term_id) = f
        .vault
        .write(DbFile::Workspace, |tx| {
            let a = save_term(tx, story, None, &term(None, "Heart Sword"))?;
            let mut b = term(None, "Old Six");
            b.source_text = "Lão Lục".into();
            let other = save_term(tx, story, None, &b)?;
            assert!(terms(tx, story)?.iter().all(|t| t.status == "pending"));
            r.items = vec![
                Choice::Term(a),
                Choice::Term(other),
                Choice::Free("Bỏ".into()),
            ];
            assert_eq!(preview(tx, &w, &r)?.items.len(), 2);
            review_term(tx, story, a, true)?;
            review_term(tx, story, other, false)?;
            let before = preview(tx, &w, &r)?;
            assert_eq!(before.items.len(), 3);
            r.items.pop();
            let p = preview(tx, &w, &r)?;
            let id = export(tx, &w, &p, 86400000)?;
            save_term(tx, story, Some(a), &term(None, "Changed"))?;
            assert!(export(tx, &w, &p, 86400001).is_err());
            Ok((id, p, a))
        })
        .unwrap();
    f.set_level(ModuleLevel::Off);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let md = open_export(tx, id)?;
            for s in [
                "Heart Sword",
                "Chương 3",
                "1970-01-02",
                &r.revision_id.to_string(),
            ] {
                assert!(md.contains(s), "{md}")
            }
            for s in ["Changed", "Old Six", "Bỏ", "bí mật"] {
                assert!(!md.contains(s))
            }
            assert_eq!(terms(tx, story)?.len(), 2);
            for e in [
                save_term(tx, story, None, &term(None, "X")).unwrap_err(),
                save_term(tx, story, Some(term_id), &term(None, "Y")).unwrap_err(),
                review_term(tx, story, term_id, true).unwrap_err(),
                preview(tx, &w, &r).unwrap_err(),
                export(tx, &w, &draft, 1).unwrap_err(),
            ] {
                assert_eq!(e.code, "module.off")
            }
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M30: liên kết xác nhận, tên dự phòng, thứ tự Wiki và thuật ngữ.
#[test]
fn filters_profiles_before_building_items() {
    let (f, mut w, mut r) = setup();
    f.vault
        .write(DbFile::Workspace, |tx| {
            let a = w.cards[0].id;
            let b = w.cards[1].id;
            assert_eq!(suggestions(tx, &w, &r)?.ids, [a, b]);
            r.items = vec![Choice::Profile(a), Choice::Profile(b)];
            let names = |s: &str| Name {
                text: s.into(),
                role: NameRole::Translated,
                language_tag: "en".into(),
            };
            w.cards[0].names = vec![names("Hanh"), names("Hạnh Nhi")];
            let p = preview(tx, &w, &r)?;
            assert_eq!(p.items[1].snapshot["text"], "Hanh");
            assert!(p.alternatives[&a].contains(&"Hạnh Nhi".to_owned()));
            let package = export(tx, &w, &p, 1)?;
            // P-U06 ca 6: chữ của app theo ngôn ngữ của bài nguồn.
            let language = "UPDATE docs SET language_tag=?2 WHERE doc_id=?1";
            tx.execute(language, params![r.doc_id.to_bytes(), "en"])?;
            let md = open_export(tx, package)?;
            assert!(md.contains(" (No target name yet)\n"), "{md}");
            tx.execute(language, params![r.doc_id.to_bytes(), "vi"])?;
            let md = open_export(tx, package)?;
            assert!(
                md.contains("Lão Lục")
                    && md.contains("Chưa có tên đích")
                    && !md.contains("Hạnh Nhi")
            );
            w.cards[0].names = vec![names("Hannah")];
            let mut input = term(Some(a), "Hanh");
            input.source_text = "Hạnh".into();
            let id = save_term(tx, f.story_id, None, &input)?;
            review_term(tx, f.story_id, id, true)?;
            let p = preview(tx, &w, &r)?;
            assert_eq!(p.items[1].snapshot["text"], "Hanh");
            assert!(p.alternatives[&a].contains(&"Hannah".to_owned()));
            let frozen = export(tx, &w, &p, 1)?;
            r.items.push(Choice::Term(id));
            w.cards[0].lifecycle = Lifecycle::Archived;
            assert_eq!(suggestions(tx, &w, &r)?.ids, [b]);
            assert_eq!(preview(tx, &w, &r)?.items.len(), 2);
            let free_term = save_term(tx, f.story_id, None, &term(None, "Heart Sword"))?;
            review_term(tx, f.story_id, free_term, true)?;
            r.items.push(Choice::Term(free_term));
            w.off = true;
            let s = suggestions(tx, &w, &r)?;
            assert!(s.ids.is_empty() && s.wiki_off);
            let offline = preview(tx, &w, &r)?;
            assert_eq!(offline.items.len(), 2);
            assert_eq!(offline.items[1].kind, "term");
            assert!(open_export(tx, frozen)?.contains("Hanh"));
            r.doc_id = f.en_doc;
            assert_eq!(preview(tx, &w, &r).unwrap_err().code, "notfound.object");
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M30 B: cùng tên đã duyệt qua cả hai đường chọn sau gộp.
#[test]
fn p_m30_merged_name() {
    let (f, mut w, mut r) = setup();
    f.vault
        .write(DbFile::Workspace, |tx| {
            let x = w.cards.remove(0).id;
            let y = w.cards[0].id;
            let id = save_term(tx, f.story_id, None, &term(Some(x), "Hanh"))?;
            review_term(tx, f.story_id, id, true)?;
            w.cards[0].redirected_from = Some(x);
            w.cards[0].names.push(Name {
                text: "Hannah".into(),
                language_tag: "en".into(),
                role: NameRole::Translated,
            });
            r.items = vec![Choice::Profile(y), Choice::Term(id)];
            let p = preview(tx, &w, &r)?;
            assert_eq!(p.items[1].snapshot["text"], "Hanh");
            assert!(p.alternatives[&y].contains(&"Hannah".into()));
            let md = open_export(tx, export(tx, &w, &p, 1)?)?;
            assert_eq!(md.matches("Hanh").count(), 2);
            assert!(!md.contains("Hannah"));
            w.cards[0].lifecycle = Lifecycle::Archived;
            assert_eq!(preview(tx, &w, &r)?.items.len(), 1);
            w.cards.clear();
            assert_eq!(preview(tx, &w, &r)?.items.len(), 1);
            Ok(())
        })
        .unwrap();
}

#[test]
fn p_m30_basic_allows_packages_only() {
    let (f, w, r) = setup();
    f.set_level(ModuleLevel::Basic);
    f.vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                save_term(tx, f.story_id, None, &term(None, "X"))
                    .unwrap_err()
                    .code,
                "module.off"
            );
            let p = preview(tx, &w, &r)?;
            export(tx, &w, &p, 1)?;
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M30: kiểm lại đủ bốn mảng, xen kẽ hai mục không có nguồn.
#[test]
fn p_m30_interleaved_sources() {
    use crate::foundation::n1_vault::package::RestoreCodec;
    let (f, w, r) = setup();
    let scene = Uuid::new_v4();
    let id = Uuid::new_v4();
    let entry = |position: i64, kind: &str, source: Option<(Uuid, &str)>| {
        json!({
        "position":position,"item_kind":kind,"source_id":source.map(|s|s.0),
        "source_kind":source.map(|s|s.1),"approved_snapshot":json!({"text":kind}).to_string()
        })
    };
    let records = [json!({
    "id":id,"kind":"tr_context_package","codec_version":1,
    "context_id":r.context_id.0,"doc_id":r.doc_id.0,"revision_id":r.revision_id,
    "recipient":"A","created_utc_ms":1,"exported_utc_ms":2,
    "reveal_limit":json!({"doc_id":r.doc_id.0,"revision_id":r.revision_id,"target_lang":"en"}).to_string(),
    "doc_items":[entry(0,"excerpt",Some((r.doc_id.0,"doc")))],
    "profile_items":[entry(2,"profile",Some((w.cards[0].id,"wiki_profile")))],
    "scene_items":[entry(4,"scene_note",Some((scene,"tl_scene")))],
    "other_items":[entry(1,"free",None),entry(3,"term",None)]
    })];
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
 "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
 VALUES(?1,'tl_scene','m04_tl',?2,1,1)",
 params![scene.as_bytes(),f.story_id.to_bytes()])?;
            TrPackageCodec.load(tx, &records)?;
            TrPackageCodec.verify(tx, &records)?;
            let md = open_export(tx, id)?;
            let positions =
                ["excerpt", "free", "profile", "term", "scene_note"].map(|s| md.find(s).unwrap());
            assert!(positions.is_sorted());
            Ok(())
        })
        .unwrap();
}

type ItemRow = (i64, String, Option<[u8; 16]>, Option<String>, String);

fn item_rows(db: &Connection, package: Uuid) -> Vec<ItemRow> {
    db.prepare(
        "SELECT item_no,item_kind,source_id,source_kind,approved_snapshot
         FROM tr_context_items WHERE package_id=?1 ORDER BY item_no",
    )
    .unwrap()
    .query_map([package.as_bytes()], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

// Nghiệm thu P-C33 dòng 27 (P-M30, bốn nhóm nguồn): gói tách mục theo loại nguồn và N1 kiểm đích
// của từng nhóm. Chỉ chụp rồi phục hồi thật mới đi qua phép kiểm đó.
#[test]
fn p_m30_interleaved_sources_survive_backup_and_restore() {
    let (f, w, mut r) = setup();
    let scene = Uuid::new_v4();
    let (package, rows, text) = f
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
                 VALUES(?1,'tl_scene','m04_tl',?2,1,1)",
                params![scene.as_bytes(), f.story_id.to_bytes()],
            )?;
            let id = save_term(tx, f.story_id, None, &term(None, "Heart Sword"))?;
            review_term(tx, f.story_id, id, true)?;
            r.items = vec![
                Choice::Free("Giữ giọng kể".into()),
                Choice::Profile(w.cards[0].id),
                Choice::SceneNote(scene, "Gặp ở bến đò".into()),
                Choice::Term(id),
                Choice::Profile(w.cards[1].id),
                Choice::SceneNote(scene, "Chia tay ở bến".into()),
                Choice::Free("Hết".into()),
            ];
            let package = export(tx, &w, &preview(tx, &w, &r)?, 1)?;
            Ok((package, item_rows(tx, package), open_export(tx, package)?))
        })
        .unwrap();
    assert_eq!(rows.len(), 8);
    let root = TempDir::new();
    super::codec::sources::restore_story(&f, &root.0)
        .read(DbFile::Workspace, |db| {
            assert_eq!(item_rows(db, package), rows);
            assert_eq!(open_export(db, package)?, text);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-C33 dòng 27 (P-M30, Tính năng): bật cặp mà tắt thuật ngữ. Không sửa hay duyệt
// thêm được, nhưng thuật ngữ đã duyệt vẫn đọc được và vẫn vào gói.
#[test]
fn p_m30_pair_without_terms_still_exports_approved_terms() {
    let (f, w, mut r) = setup();
    let story = f.story_id;
    let id = f
        .vault
        .write(DbFile::Workspace, |tx| {
            let id = save_term(tx, story, None, &term(None, "Heart Sword"))?;
            review_term(tx, story, id, true)?;
            Ok(id)
        })
        .unwrap();
    f.set_level(ModuleLevel::Basic);
    f.vault
        .write(DbFile::Workspace, |tx| {
            for error in [
                save_term(tx, story, None, &term(None, "X")).unwrap_err(),
                save_term(tx, story, Some(id), &term(None, "X")).unwrap_err(),
                review_term(tx, story, id, false).unwrap_err(),
            ] {
                assert_eq!(error, AppError::new("module.off").with_detail("lang.term"));
            }
            let saved = terms(tx, story)?;
            assert_eq!(saved[0].input.target_text, "Heart Sword");
            assert_eq!(saved[0].status, "approved");
            r.items = vec![Choice::Term(id)];
            let package = export(tx, &w, &preview(tx, &w, &r)?, 1)?;
            assert!(open_export(tx, package)?.contains("Heart Sword"));
            Ok(())
        })
        .unwrap();
}
