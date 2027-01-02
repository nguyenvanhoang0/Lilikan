//! Nghiệm thu P-M87 ca 15–18: chỗ xếp theo Quyển đi qua gói và giao dịch nhập thật của N1.
use super::super::{
    commands::{WikiProfileListReq, wiki_profile_list},
    place_profile,
    profile::{NewProfile, create_profile},
    tests::set_wiki_level,
};
use super::*;
use crate::{
    common::id::VolumeId,
    foundation::n2_library::{
        LibVolumeCreateReq, LibVolumeDeleteReq, LibVolumeUpdateReq, VolumeDeleteMode,
        VolumeLifecycleHook, lib_volume_create, lib_volume_delete_with_hooks, lib_volume_update,
        undo_volume_delete,
    },
    modules::m02_wiki::WikiVolumeLifecycle,
};
use ImportDecision::{Copy, KeepLocal, TakeIncoming};

const HOOKS: &[&dyn VolumeLifecycleHook] = &[&WikiVolumeLifecycle];

fn volume(f: &Fixture, story: Uuid) -> VolumeId {
    let volume_id = lib_volume_create(
        &f.vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(story),
        },
        1,
    )
    .unwrap()
    .volume_id;
    // Lệnh Thêm Quyển mở lại Quyển trống chưa có tên, nên đặt tên ngay.
    let request = LibVolumeUpdateReq {
        op_id: OpId::new(),
        story_id: StoryId(story),
        volume_id,
        title: Some("Quyển".into()),
        cover: None,
    };
    lib_volume_update(&f.vault, request, 1).unwrap();
    volume_id
}

/// Truyện bật Wiki có Quyển 1, Quyển 2 và Chợ Nổi (`H`) ở Quyển 2.
fn market() -> (Fixture, Uuid, [VolumeId; 2]) {
    let f = Fixture::new();
    let s = f.story();
    set_wiki_level(&f.vault, ScopeTarget::Story(StoryId(s)), ModuleLevel::Basic);
    let volumes = [volume(&f, s), volume(&f, s)];
    add(&f, s, H, "Chợ Nổi", Some(volumes[1]));
    (f, s, volumes)
}

fn add(f: &Fixture, s: Uuid, id: Uuid, title: &str, at: Option<VolumeId>) {
    let request = NewProfile {
        op_id: OpId(id),
        scope_id: s,
        title,
        type_codes: &[],
    };
    create_profile(&f.vault, &request, 2).unwrap();
    place(f, id, at);
}

fn place(f: &Fixture, id: Uuid, at: Option<VolumeId>) {
    place_profile(&f.vault, OpId::new(), id, at, 3).unwrap();
}

fn delete(f: &Fixture, s: Uuid, volume_id: VolumeId, mode: VolumeDeleteMode) -> OpId {
    let op_id = OpId::new();
    let request = LibVolumeDeleteReq {
        op_id,
        story_id: StoryId(s),
        volume_id,
        context_id: None,
        mode: Some(mode),
        hide_turns: None,
    };
    lib_volume_delete_with_hooks(&f.vault, request, 4, HOOKS).unwrap();
    op_id
}

fn volume_of(f: &Fixture, story: Uuid, title: &str) -> Option<VolumeId> {
    let request = WikiProfileListReq {
        scope_id: Some(story),
        volume_id: None,
        types: None,
        after: None,
        limit: None,
    };
    let page = wiki_profile_list(&f.vault, request).unwrap();
    page.items
        .into_iter()
        .find(|item| item.title == title)
        .unwrap()
        .volume_id
}

/// Bản ghi hồ sơ `H` như trong gói thật.
fn record(path: &Path) -> Value {
    open_package(path, &registered_codec())
        .unwrap()
        .records
        .into_iter()
        .find(|row| row["kind"] == "wiki_profile" && row["id"] == json!(H))
        .unwrap()
}

fn differs(f: &Fixture, path: &Path) -> bool {
    preview(f, path).items.iter().any(|item| item.id == H)
}

