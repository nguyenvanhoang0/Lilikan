//! P-G05 · Gia đình và xưng hô tại một Chương.
use super::*;

const HANH: usize = 0;
const HAI: usize = 1;
const LAC: usize = 2;
const SON: usize = 3;
const LAN: usize = 4;
const TU: usize = 5;
const SAU: usize = 6;

impl Family {
    /// Biên theo số Chương, đếm từ 1.
    fn chapter(&self, n: usize) -> Bound {
        Bound::Chapter(self.f.chapters[n - 1])
    }
    fn set_spans(&self, id: Uuid, spans: &[(Bound, Bound)]) {
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("DELETE FROM rel_spans WHERE relation_id=?", [id.as_bytes()])?;
                for (start, end) in spans {
                    let cell = |b: &Bound| match b {
                        Bound::Chapter(id) => ("chapter", Some(id.into_bytes()), None, None),
                        Bound::Scene(id) => ("scene", None, Some(id.into_bytes()), None),
                        Bound::World(t) => ("world", None, None, Some(*t)),
                        Bound::Unknown => ("unknown", None, None, None),
                        Bound::Ongoing => ("ongoing", None, None, None),
                    };
                    let (a, b) = (cell(start), cell(end));
                    tx.execute(
                        "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,
                         start_chapter_id,start_scene_id,start_world_min,end_mode,end_chapter_id,
                         end_scene_id,end_world_min) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
                        params![
                            Uuid::new_v4().as_bytes(),
                            self.f.context.as_bytes(),
                            id.as_bytes(),
                            a.0,
                            a.1,
                            a.2,
                            a.3,
                            b.0,
                            b.1,
                            b.2,
                            b.3
                        ],
                    )?;
                }
                Ok(())
            })
            .unwrap();
    }
    fn marriage(&self) -> Uuid {
        self.get(SON, LAN).via[0][0]
    }
    fn kin(&self, e: usize, t: usize, at: usize) -> Option<Kin> {
        let mut found = self.read_at(e, Some(at)).unwrap();
        found.retain(|k| k.profile_id == self.ids[t]);
        found.pop()
    }
    /// Cờ (chắc chắn, đã kết thúc) của một người, trống khi không có vai.
    fn status(&self, e: usize, t: usize, at: usize) -> Option<(bool, bool)> {
        self.kin(e, t, at).map(|k| (k.certain, k.former))
    }
    fn edge_status(&self, e: usize, id: Uuid, at: usize) -> Option<(bool, bool)> {
        let tree = self.tree_at(e, Some(at));
        let edge = tree.edges.iter().find(|x| x.relation_id == id);
        edge.map(|x| (x.certain, x.former))
    }
    fn member(&self, e: usize, t: usize, at: usize) -> Option<(i32, bool)> {
        let tree = self.tree_at(e, Some(at));
        let node = tree.nodes.iter().find(|n| n.profile_id == self.ids[t]);
        node.map(|n| (n.generation, n.certain))
    }
    fn timeline(&self, on: bool) {
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                flag(tx, &self.f, "tl.lin", on);
                Ok(())
            })
            .unwrap();
    }
    /// Chương 12 có hai cảnh trong thứ tự kể.
    fn split_twelve(&mut self) -> [Bound; 2] {
        let scenes = [Uuid::new_v4(), Uuid::new_v4()];
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                for id in scenes {
                    create_object(tx, id, "tl_scene", Some(self.f.scope), 1)?;
                }
                Ok(())
            })
            .unwrap();
        self.line = Line(self.f.chapters[11], scenes);
        self.timeline(true);
        scenes.map(Bound::Scene)
    }
}

const CERTAIN: Option<(bool, bool)> = Some((true, false));
const UNCLEAR: Option<(bool, bool)> = Some((false, false));
const PAST: Option<(bool, bool)> = Some((true, true));

