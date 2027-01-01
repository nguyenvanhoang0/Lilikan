//! P-G72 trên kho có dữ liệu ở mọi mô-đun: kho ghép từ gói Toàn Thư viện và gói Truyện mới hơn phải giống
//! hệt kho dựng từ một gói Toàn Thư viện chụp đúng lúc đó.
use std::{fs, path::Path, path::PathBuf};

use super::*;
use crate::tests::vault_discovery;
use lilikan_core::{
    foundation::n6_framework::configuration::ModuleLevel,
    modules::m03_rel::{Bound as Since, PrereqMode, RankInput, Ranks, Skills},
};

/// Chữ của Truyện đang viết. `Case` chỉ giữ một Truyện, nên đổi chỗ khi sang Truyện kia.
struct Story {
    story: StoryId,
    context: ContextId,
    volume: Uuid,
    chapters: Vec<Uuid>,
    scenes: Vec<Uuid>,
}

impl Story {
    fn swap(&mut self, c: &mut Case) {
        std::mem::swap(&mut self.story, &mut c.story);
        std::mem::swap(&mut self.context, &mut c.context);
        std::mem::swap(&mut self.volume, &mut c.volume);
        std::mem::swap(&mut self.chapters, &mut c.chapters);
        std::mem::swap(&mut self.scenes, &mut c.scenes);
    }
}

/// Hai Truyện, cùng dùng hồ sơ Dùng chung `shared`. `Case` đang ở Truyện thứ hai.
fn two_stories() -> (Case, Story, Uuid) {
    let first = Case::new();
    let library = first.app.state().session().unwrap().library_id().unwrap();
    level(&first, ScopeTarget::Library(library), "m02_wiki");
    let shared = profile(&first, library.0, "Lão Lục");
    let Case {
        app,
        root,
        story,
        context,
        volume,
        chapters,
        scenes,
    } = first;
    let other = Story {
        story,
        context,
        volume,
        chapters,
        scenes,
    };
    let mut c = Case::story_in(app, root);
    c.modules();
    (c, other, shared)
}

fn level(c: &Case, target: ScopeTarget, module: &str) {
    let request = CfgModuleSetReq {
        op_id: OpId::new(),
        target,
        change: ModuleChange::Module {
            module_code: module.into(),
            level: ModuleLevel::Adv.into(),
        },
    };
    cfg_module_set(&c.vault(), request, 2).unwrap();
}

fn profile(c: &Case, scope: Uuid, title: &str) -> Uuid {
    let made = c.app.call(
        "wiki_profile_create",
        json!({"op_id":op(),"scope_id":scope,"title":title,"type_codes":["character"]}),
    );
    id(&made["profile_id"])
}

/// Những bản ghi mà buổi tối sẽ xóa hẳn.
struct Written {
    arc: Value,
    review: Value,
}

