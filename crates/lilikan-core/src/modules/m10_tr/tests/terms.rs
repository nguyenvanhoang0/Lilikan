//! Nghiệm thu P-E12: ca dùng của bảng thuật ngữ, Wiki thay bằng bên cung cấp giả.
use std::cell::{Cell, RefCell};

use rusqlite::trace::TraceEventCodes;

use super::*;
use crate::{common::id::StoryId, contracts::wiki::v1::*};

#[derive(Default)]
struct Wiki {
    cards: Vec<ProfileCard>,
    /// ID cũ và ID hiện hành sau khi gộp.
    merged: Vec<(Uuid, Uuid)>,
    off: bool,
    batches: RefCell<Vec<usize>>,
}

impl Wiki {
    fn check(&self) -> Result<(), AppError> {
        if self.off {
            return Err(AppError::new("contract.provider_off"));
        }
        Ok(())
    }
    fn current(&self, id: Uuid) -> Uuid {
        self.merged
            .iter()
            .find(|(old, _)| *old == id)
            .map_or(id, |(_, new)| *new)
    }
}

impl WikiProvider<Connection> for Wiki {
    fn profile_get(
        &self,
        _: &Connection,
        request: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        self.check()?;
        assert!((1..=500).contains(&request.ids.len()));
        self.batches.borrow_mut().push(request.ids.len());
        let by_id: std::collections::HashMap<_, _> = self.cards.iter().map(|c| (c.id, c)).collect();
        let mut result = ProfileGetResult {
            profiles: vec![],
            missing: vec![],
        };
        for id in request.ids {
            let current = self.current(id);
            match by_id.get(&current) {
                Some(card) => result.profiles.push(ProfileCard {
                    redirected_from: (current != id).then_some(id),
                    ..(*card).clone()
                }),
                None => result.missing.push(id),
            }
        }
        Ok(result)
    }
    fn profiles_list(
        &self,
        _: &Connection,
        request: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        self.check()?;
        let limit = request.limit.unwrap() as usize;
        assert!((1..=500).contains(&limit));
        let from: usize = request.after.map_or(0, |after| after.parse().unwrap());
        let active: Vec<_> = self
            .cards
            .iter()
            .filter(|c| c.lifecycle == Lifecycle::Active)
            .collect();
        Ok(ProfilePage {
            items: active
                .iter()
                .skip(from)
                .take(limit)
                .map(|c| ProfileListItem {
                    id: c.id,
                    title: c.title.clone(),
                    types: vec![],
                })
                .collect(),
            next: (from + limit < active.len()).then(|| (from + limit).to_string()),
        })
    }
    fn resolve(&self, _: &Connection, request: ResolveRequest) -> Result<Uuid, AppError> {
        self.check()?;
        Ok(self.current(request.id))
    }
    fn linked_profiles(
        &self,
        _: &Connection,
        _: LinkedProfilesRequest,
    ) -> Result<Vec<LinkedProfile>, AppError> {
        unreachable!()
    }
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
    fn many_value_codes(
        &self,
        _: &Connection,
        _: ManyValueCodesRequest,
    ) -> Result<Vec<String>, AppError> {
        unreachable!()
    }
    fn base_values(
        &self,
        _: &Connection,
        _: BaseValuesRequest,
    ) -> Result<Vec<BaseValue>, AppError> {
        unreachable!()
    }
    fn find_by_name(
        &self,
        _: &Connection,
        _: FindByNameRequest,
    ) -> Result<Vec<NameMatch>, AppError> {
        unreachable!()
    }
}

fn adv() -> Fixture {
    let f = Fixture::new();
    f.set_level(ModuleLevel::Adv);
    f
}