// Nghiệm thu P-G05: 6, chạy cả khi Timeline tắt.
#[test]
fn marriage_follows_the_asked_chapter() {
    for timeline in [true, false] {
        let g = Family::example();
        g.timeline(timeline);
        let id = g.marriage();
        g.set_spans(id, &[(g.chapter(30), g.chapter(35))]);
        for (at, seen) in [
            (5, None),
            (29, None),
            (30, CERTAIN),
            (35, CERTAIN),
            (36, PAST),
        ] {
            assert_eq!(g.status(SON, LAN, at), seen, "{at}");
            assert_eq!(g.edge_status(HANH, id, at), seen, "{at}");
            // Chưa cưới hoặc đã ly hôn thì Lan không là bác, thím của Hạnh.
            assert_eq!(g.status(HANH, LAN, at), seen.filter(|s| !s.1), "{at}");
        }
        assert_eq!(g.member(HANH, LAN, 5), None);
        assert_eq!(g.member(HANH, LAN, 30), Some((-1, true)));
        // Không gửi mốc: như P-M71, mọi khoảng đã có điểm kết thúc là đã kết thúc.
        assert!(g.get(SON, LAN).former && g.get(SON, LAN).certain);
        g.set_spans(id, &[(g.chapter(30), Bound::Ongoing)]);
        assert!(!g.get(SON, LAN).former);
        assert_eq!(g.get(HANH, LAN).role, Role::ParentSiblingSpouse);
    }
}

// Nghiệm thu P-G05: 6, hai khoảng rời nhau. Thứ tự: chắc chắn, chưa rõ, đã qua, chưa tới.
#[test]
fn separate_spans_take_the_strongest_status() {
    let g = Family::example();
    let id = g.marriage();
    let twice = [
        (g.chapter(1), g.chapter(10)),
        (g.chapter(40), Bound::Ongoing),
    ];
    let vague = (Bound::Unknown, Bound::Unknown);
    let mut reversed = twice.clone();
    reversed.reverse();
    for spans in [twice, reversed] {
        g.set_spans(id, &spans);
        for (at, seen) in [(10, CERTAIN), (20, PAST), (40, CERTAIN)] {
            assert_eq!(g.status(SON, LAN, at), seen, "{at}");
        }
    }
    g.set_spans(id, &[(g.chapter(1), g.chapter(10)), vague.clone()]);
    assert_eq!(g.status(SON, LAN, 5), CERTAIN);
    assert_eq!(g.status(SON, LAN, 20), UNCLEAR);
    g.set_spans(id, &[vague, (g.chapter(30), Bound::Ongoing)]);
    assert_eq!(g.status(SON, LAN, 20), UNCLEAR);
}

// Nghiệm thu P-G05: 6, khoảng theo cảnh ở Chương 12 có hai cảnh.
#[test]
fn scene_bounds_count_for_the_whole_chapter() {
    let mut g = Family::example();
    let id = g.marriage();
    let [first, second] = g.split_twelve();
    for (start, end, expected) in [
        (g.chapter(3), first.clone(), [CERTAIN, CERTAIN, PAST]),
        (second.clone(), Bound::Ongoing, [None, CERTAIN, CERTAIN]),
        (second.clone(), second.clone(), [None, CERTAIN, PAST]),
        (g.chapter(12), g.chapter(12), [None, CERTAIN, PAST]),
        (second.clone(), Bound::Unknown, [None, CERTAIN, UNCLEAR]),
        // Biên ngược sau khi dời cảnh: không phủ đơn vị nào.
        (second, first, [None, PAST, PAST]),
    ] {
        g.set_spans(id, &[(start, end)]);
        assert_eq!([11, 12, 13].map(|at| g.status(SON, LAN, at)), expected);
    }
}

