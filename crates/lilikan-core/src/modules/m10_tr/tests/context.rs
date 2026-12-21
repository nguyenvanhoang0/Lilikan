use super::*;
use crate::contracts::wiki::v1::*;

struct Wiki {
    cards: Vec<ProfileCard>,
    revision: Uuid,
    off: bool,
}
impl WikiProvider<Connection> for Wiki {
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
                .filter(|c| r.ids.contains(&c.id))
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
            let md = open_export(tx, export(tx, &w, &p, 1)?)?;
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