#[test]
fn backup_and_import_keep_the_volume() {
    // Ca 15: phục hồi, nhập vào kho khác, rồi nhập lại không báo khác.
    let (source, s, [_, two]) = market();
    let path = source.capture(s, &WikiCodec);
    assert_eq!(record(&path)["placements"].as_array().unwrap().len(), 1);
    let restored = Fixture::restore(&path, &WikiCodec).unwrap();
    assert_eq!(volume_of(&restored, s, "Chợ Nổi"), Some(two));

    let target = Fixture::new();
    target.import(&path, None).unwrap();
    assert_eq!(volume_of(&target, s, "Chợ Nổi"), Some(two));
    assert!(!differs(&target, &path));
    let again = target.import(&path, None).unwrap();
    assert_eq!(again["unresolved_items"], json!([]));
    assert_eq!(target.count("SELECT count(*) FROM wiki_placements"), 1);
}

#[test]
fn another_volume_on_this_machine_is_a_difference() {
    // Ca 16: hai máy đặt khác Quyển. Rồi giữ hoặc lấy.
    let (source, s, [one, two]) = market();
    let path = source.capture(s, &WikiCodec);
    let here = Fixture::restore(&path, &WikiCodec).unwrap();
    for local in [Some(one), None] {
        place(&here, H, local);
        assert!(differs(&here, &path));
        let kept = here.import(&path, Some(KeepLocal)).unwrap();
        assert_eq!(kept["unresolved_items"], json!([]));
        assert_eq!(volume_of(&here, s, "Chợ Nổi"), local);
    }
    place(&here, H, Some(two));
    assert!(!differs(&here, &path));

    // Vế «Lấy bản gói» (P-M88): chỗ xếp theo gói, kể cả khi gói không xếp Quyển nào.
    for local in [Some(one), None] {
        place(&here, H, local);
        here.import(&path, Some(TakeIncoming)).unwrap();
        assert_eq!(volume_of(&here, s, "Chợ Nổi"), Some(two));
        assert!(!differs(&here, &path));
    }
    place(&source, H, None);
    let path = source.capture(s, &WikiCodec);
    assert!(differs(&here, &path));
    here.import(&path, Some(TakeIncoming)).unwrap();
    assert_eq!(volume_of(&here, s, "Chợ Nổi"), None);
    assert!(!differs(&here, &path));
}

// P-M88: lấy bản gói cũng là một lượt dời, nên hoàn tác xóa Quyển không kéo hồ sơ về nữa.
#[test]
fn undoing_a_volume_deletion_respects_a_taken_place() {
    let (source, s, [one, two]) = market();
    let in_two = source.capture(s, &WikiCodec);
    place(&source, H, Some(one));
    let in_one = source.capture(s, &WikiCodec);
    place(&source, H, None);
    let unplaced = source.capture(s, &WikiCodec);
    for moved in [true, false] {
        let here = Fixture::restore(&in_two, &WikiCodec).unwrap();
        let deletion = delete(&here, s, two, VolumeDeleteMode::MoveToStory);
        if moved {
            here.import(&in_one, Some(TakeIncoming)).unwrap();
        }
        here.import(&unplaced, Some(TakeIncoming)).unwrap();
        assert_eq!(volume_of(&here, s, "Chợ Nổi"), None);
        undo_volume_delete(&here.vault, OpId::new(), deletion, 5, HOOKS).unwrap();
        let expected = if moved { None } else { Some(two) };
        assert_eq!(volume_of(&here, s, "Chợ Nổi"), expected);
    }
}