/// Thêm hồ sơ vào sổ đối tượng của kho và vào Wiki giả.
fn profiles(f: &Fixture, wiki: &mut Wiki, titles: impl IntoIterator<Item = String>) -> Vec<Uuid> {
    let cards: Vec<_> = titles
        .into_iter()
        .map(|title| ProfileCard {
            gender: None,
            id: Uuid::new_v4(),
            title,
            summary: None,
            types: vec![],
            names: vec![],
            lifecycle: Lifecycle::Active,
            redirected_from: None,
        })
        .collect();
    f.vault
        .write(DbFile::Workspace, |tx| {
            for card in &cards {
                tx.execute(
                    "INSERT INTO objects(object_id, kind, owner_part, owner_scope_id,
                        created_utc_ms, updated_utc_ms) VALUES(?1, 'wiki_profile', 'm02_wiki', ?2, 1, 1)",
                    params![card.id.as_bytes(), f.story_id.to_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let ids = cards.iter().map(|card| card.id).collect();
    wiki.cards.extend(cards);
    ids
}

fn translated(text: &str, language: &str) -> Name {
    Name {
        text: text.into(),
        language_tag: language.into(),
        role: NameRole::Translated,
    }
}

fn add(f: &Fixture, source: &str, target: &str) -> TrTermSaveReq {
    TrTermSaveReq {
        op_id: OpId::new(),
        story_id: f.story_id,
        term_id: None,
        source_lang: "vi".into(),
        target_lang: "en".into(),
        source_text: source.into(),
        target_text: target.into(),
        note: None,
        profile_id: None,
    }
}

fn save(f: &Fixture, req: &TrTermSaveReq) -> Result<Uuid, AppError> {
    tr_term_save(&f.vault, req.clone()).map(|res| res.term_id)
}

fn set(f: &Fixture, term_id: Uuid, status: TrTermStatus) -> Result<TrTermStatusSetRes, AppError> {
    tr_term_status_set(
        &f.vault,
        &TrTermStatusSetReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            term_id,
            status,
        },
    )
}

fn remove(f: &Fixture, term_id: Uuid) -> Result<TrTermRemoveRes, AppError> {
    tr_term_remove(
        &f.vault,
        &TrTermRemoveReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            term_id,
        },
    )
}

fn pair(source: &str, target: &str) -> TrTermPair {
    TrTermPair {
        source_lang: source.into(),
        target_lang: target.into(),
    }
}

fn list(f: &Fixture, wiki: &Wiki, pair: Option<TrTermPair>) -> TrTermListRes {
    let story_id = f.story_id;
    tr_term_list(&f.vault, wiki, &TrTermListReq { story_id, pair }).unwrap()
}

fn missing(f: &Fixture, wiki: &Wiki, target: &str) -> TrTermMissingListRes {
    tr_term_missing_list(
        &f.vault,
        wiki,
        &TrTermMissingListReq {
            story_id: f.story_id,
            source_lang: "vi".into(),
            target_lang: target.into(),
        },
    )
    .unwrap()
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code
}

// Bất biến 1: mọi lần sửa về Đề xuất, kể cả chỉ sửa ghi chú; Hoàn tác đặt lại trạng thái cũ.
#[test]
fn every_edit_returns_to_pending_and_status_can_be_put_back() {
    let f = adv();
    let mut req = add(&f, "Lão Lục", "Old Six");
    let id = save(&f, &req).unwrap();
    assert_eq!(id.as_bytes(), &req.op_id.to_bytes());
    let status = || list(&f, &Wiki::default(), None).terms[0].status;
    assert_eq!(status(), TrTermStatus::Pending);
    set(&f, id, TrTermStatus::Approved).unwrap();
    assert_eq!(status(), TrTermStatus::Approved);

    req.term_id = Some(id);
    req.note = Some("bến đò".into());
    save(&f, &req).unwrap();
    assert_eq!(status(), TrTermStatus::Pending);
    for next in [
        TrTermStatus::Approved,
        TrTermStatus::Rejected,
        TrTermStatus::Pending,
        TrTermStatus::Pending,
    ] {
        set(&f, id, next).unwrap();
        assert_eq!(status(), next);
    }
    assert_eq!(
        code(set(&f, Uuid::new_v4(), TrTermStatus::Approved)),
        "notfound.object"
    );
}

// Hết hạn chờ khi thêm rồi gửi lại: một mục, trạng thái đã duyệt không bị kéo về.
#[test]
fn resending_an_add_keeps_one_term() {
    let f = adv();
    let req = add(&f, "Lão Lục", "Old Six");
    let id = save(&f, &req).unwrap();
    set(&f, id, TrTermStatus::Approved).unwrap();
    assert_eq!(save(&f, &req).unwrap(), id);
    let table = list(&f, &Wiki::default(), None);
    assert_eq!(table.terms.len(), 1);
    assert_eq!(table.terms[0].status, TrTermStatus::Approved);

    let mut changed = req.clone();
    changed.target_text = "Old Luc".into();
    assert_eq!(code(save(&f, &changed)), "conflict.state");

    let other = crate::foundation::n2_library::lib_story_create(
        &f.vault,
        crate::foundation::n2_library::LibStoryCreateReq { op_id: OpId::new() },
        1,
    )
    .unwrap()
    .story_id;
    enable_for(&f, other);
    let mut elsewhere = req;
    elsewhere.story_id = other;
    assert_eq!(code(save(&f, &elsewhere)), "conflict.state");
    assert_eq!(
        list(&f, &Wiki::default(), None).terms[0].target_text,
        "Old Six"
    );
}

fn enable_for(f: &Fixture, story: StoryId) {
    cfg_module_set(
        &f.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story),
            change: ModuleChange::Module {
                module_code: "m10_tr".into(),
                level: ModuleLevel::Adv.into(),
            },
        },
        3,
    )
    .unwrap();
}