/// Viết vào mọi mô-đun của Truyện đang mở, lần nào cũng thêm bản ghi mới.
fn write_everywhere(c: &Case, shared: Uuid, text: &str) -> Written {
    let (story, context) = (json!(c.story), json!(c.context));
    for module in ["m02_wiki", "m03_rel", "m04_tl", "m09_pub", "m10_tr"] {
        level(c, ScopeTarget::Story(c.story), module);
    }
    c.app.call(
        "wiki_profile_share",
        json!({"op_id":op(),"profile_id":shared,"story_id":story}),
    );
    let [own, friend] = [(); 2].map(|()| profile(c, c.story.0, text));

    // M3: quan hệ, bậc và kỹ năng. Mô-đun này chỉ nhận hồ sơ riêng của Truyện.
    c.app
        .call("rel_type_seed", json!({"op_id":op(),"story_id":story}));
    let types = c.app.call(
        "rel_type_list",
        json!({"story_id":story,"include_removed":false}),
    );
    c.app.call(
        "rel_create",
        json!({"op_id":op(),"context_id":context,"type_id":types["types"][0]["type_id"],
               "source_id":own,"target_id":friend,"variant":null,"note":text,"important":null,
               "spans":[]}),
    );
    let from = || Since::Chapter(c.chapters[1]);
    c.write(|tx| {
        let ranks = Ranks::new(tx, &WikiReadProvider, &TimelineReadProvider);
        let system = ranks.create_rank_system(OpId::new(), c.story.0, text, "character", 4)?;
        let rank = Uuid::new_v4().to_string();
        let input = RankInput {
            rank_id: rank.clone(),
            name: "Trúc Cơ".into(),
        };
        ranks.set_ranks(system, &[input])?;
        for holder in [own, friend] {
            ranks.hold_rank(
                OpId::new(),
                c.context.0,
                system,
                holder,
                Some(&rank),
                from(),
                false,
            )?;
        }
        let skills = Skills::new(tx, &WikiReadProvider, &TimelineReadProvider);
        let tree = skills.create_skill_tree(OpId::new(), c.story.0, text, 4)?;
        let nodes = [(); 2].map(|()| Uuid::new_v4().to_string());
        for (sort, node) in (0..).zip(&nodes) {
            skills.upsert_skill(tree, node, &format!("{text} {sort}"), None, sort)?;
        }
        skills.set_prerequisites(tree, &nodes[1], PrereqMode::All, &[&nodes[0]])?;
        skills.record_skill(
            OpId::new(),
            c.context.0,
            tree,
            &nodes[0],
            own,
            from(),
            false,
            false,
        )?;
        Ok(())
    });

    // M4, M5: tuyến có cảnh và Chương; lịch, giờ của cảnh, sự kiện.
    let arc = c.app.call(
        "tl_arc_create",
        json!({"op_id":op(),"context_id":context,"title":text,"color":"#336699"}),
    )["arc_id"]
        .clone();
    for target in [
        json!({"scene":c.scenes[0]}),
        json!({"chapter":c.chapters[0]}),
    ] {
        c.app.call(
            "tl_arc_member_add",
            json!({"op_id":op(),"context_id":context,"arc_id":arc,"target":target}),
        );
    }
    // Mỗi Truyện chỉ có một lịch từ mỗi mẫu, nên lượt sau dùng lại và chỉ đổi giờ.
    let calendars = c.app.call("cal_list", json!({"story_id":story}));
    let (calendar, hour) = match calendars["calendars"].get(0) {
        Some(calendar) => (calendar["calendar_id"].clone(), 20),
        None => {
            let made = c.app.call(
                "cal_create",
                json!({"op_id":op(),"story_id":story,"template_code":"amduong","name":text,
                       "anchor":0}),
            );
            (made["calendar_id"].clone(), 10)
        }
    };
    c.app.call(
        "cal_event_create",
        json!({"op_id":op(),"story_id":story,"context_id":context,"title":text}),
    );
    let mut time = c.on_scene(c.scenes[1]);
    time["start"] = json!(["at", calendar, {"nam":1,"thang":1,"ngay":11,"gio":hour}]);
    c.app.call("cal_scene_time_set", time);

    // M6, M7: mệnh đề có người nghe, dữ kiện của chính người đó.
    let proposition = c.proposition(c.chapters[0], None);
    c.turn(
        proposition,
        &TurnContent {
            kind: TurnKind::Witness,
            place: narrative_place(c.chapters[1], Some(c.scenes[0])),
            sort: None,
            from: vec![],
            to: vec![Recipient {
                subject: TurnSubject::Profile(own),
                reaction: None,
            }],
            answer: None,
            implication: None,
            quote: text.into(),
        },
    );
    c.record(own, text, 0, 2);

    // M9: đích đăng và một lần đăng. M10: bản dịch đã rà.
    c.app.call(
        "pub_target_create",
        json!({"op_id":op(),"story_id":story,"name":text}),
    );
    // Chỉ đích mặc định, là đích tạo đầu tiên, nhận lần đăng.
    let target = c
        .app
        .call("pub_target_default_get", json!({"story_id":story}));
    let doc = c.doc(c.chapters[1]);
    let revision = c.revision(&doc);
    c.app.call(
        "pub_record_add",
        json!({"op_id":op(),"context_id":context,"chapter_id":c.chapters[1],"language_tag":"vi",
               "target_id":target["target"]["target_id"],"revisions":[{"doc_id":doc,"revision_id":revision}],
               "published_utc_ms":utc_now_ms().unwrap() - 1_000,"tz_offset_min":420,
               "published_link":"https://example.com/1"}),
    );
    let translation = c.app.call(
        "tr_translation_create",
        json!({"op_id":op(),"context_id":context,"source_doc_id":doc,
               "source_revision_id":revision,"language_tag":"en","title":text}),
    );
    let list = c.app.call(
        "tr_translation_list",
        json!({"context_id":context,"source_doc_id":doc}),
    );
    let row = list["translations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["doc_id"] == translation["doc_id"])
        .unwrap();
    let review = c.app.call(
        "tr_review_record",
        json!({"op_id":op(),"context_id":context,"translated_doc_id":translation["doc_id"],
               "translated_version_id":translation["version_id"],"source_revision_id":revision,
               "translated_revision_id":row["revision_id"]}),
    )["review_id"]
        .clone();
    Written { arc, review }
}

/// Xóa hẳn hàng ở Timeline, Lịch và Dịch: gói cả kho buổi sáng còn đủ cả ba.
fn remove(c: &Case, written: &Written) {
    c.app.call(
        "tl_arc_member_remove",
        json!({"op_id":op(),"context_id":c.context,"arc_id":written.arc,
               "target":{"scene":c.scenes[0]}}),
    );
    c.app.call("cal_scene_time_clear", c.on_scene(c.scenes[0]));
    c.app
        .call("tr_review_undo", json!({"review_id":written.review}));
}

fn back_up_story(c: &Case, destination: &Path) {
    let job = Uuid::new_v4();
    c.app.call(
        "vault_backup_now",
        json!({"op_id":job,"destination":destination,"scope":{"kind":"story","id":c.story}}),
    );
    let done = finish(&c.app, job);
    assert_eq!(done["phase"], "done", "{done}");
}

/// Bảng của mô-đun và của bản văn. Hàng đợi việc cần xem được lập lại khi mở kho nên không so.
const DATA: [&str; 19] = [
    "objects",
    "scopes",
    "scope_shared",
    "stories",
    "volumes",
    "chapter",
    "doc",
    "text_anchors",
    "content_blobs",
    "archive_",
    "idea",
    "wiki_",
    "rel_",
    "tl_",
    "cal_",
    "prop_",
    "moc_",
    "pub_",
    "tr_",
];

/// Phục hồi vào một máy mới rồi trả mọi hàng của từng bảng.
fn restored(
    c: &Case,
    name: &str,
    source: &PathBuf,
    include_later: bool,
) -> (Value, Vec<(String, Vec<String>)>) {
    let folder = c.root.path().join(format!("{name}-vault"));
    fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&c.root.path().join(name), None);
    let found = vault_discovery::open(&app, source, false);
    let job = Uuid::new_v4();
    app.call(
        "vault_backup_restore",
        json!({"op_id":job,"package_directory":found["backup"]["generations"][0]["directory"],
               "vault_folder":folder,"include_later":include_later}),
    );
    let done = finish(&app, job);
    assert_eq!(done["phase"], "done", "{done}");
    vault_discovery::open(&app, &folder, false);
    let vault = app.state().session().unwrap().vault.clone();
    let tables = vault
        .read(DbFile::Workspace, |db| {
            let mut names = db.prepare(
                "SELECT name FROM sqlite_schema WHERE type='table' AND sql LIKE '%STRICT%'
                 ORDER BY name",
            )?;
            let names: Vec<String> = names
                .query_map([], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            let mut tables = vec![];
            for name in names {
                // Trường và lựa chọn có sẵn được gieo lại với giờ và ID mới khi kho mở; `restore_merge.rs`
                // của lõi đã so hai bảng này.
                let seeded = ["wiki_attribute_defs", "wiki_attribute_options"];
                if seeded.contains(&name.as_str())
                    || !DATA.iter().any(|prefix| name.starts_with(prefix))
                {
                    continue;
                }
                // Gói Truyện tự động lược mốc tự lưu, còn gói Toàn Thư viện giữ đủ.
                let filter = if name == "doc_revisions" {
                    " WHERE save_kind<>'auto'"
                } else {
                    ""
                };
                let mut query = db.prepare(&format!("SELECT * FROM {name}{filter}"))?;
                let width = query.column_count();
                let mut rows: Vec<String> = query
                    .query_map([], |row| {
                        let cells: Result<Vec<Stored>, _> =
                            (0..width).map(|i| row.get(i)).collect();
                        Ok(format!("{:?}", cells?))
                    })?
                    .collect::<Result<_, _>>()?;
                rows.sort();
                tables.push((name, rows));
            }
            Ok(tables)
        })
        .unwrap();
    (done["receipt"]["later"].clone(), tables)
}

fn assert_same(left: &[(String, Vec<String>)], right: &[(String, Vec<String>)]) {
    let mut differences = vec![];
    for ((name, left), (other, right)) in left.iter().zip(right) {
        assert_eq!(name, other);
        let extra: Vec<_> = left.iter().filter(|row| !right.contains(row)).collect();
        let lost: Vec<_> = right.iter().filter(|row| !left.contains(row)).collect();
        if left != right {
            differences.push(format!("{name}\nextra: {extra:#?}\nlost: {lost:#?}"));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

// Bất biến 2, ca 1 và 11d ở mọi mô-đun: buổi tối viết Truyện thứ nhất, Truyện thứ hai để yên.
#[test]
fn every_module_survives_the_merge() {
    let (mut c, mut other, shared) = two_stories();
    let [earlier, later] = ["USB", "Ổ khác"].map(|name| {
        let folder = c.root.path().join(name);
        fs::create_dir(&folder).unwrap();
        folder
    });
    write_everywhere(&c, shared, "Sáng, Truyện hai");
    other.swap(&mut c);
    let morning = write_everywhere(&c, shared, "Sáng, Truyện một");
    vault_discovery::back_up(&c.app, &earlier);

    write_everywhere(&c, shared, "Tối, Truyện một");
    remove(&c, &morning);
    c.app.call("tl_scene_archive", c.on_scene(c.scenes[1]));
    back_up_story(&c, &earlier);
    vault_discovery::back_up(&c.app, &later);

    let (receipt, merged) = restored(&c, "merged", &earlier, true);
    assert_eq!(receipt["skipped"], json!([]), "{receipt}");
    assert_eq!(receipt["merged"].as_array().unwrap().len(), 1);
    let (_, expected) = restored(&c, "expected", &later, false);
    for prefix in ["rel_", "tl_", "cal_", "prop_", "moc_", "pub_", "tr_"] {
        let filled = expected
            .iter()
            .any(|(name, rows)| name.starts_with(prefix) && !rows.is_empty());
        assert!(filled, "no data in {prefix}");
    }
    assert_same(&merged, &expected);
}