// Nghiệm thu P-G05: 6, cảnh khi Timeline tắt không có vị trí: chưa rõ, không bỏ cạnh.
#[test]
fn unplaced_bounds_are_unclear() {
    let mut g = Family::example();
    let id = g.marriage();
    let [first, _] = g.split_twelve();
    g.timeline(false);
    let world = Bound::World(1.0);
    // Chương vào Lưu trữ không còn vị trí kể.
    g.archive_edges(&[g.f.chapters[39]]);
    for (start, end) in [
        (first.clone(), Bound::Ongoing),
        (g.chapter(3), first),
        (world, Bound::Ongoing),
        (g.chapter(20), Bound::Unknown),
        (Bound::Unknown, g.chapter(21)),
        (g.chapter(3), g.chapter(40)),
    ] {
        let spans = [(start, end)];
        g.set_spans(id, &spans);
        assert_eq!(g.status(SON, LAN, 21), UNCLEAR, "{spans:?}");
        assert_eq!(g.edge_status(HANH, id, 21), UNCLEAR);
        assert_eq!(g.member(HANH, LAN, 21), Some((-1, false)));
        assert_eq!(g.member(HANH, TU, 21), Some((0, true)));
        assert_eq!(g.status(HANH, LAN, 21), UNCLEAR);
    }
    // Kết thúc chưa rõ: ở đúng Chương bắt đầu vẫn là chắc chắn, như M7.
    g.set_spans(id, &[(g.chapter(5), Bound::Unknown)]);
    assert_eq!(g.status(SON, LAN, 5), CERTAIN);
    assert_eq!(g.status(SON, LAN, 6), UNCLEAR);
}

// Nghiệm thu P-G05: 7. Hạnh là cháu của Lạc; Ông Sáu nhận nuôi Hạnh, Sáu là con của người thứ 7.
#[test]
fn adoption_follows_the_asked_chapter() {
    let g = Family::example();
    let id = g.edge("cha/mẹ của", SAU, HANH, Some("nuôi"));
    g.parent(7, SAU);
    g.set_spans(id, &[(g.chapter(18), g.chapter(25))]);
    for (at, seen) in [(5, None), (18, CERTAIN), (25, CERTAIN), (30, PAST)] {
        assert_eq!(g.status(HANH, SAU, at), seen, "{at}");
        assert_eq!(g.status(SAU, HANH, at), seen, "{at}");
        assert_eq!(g.edge_status(HANH, id, at), seen, "{at}");
        // Hết nhận nuôi thì không suy tiếp ông bà nuôi, từ cả hai phía.
        let beyond = seen.filter(|s| !s.1);
        assert_eq!(g.status(HANH, 7, at), beyond, "{at}");
        assert_eq!(g.status(7, HANH, at), beyond, "{at}");
        // Cha mẹ ruột và ông nội vẫn đúng.
        assert_eq!(g.status(HANH, HAI, at), CERTAIN);
        assert_eq!(g.kin(HANH, LAC, at).unwrap().terms, [PaternalGrandfather]);
    }
    assert!(g.kin(HANH, SAU, 30).unwrap().adopted);
    // Cây vẫn đi qua cạnh nuôi đã kết thúc, như hôn nhân cũ.
    assert_eq!(g.member(HANH, 7, 30), Some((-2, true)));
    assert_eq!(g.member(HANH, 7, 5), None);
    g.set_spans(id, &[(Bound::Unknown, Bound::Unknown)]);
    assert_eq!(g.status(HANH, SAU, 5), UNCLEAR);
    assert_eq!(g.status(HANH, 7, 5), UNCLEAR);
    assert_eq!(g.member(HANH, 7, 5), Some((-2, false)));
    // Không gửi mốc: như trước P-G05, khoảng nhận nuôi không được xét.
    g.set_spans(id, &[(g.chapter(18), g.chapter(25))]);
    let kin = g.get(HANH, SAU);
    assert_eq!((kin.certain, kin.former), (true, false));
    assert_eq!(g.get(HANH, 7).role, Role::Grandparent);
}