// Bất biến 3: Hoàn tác thêm không gỡ được mục đã duyệt hay từ chối.
#[test]
fn only_a_pending_term_can_be_removed() {
    let f = adv();
    let id = save(&f, &add(&f, "Lão Lục", "Old Six")).unwrap();
    for status in [TrTermStatus::Approved, TrTermStatus::Rejected] {
        set(&f, id, status).unwrap();
        assert_eq!(code(remove(&f, id)), "conflict.state");
        assert_eq!(list(&f, &Wiki::default(), None).terms.len(), 1);
    }
    set(&f, id, TrTermStatus::Pending).unwrap();
    remove(&f, id).unwrap();
    assert!(list(&f, &Wiki::default(), None).terms.is_empty());
    assert_eq!(code(remove(&f, id)), "notfound.object");
}

#[test]
fn empty_fields_are_named() {
    let f = adv();
    let mut req = add(&f, "  ", "");
    req.target_lang = "-".into();
    let error = save(&f, &req).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    let fields: Vec<_> = error
        .fields
        .unwrap()
        .into_iter()
        .map(|field| field.field)
        .collect();
    assert_eq!(fields, ["target_lang", "source_text", "target_text"]);
}

// Doc «vi-VN», «en-US» và thuật ngữ «vi», «en»: một cặp, một bảng. Bất biến 5: không trộn cặp.
#[test]
fn regional_tags_share_one_pair_and_pairs_do_not_mix() {
    let f = adv();
    assert_eq!(list(&f, &Wiki::default(), None).pair, None);
    f.vault
        .write(DbFile::Workspace, |tx| {
            for (doc, tag) in [(f.vi_doc, "vi-VN"), (f.en_doc, "en-US")] {
                tx.execute(
                    "UPDATE docs SET language_tag=?2 WHERE doc_id=?1",
                    params![doc.to_bytes(), tag],
                )?;
            }
            Ok(())
        })
        .unwrap();
    f.save(f.vi_doc, "Nguồn");
    let en = f.add_version(f.en_doc);
    set_source(&f.vault, &f.request(en, &f.versions(f.vi_doc)[0]), 10).unwrap();

    // Chưa có thuật ngữ: cặp lấy từ bản dịch đang liên kết.
    let table = list(&f, &Wiki::default(), None);
    assert_eq!(table.pair, Some(pair("vi", "en")));
    assert_eq!(table.pairs.len(), 1);
    assert!(table.terms.is_empty());

    save(&f, &add(&f, "Lão Lục", "Old Six")).unwrap();
    let mut regional = add(&f, "Kiếm Tâm", "Heart Sword");
    regional.source_lang = "VI-vn".into();
    regional.target_lang = "en-US".into();
    save(&f, &regional).unwrap();
    let mut japanese = add(&f, "Kiếm Tâm", "剣心");
    japanese.target_lang = "ja".into();
    save(&f, &japanese).unwrap();

    let table = list(&f, &Wiki::default(), None);
    let counts: Vec<_> = table
        .pairs
        .iter()
        .map(|p| (p.target_lang.as_str(), p.pending))
        .collect();
    assert_eq!(counts, [("en", 2), ("ja", 1)]);
    assert_eq!(table.terms.len(), 2);
    let table = list(&f, &Wiki::default(), Some(pair("vi", "JA")));
    assert_eq!(table.terms.len(), 1);
    assert_eq!(table.terms[0].target_text, "剣心");
    // Cặp vừa chọn mà chưa có mục nào vẫn mở được bảng trống.
    let table = list(&f, &Wiki::default(), Some(pair("vi", "ko")));
    assert_eq!(table.pair, Some(pair("vi", "ko")));
    assert!(table.terms.is_empty());
}