#[test]
fn a_story_copy_uses_its_own_volumes() {
    // Ca 17, và ca kề: chép riêng hồ sơ thì bản chép ở cùng Quyển của cùng Truyện.
    let (f, s, [_, two]) = market();
    let path = f.capture(s, &WikiCodec);
    f.import_job(&path, Some((s, Copy)), Uuid::new_v4())
        .unwrap();
    let copy = f.read(|db| {
        db.query_row(
            "SELECT story_id FROM stories WHERE story_id <> ?1",
            [s.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    let placed = volume_of(&f, copy, "Chợ Nổi").unwrap();
    assert_ne!(placed, two);
    let owner = f.read(|db| {
        db.query_row(
            "SELECT v.story_id FROM volumes v JOIN contexts c ON c.scope_id = v.story_id
             JOIN wiki_placements p ON p.context_id = c.context_id AND p.volume_id = v.volume_id
             WHERE v.volume_id = ?1",
            [placed.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    assert_eq!(owner, copy);
    assert_eq!(volume_of(&f, s, "Chợ Nổi"), Some(two));

    let (f, s, [_, two]) = market();
    let path = f.capture(s, &WikiCodec);
    f.import(&path, Some(Copy)).unwrap();
    assert_eq!(
        f.read(|db| db.query_row(
            "SELECT count(DISTINCT profile_id) FROM wiki_placements WHERE volume_id = ?1",
            [two.to_bytes()],
            |row| row.get::<_, i64>(0)
        )),
        2
    );
}

#[test]
fn packages_without_placements_stay_as_they_were() {
    // Ca 18, vế gói cũ: kho chưa xếp Quyển không thêm trường nào vào gói, và gói đó nạp được.
    let (source, s, _) = market();
    place(&source, H, None);
    let path = source.capture(s, &WikiCodec);
    let row = record(&path);
    assert!(row.get("placements").is_none());
    let target = Fixture::new();
    target
        .import(&source.capture(s, &Wire(vec![row])), None)
        .unwrap();
    assert_eq!(volume_of(&target, s, "Chợ Nổi"), None);
}

#[test]
fn a_volume_outside_the_story_stops_the_import() {
    // Ca 18, vế gói sai, và ca kề: ngữ cảnh khác Truyện, hai chỗ trong một ngữ cảnh.
    let (source, s, [one, _]) = market();
    let row = record(&source.capture(s, &WikiCodec));
    let other = source.story();
    let foreign = volume(&source, other);
    let foreign_context = source.read(|db| {
        db.query_row(
            "SELECT context_id FROM contexts WHERE scope_id = ?1",
            [other.as_bytes()],
            |r| r.get(0).map(Uuid::from_bytes),
        )
    });
    let mut wrong_volume = row.clone();
    wrong_volume["placements"][0]["volume_id"] = json!(foreign);
    let mut wrong_context = row.clone();
    wrong_context["placements"][0]["context_id"] = json!(foreign_context);
    let mut twice = row.clone();
    let mut second = row["placements"][0].clone();
    second["volume_id"] = json!(one);
    twice["placements"].as_array_mut().unwrap().push(second);
    for bad in [wrong_volume, wrong_context, twice] {
        let path = source.capture(s, &Wire(vec![bad]));
        let target = Fixture::new();
        assert_eq!(
            target.import(&path, None).unwrap_err().code,
            "io.unreadable"
        );
        assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 0);
        assert_eq!(
            Fixture::restore(&path, &WikiCodec).err().unwrap().code,
            "io.unreadable"
        );
    }
}

#[test]
fn a_volume_gone_from_this_machine_does_not_stop_the_import() {
    // Ca kề của ca 18: Quyển đúng Truyện nhưng máy đã xóa hoặc đang Lưu trữ.
    for mode in [VolumeDeleteMode::MoveToStory, VolumeDeleteMode::Archive] {
        let archived = matches!(mode, VolumeDeleteMode::Archive);
        let (source, s, [one, two]) = market();
        let here = Fixture::restore(&source.capture(s, &WikiCodec), &WikiCodec).unwrap();
        delete(&here, s, two, mode);
        add(&source, s, Y, "Bến đò", Some(two));
        let path = source.capture(s, &WikiCodec);
        here.import(&path, Some(KeepLocal)).unwrap();
        assert_eq!(volume_of(&here, s, "Bến đò"), None);
        let again = here.import(&path, Some(KeepLocal)).unwrap();
        assert_eq!(again["unresolved_items"], json!([]));
        // Quyển đang Lưu trữ giữ chỗ cho tới khi được khôi phục, và hồ sơ vẫn dời được.
        assert_eq!(
            here.count("SELECT count(*) FROM wiki_placements"),
            i64::from(archived)
        );
        assert_eq!(
            place_profile(&here.vault, OpId::new(), Y, Some(one), 5).unwrap(),
            None
        );
        assert_eq!(volume_of(&here, s, "Bến đò"), Some(one));
    }
}