// Nghiệm thu P-G05: Hợp đồng, cha mẹ ruột không xét khoảng.
#[test]
fn birth_parents_ignore_spans() {
    let g = Family::example();
    let id = g.get(HANH, HAI).via[0][0];
    g.set_spans(id, &[(g.chapter(18), g.chapter(25))]);
    for at in [5, 20, 30] {
        assert_eq!(g.status(HANH, HAI, at), CERTAIN);
        assert_eq!(g.edge_status(HANH, id, at), CERTAIN);
    }
}

// Nghiệm thu P-G05: 4
#[test]
fn half_siblings_look_at_birth_parents_only() {
    let g = Family::example();
    g.parent(6, HAI);
    g.parent(7, SON);
    assert!(g.get(HAI, SON).half);
    g.edge("cha/mẹ của", 8, HAI, Some("nuôi"));
    assert!(g.get(HAI, SON).half);
    assert!(g.get(SON, HAI).half);
    // Cha mẹ nuôi không thay được cha mẹ ruột còn thiếu.
    let h = Family::example();
    h.parent(6, HAI);
    h.edge("cha/mẹ của", 7, SON, Some("nuôi"));
    assert!(!h.get(HAI, SON).half);
}

// Nghiệm thu P-G05: Hợp đồng, một đường chắc chắn là đủ.
#[test]
fn one_certain_path_makes_the_person_certain() {
    let g = Family::example();
    // Người thứ 7 nhận nuôi Hạnh chưa rõ lúc nào, và là cha mẹ ruột của người thứ 8.
    let vague = g.edge("cha/mẹ của", 7, HANH, Some("nuôi"));
    g.set_spans(vague, &[(Bound::Unknown, Bound::Unknown)]);
    g.parent(7, 8);
    assert_eq!(g.status(HANH, 8, 5), UNCLEAR);
    assert_eq!(g.member(HANH, 8, 5), Some((0, false)));
    // Thêm đường anh em ruột qua Hải.
    g.parent(HAI, 8);
    assert_eq!(g.status(HANH, 8, 5), CERTAIN);
    assert_eq!(g.member(HANH, 8, 5), Some((0, true)));
    // Người thứ 7 nay cũng nối chắc chắn, qua người con ruột.
    assert_eq!(g.member(HANH, 7, 5), Some((-1, true)));
}

// Nghiệm thu P-G05: Hợp đồng, hôn nhân cũ cộng một hôn nhân chưa rõ là chưa rõ, không phải đang có.
#[test]
fn a_past_and_an_unclear_marriage_stay_unclear() {
    let g = Family::example();
    g.set_spans(g.marriage(), &[(g.chapter(1), g.chapter(10))]);
    let again = g.spouse(SON, LAN);
    g.set_spans(again, &[(Bound::Unknown, Bound::Unknown)]);
    assert_eq!(g.status(SON, LAN, 20), UNCLEAR);
    assert_eq!(g.status(HANH, LAN, 20), UNCLEAR);
}

// Nghiệm thu P-G05: 8
#[test]
fn siblings_by_label_stay_out_of_the_family() {
    let g = Family::example();
    g.edge("anh chị em của", HANH, 8, None);
    g.edge("bạn của", HANH, 9, None);
    for t in [8, 9] {
        assert_eq!(g.status(HANH, t, 5), None);
        assert_eq!(g.member(HANH, t, 5), None);
        assert!(g.read(t).unwrap().is_empty());
    }
}

// Nghiệm thu P-G05: Hợp đồng, mốc không có vị trí kể trả lỗi như cây nơi chốn.
#[test]
fn an_unplaced_chapter_is_rejected() {
    let g = Family::example();
    let at = Some(ChapterId(Uuid::new_v4()));
    g.f.vault
        .write(DbFile::Workspace, |tx| {
            let e = family_tree(tx, &g, &g.line, g.f.context, g.ids[HANH], at).unwrap_err();
            assert_issue(e, "chapter_id", "invalid");
            Ok(())
        })
        .unwrap();
}