// Nguồn ngoài không có Doc nên không sinh cặp, và không làm hỏng truy vấn.
#[test]
fn an_external_source_adds_no_pair() {
    let f = adv();
    let en = f.add_version(f.en_doc);
    let mut request = f.request(en, &f.versions(f.vi_doc)[0]);
    request.source = SourceReference::External(ExternalSource {
        label: "Bản in".into(),
        url: None,
    });
    set_source(&f.vault, &request, 10).unwrap();
    assert!(list(&f, &Wiki::default(), None).pairs.is_empty());
}

// Hồ sơ đã gộp, ở Lưu trữ, đã xóa vĩnh viễn, và tên Wiki ở đúng ngôn ngữ đích.
#[test]
fn profiles_follow_merges_and_survive_a_purge() {
    let f = adv();
    let mut wiki = Wiki::default();
    let ids = profiles(
        &f,
        &mut wiki,
        ["Lão Lục", "Ông Sáu", "Xóm Lưới", "Bà Tư"].map(String::from),
    );
    let mut terms = vec![];
    for (id, source) in ids.iter().zip(["a", "b", "c", "d"]) {
        let mut req = add(&f, source, source);
        req.profile_id = Some(*id);
        req.term_id = Some(save(&f, &req).unwrap());
        terms.push(req);
    }
    wiki.cards[0].names = vec![
        translated("Old Six", "en-GB"),
        translated("老六", "zh"),
        Name {
            role: NameRole::Alias,
            ..translated("Sixth", "en")
        },
    ];
    wiki.merged = vec![(ids[1], ids[0])];
    wiki.cards[2].lifecycle = Lifecycle::Archived;
    wiki.cards.remove(3);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",
                [ids[3].as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let rows = list(&f, &wiki, None).terms;
    for row in &rows[..2] {
        let profile = row.profile.as_ref().unwrap();
        assert_eq!((profile.profile_id, profile.archived), (ids[0], false));
        assert_eq!(profile.title, "Lão Lục");
        assert_eq!(profile.wiki_names, ["Old Six"]);
    }
    assert!(rows[2].profile.as_ref().unwrap().archived);
    assert_eq!(
        (rows[3].profile_id, &rows[3].profile),
        (Some(ids[3]), &None)
    );

    // Sửa cách dịch khi hồ sơ đã xóa vẫn lưu được; gắn mới vào hồ sơ đó thì không.
    let mut edit = terms.remove(3);
    edit.target_text = "Aunt Tu".into();
    save(&f, &edit).unwrap();
    let row = &list(&f, &wiki, None).terms[3];
    assert_eq!(
        (row.target_text.as_str(), row.profile_id),
        ("Aunt Tu", Some(ids[3]))
    );
    let mut attach = terms.remove(0);
    attach.profile_id = Some(ids[3]);
    assert_eq!(code(save(&f, &attach)), "notfound.object");
}

// Bất biến 4: tắt tính năng thì chỉ chặn ghi; Wiki tắt thì bảng vẫn chạy.
#[test]
fn reading_does_not_depend_on_the_switches() {
    let f = adv();
    let mut wiki = Wiki::default();
    let ids = profiles(&f, &mut wiki, ["Lão Lục".into(), "Bà Tư".into()]);
    let mut req = add(&f, "Lão Lục", "Old Six");
    req.profile_id = Some(ids[0]);
    let id = save(&f, &req).unwrap();

    wiki.off = true;
    let table = list(&f, &wiki, None);
    assert!(table.wiki_off && table.enabled);
    assert_eq!(
        (table.terms[0].profile_id, &table.terms[0].profile),
        (Some(ids[0]), &None)
    );
    let off = missing(&f, &wiki, "en");
    assert!(off.wiki_off && off.profiles.is_empty());
    wiki.off = false;

    for level in [ModuleLevel::Basic, ModuleLevel::Off] {
        f.set_level(level);
        let table = list(&f, &wiki, None);
        assert!(!table.enabled && !table.wiki_off);
        assert_eq!(table.terms.len(), 1);
        assert_eq!(missing(&f, &wiki, "en").total, 1);
        assert_eq!(code(save(&f, &req)), "module.off");
        assert_eq!(code(set(&f, id, TrTermStatus::Approved)), "module.off");
        assert_eq!(code(remove(&f, id)), "module.off");
    }
}

// Khối «Hồ sơ chưa có tên»: bỏ mục đã có thuật ngữ (kể cả Từ chối, kể cả qua lượt gộp),
// đã có tên đích, Dùng chung và Lưu trữ; đổi cặp thì đổi danh sách.
#[test]
fn missing_profiles_follow_the_pair() {
    let f = adv();
    let mut wiki = Wiki::default();
    let ids = profiles(
        &f,
        &mut wiki,
        ["Từ chối", "Đích gộp", "Có tên", "Lưu trữ", "Bà Tư"].map(String::from),
    );
    let old = profiles(&f, &mut wiki, ["Cũ".into()])[0];
    wiki.cards.pop();
    wiki.merged = vec![(old, ids[1])];
    wiki.cards[2].names = vec![translated("Named", "en-US")];
    wiki.cards[3].lifecycle = Lifecycle::Archived;
    // Hồ sơ Dùng chung có trong danh sách của Wiki nhưng không thuộc Truyện.
    let shared = ProfileCard {
        id: Uuid::new_v4(),
        title: "Dùng chung".into(),
        ..wiki.cards[0].clone()
    };
    wiki.cards.push(shared);
    for profile in [ids[0], old] {
        let mut req = add(&f, "x", "y");
        req.profile_id = Some(profile);
        let id = save(&f, &req).unwrap();
        set(&f, id, TrTermStatus::Rejected).unwrap();
    }
    let titles = |target: &str| -> Vec<String> {
        let res = missing(&f, &wiki, target);
        assert_eq!(res.total as usize, res.profiles.len());
        res.profiles.into_iter().map(|p| p.title).collect()
    };
    assert_eq!(titles("en"), ["Bà Tư"]);
    assert_eq!(titles("ja"), ["Từ chối", "Đích gộp", "Có tên", "Bà Tư"]);
}

// 2.000 thuật ngữ: số câu SQL của M10 như khi có 20, tối đa bốn lượt `profile_get`.
#[test]
fn reads_large_tables_in_batches() {
    thread_local! {static COUNT: Cell<usize> = const { Cell::new(0) };}
    let mut counts = vec![];
    for (n, batches) in [(20, 1), (2000, 4)] {
        let f = adv();
        let mut wiki = Wiki::default();
        let ids = profiles(&f, &mut wiki, (0..n + n / 2).map(|i| format!("P{i:04}")));
        f.vault
            .write(DbFile::Workspace, |tx| {
                for id in &ids[..n] {
                    let input = TermInput {
                        profile_id: Some(*id),
                        source_lang: "vi".into(),
                        source_text: "a".into(),
                        target_lang: "en".into(),
                        target_text: "b".into(),
                        note: None,
                    };
                    save_term(tx, f.story_id, None, &input)?;
                }
                Ok(())
            })
            .unwrap();
        let table = f
            .vault
            .read(DbFile::Workspace, |db| {
                let req = TrTermListReq {
                    story_id: f.story_id,
                    pair: None,
                };
                COUNT.set(0);
                db.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let table = super::super::terms::read_list(db, &wiki, &req);
                db.trace_v2(TraceEventCodes::empty(), None);
                table
            })
            .unwrap();
        assert_eq!(table.terms.len(), n);
        counts.push(COUNT.get());
        assert_eq!(wiki.batches.borrow().len(), batches);

        let res = missing(&f, &wiki, "en");
        assert_eq!(res.total as usize, n / 2);
        assert_eq!(res.profiles.len(), (n / 2).min(200));
        assert_eq!(res.profiles[0].title, format!("P{n:04}"));
    }
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);
}
