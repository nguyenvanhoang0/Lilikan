//! Nghiệm thu P-G36 qua `ed_doc_save` thật. Trong chữ mẫu, `1(` mở cảnh 1 và `)1` đóng cảnh 1.

use super::*;
use crate::foundation::n4_versions::prune_history;

mod restored;

type Paragraphs<'a> = &'a [(&'a str, &'a str)];
/// Mép đầu và mép cuối của một cảnh: đoạn, vị trí.
type Bounds = [(String, i64); 2];

struct Scenes {
    f: SaveFixture,
    revision: Uuid,
    /// Neo và phần cảnh theo số cảnh từ 1.
    anchors: Vec<Uuid>,
    parts: Vec<(Uuid, Uuid)>,
    texts: Vec<(String, String)>,
}

/// Chữ không còn dấu, và biên (đoạn, vị trí) của từng cảnh.
fn unmark(marked: Paragraphs<'_>) -> (Vec<(String, String)>, Vec<Bounds>) {
    let mut texts = Vec::new();
    let mut bounds: BTreeMap<u32, Bounds> = BTreeMap::new();
    for (id, marked) in marked {
        let mut text = String::new();
        let mut chars = marked.chars().peekable();
        while let Some(c) = chars.next() {
            let here = ((*id).to_owned(), text.chars().count() as i64);
            if let (Some(scene), Some('(')) = (c.to_digit(10), chars.peek()) {
                chars.next();
                bounds.entry(scene).or_default()[0] = here;
            } else if c == ')' {
                let scene = chars.next().unwrap().to_digit(10).unwrap();
                bounds.entry(scene).or_default()[1] = here;
            } else {
                text.push(c);
            }
        }
        texts.push(((*id).to_owned(), text));
    }
    (texts, bounds.into_values().collect())
}

impl Scenes {
    fn new(marked: Paragraphs<'_>) -> Self {
        Self::with_role(marked, "scene_prose")
    }

    fn with_role(marked: Paragraphs<'_>, role: &str) -> Self {
        Self::with_hook(marked, role, Box::new(TimelineAnchorSave))
    }

    fn with_hook(marked: Paragraphs<'_>, role: &str, hook: Box<dyn AnchorSaveHook>) -> Self {
        let f = SaveFixture::with_hook(("p3", 4), hook);
        // Bỏ cảnh dựng sẵn để số đếm chỉ gồm các cảnh của ca này.
        f.fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("DELETE FROM tl_scene_parts", [])?;
                tx.execute("UPDATE text_anchors SET current_binding_no = NULL", [])?;
                tx.execute("DELETE FROM anchor_revisions", [])?;
                tx.execute("DELETE FROM text_anchors", [])?;
                Ok(())
            })
            .unwrap();
        let (texts, bounds) = unmark(marked);
        let mut this = Self {
            revision: f.initial,
            f,
            anchors: Vec::new(),
            parts: Vec::new(),
            texts: Vec::new(),
        };
        this.send(texts).unwrap();
        for [start, end] in bounds {
            this.attach(role, (&start.0, start.1), (&end.0, end.1));
        }
        this
    }

    fn attach(&mut self, role: &str, start: (&str, i64), end: (&str, i64)) {
        let scene = self.f.fixture.scene(self.f.timeline, "Cảnh");
        let part = Uuid::new_v4();
        let target = self.f.target;
        let slot = if role == "outline" {
            "outline"
        } else {
            "prose"
        };
        let anchor_id = self
            .f
            .fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                let range = range(self.revision, start, end);
                let id = anchor::create(tx, target, role, "m04_tl", &range, NOW)?;
                tx.execute(
                    &format!(
                        "INSERT INTO tl_scene_parts (context_id, scene_id, scene_part_id,
                            part_order, {slot}_anchor_id, {slot}_binding_no)
                         VALUES (?1, ?2, ?3, 1, ?4, 1)"
                    ),
                    params![
                        target.context_id.to_bytes(),
                        scene.as_bytes(),
                        part.as_bytes(),
                        id.as_bytes()
                    ],
                )?;
                Ok(id)
            })
            .unwrap();
        self.anchors.push(anchor_id);
        self.parts.push((scene, part));
    }

    fn send(&mut self, texts: Vec<(String, String)>) -> Result<(), AppError> {
        let paragraphs: Vec<_> = texts.iter().map(|(id, text)| (&**id, &**text)).collect();
        let request = self.request(self.revision, &paragraphs);
        self.revision = self.f.send(request)?.revision_id;
        self.texts = texts;
        Ok(())
    }

    /// Đoạn trống không có nút chữ, đúng như trình soạn thảo gửi.
    fn request(&self, parent: Uuid, paragraphs: Paragraphs<'_>) -> EdDocSaveReq {
        let mut request = self.f.request(parent, paragraphs);
        for node in request.content["content"].as_array_mut().unwrap() {
            if node["content"][0]["text"] == "" {
                node.as_object_mut().unwrap().remove("content");
            }
        }
        request
    }

    fn save(&mut self, paragraphs: Paragraphs<'_>) {
        let texts = paragraphs
            .iter()
            .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()))
            .collect();
        self.send(texts).unwrap();
    }

    /// Khôi phục mốc cũ rồi so chỗ của các cảnh với dấu trong `after`.
    #[track_caller]
    fn restore(&mut self, source: Uuid, after: Paragraphs<'_>) {
        let request = VerRestoreReq {
            expected_rev: self.revision,
            ..self.f.restore_request(source)
        };
        self.revision = ver_restore(&self.f.editor, request, NOW)
            .unwrap()
            .revision_id;
        self.texts = unmark(after).0;
        self.assert_shown(after);
    }

    #[track_caller]
    fn assert_shown(&self, after: Paragraphs<'_>) {
        let expected: Vec<_> = after
            .iter()
            .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()))
            .collect();
        assert_eq!(self.shown(), expected);
        self.assert_parts_follow();
    }

    fn binding(&self, scene: usize) -> AnchorBinding {
        self.f
            .read(|conn| anchor::read_current(conn, self.anchors[scene - 1]))
            .unwrap()
    }

    /// Bản đang có với dấu của các cảnh còn chỗ. Kiểm luôn đoạn trích khớp chữ của vùng.
    fn shown(&self) -> Vec<(String, String)> {
        let mut marks: BTreeMap<(usize, i64, bool), String> = BTreeMap::new();
        for scene in 1..=self.anchors.len() {
            let binding = self.binding(scene);
            if binding.attachment == Attachment::Lost {
                continue;
            }
            let place = |boundary: &Boundary| {
                let index = self
                    .texts
                    .iter()
                    .position(|(id, _)| *id == boundary.paragraph_id)
                    .unwrap();
                (index, boundary.offset)
            };
            let (from, to) = (place(&binding.range.start), place(&binding.range.end));
            let mut text = String::new();
            let covered = self.texts.iter().enumerate().take(to.0 + 1).skip(from.0);
            for (index, (_, whole)) in covered {
                let chars: Vec<_> = whole.chars().collect();
                let start = if index == from.0 { from.1 as usize } else { 0 };
                let end = if index == to.0 {
                    to.1 as usize
                } else {
                    chars.len()
                };
                if index != from.0 {
                    text.push('\n');
                }
                text.extend(&chars[start..end]);
            }
            assert_eq!(binding.boundary_excerpt, Some(text));
            *marks.entry((to.0, to.1, false)).or_default() += &format!("){scene}");
            *marks.entry((from.0, from.1, true)).or_default() += &format!("{scene}(");
        }
        self.texts
            .iter()
            .enumerate()
            .map(|(index, (id, text))| {
                let mut shown = String::new();
                for at in 0..=text.chars().count() {
                    for opens in [false, true] {
                        if let Some(mark) = marks.get(&(index, at as i64, opens)) {
                            shown.push_str(mark);
                        }
                    }
                    shown.extend(text.chars().nth(at));
                }
                (id.clone(), shown)
            })
            .collect()
    }

    /// Lần gắn, hàng việc còn mở của Timeline, việc còn mở ở Cần xử lý.
    fn tallies(&self) -> [i64; 3] {
        self.f.read(|conn| {
            Ok(conn.query_row(
                "SELECT (SELECT count(*) FROM anchor_revisions),
                        (SELECT count(*) FROM tl_anchor_issues WHERE resolved_utc_ms IS NULL),
                        (SELECT count(*) FROM review_queue
                         WHERE item_kind = 'anchor_relink' AND state = 'open')",
                [],
                |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]),
            )?)
        })
    }

    fn open_issues(&self) -> i64 {
        self.tallies()[1]
    }

    /// Phần cảnh trỏ đúng lần gắn hiện hành của mọi neo còn chỗ.
    fn assert_parts_follow(&self) {
        self.f.read(|conn| {
            for (at, (scene, _)) in self.parts.iter().enumerate() {
                let binding = anchor::read_current(conn, self.anchors[at])?.unwrap();
                if binding.attachment == Attachment::Lost {
                    continue;
                }
                let parts =
                    super::super::super::parts::list(conn, self.f.target.context_id, *scene)?;
                let link = parts[0].prose.or(parts[0].outline);
                assert_eq!(link, Some((self.anchors[at], binding.binding_no)));
            }
            Ok(())
        });
    }
}

/// Lưu một lượt từ `before` sang chữ của `after`, rồi so chỗ của các cảnh với dấu trong `after`.
#[track_caller]
fn follows(before: Paragraphs<'_>, after: Paragraphs<'_>) {
    let mut scenes = Scenes::new(before);
    move_to(&mut scenes, after);
    let missing = unmark(before).1.len() - unmark(after).1.len();
    assert_eq!(scenes.open_issues(), missing as i64);
}

/// Lưu chữ của `after` rồi so chỗ của các cảnh với dấu trong đó.
#[track_caller]
fn move_to(scenes: &mut Scenes, after: Paragraphs<'_>) {
    scenes.send(unmark(after).0).unwrap();
    scenes.assert_shown(after);
}

/// Lưu lần lượt từng bước. Mọi cảnh có dấu ở bước đầu phải còn chỗ, hoặc có đúng một việc đang mở.
#[track_caller]
fn walk(steps: &[Paragraphs<'_>]) -> Scenes {
    let mut scenes = Scenes::new(steps[0]);
    let all = unmark(steps[0]).1.len();
    for after in &steps[1..] {
        move_to(&mut scenes, after);
        let missing = (all - unmark(after).1.len()) as i64;
        assert_eq!(scenes.tallies()[1..], [missing, missing], "{after:?}");
    }
    scenes
}

const SIX: Paragraphs<'_> = &[
    ("a", "1(Trời mưa suốt đêm. Sáu ngồi chờ.)1"),
    ("b", "2(Bà Tư đến."),
    ("c", "Hai người im lặng.)2"),
    ("d", "3(Đò sang sông.)3 4(Sáu nhìn bến. Gió lên.)4"),
    ("e", "5(Nắng.)5"),
    ("f", "6(Chợ đông. Người ta gọi nhau.)6"),
];

// Nghiệm thu P-G36, Mục tiêu và ca 1: sáu cảnh, mỗi cảnh sửa một từ trong cùng một lượt lưu.
#[test]
fn editing_a_word_in_each_of_six_scenes_keeps_them_all() {
    follows(
        SIX,
        &[
            ("a", "1(Trời mưa suốt ngày. Sáu ngồi chờ.)1"),
            ("b", "2(Bà Năm đến."),
            ("c", "Hai người im lặng.)2"),
            ("d", "3(Xuồng sang sông.)3 4(Sáu nhìn trời. Gió lên.)4"),
            ("e", "5(Mưa.)5"),
            ("f", "6(Chợ vắng. Người ta gọi nhau.)6"),
        ],
    );
}

// Nghiệm thu P-G36 ca 1: một chữ cái, một từ, cả câu; ở giữa, đúng đầu và đúng cuối cảnh.
#[test]
fn editing_inside_a_scene_stretches_its_range() {
    const BEFORE: Paragraphs<'_> = &[("a", "Gió. 1(Sáu nhìn bến. Đò sang. Bà cười.)1 Hết.")];
    for after in [
        "Gió. 1(Sáu nhìn bên. Đò sang. Bà cười.)1 Hết.",
        "Gió. 1(Sáu nhìn bến. Xuồng sang. Bà cười.)1 Hết.",
        "Gió. 1(Sáu nhìn bến. Chẳng thấy ai qua lại. Bà cười.)1 Hết.",
        "Gió. 1(Tư nhìn bến. Đò sang. Bà cười.)1 Hết.",
        "Gió. 1(Sáu nhìn bến. Đò sang. Bà khóc.)1 Hết.",
        "Gió. 1(Sáu nhìn bến. Đò sang. Bà cười)1 Hết.",
        "Gió. 1(nhìn bến. Đò sang. Bà cười.)1 Hết.",
        "Gió. 1(Bến vắng.)1 Hết.",
    ] {
        follows(BEFORE, &[("a", after)]);
    }
    // Ba vai của phần cảnh theo cùng một luật.
    for role in ["outline", "prose", "scene_prose"] {
        let mut scenes = Scenes::with_role(BEFORE, role);
        move_to(
            &mut scenes,
            &[("a", "Gió. 1(Sáu nhìn trời. Bà cười.)1 Hết.")],
        );
    }
}

// Nghiệm thu P-G36 ca 1: thay cùng một từ khắp đoạn, hai cảnh chung đoạn vẫn giáp nhau đúng chỗ.
#[test]
fn replacing_a_name_everywhere_keeps_the_border_between_scenes() {
    follows(
        &[("a", "1(Sáu nhìn bến. Sáu cười. )12(Đêm xuống. Sáu về.)2")],
        &[(
            "a",
            "1(Ông Bảy nhìn bến. Ông Bảy cười. )12(Đêm xuống. Ông Bảy về.)2",
        )],
    );
}

// Nghiệm thu P-G36 ca 2: chèn đoạn mới và xóa đoạn ở giữa cảnh.
#[test]
fn paragraphs_added_or_removed_in_the_middle_keep_both_ends() {
    const BEFORE: Paragraphs<'_> = &[("a", "Mở. 1(Một."), ("b", "Hai."), ("c", "Ba.)1 Kết.")];
    follows(BEFORE, &[("a", "Mở. 1(Một."), ("c", "Ba.)1 Kết.")]);
    follows(
        BEFORE,
        &[
            ("a", "Mở. 1(Một."),
            ("x", "Mới."),
            ("b", "Hai."),
            ("y", ""),
            ("c", "Ba.)1 Kết."),
        ],
    );
}

// Nghiệm thu P-G36 ca 3: chữ viết thêm sau cảnh thuộc cảnh khi cảnh hết ở cuối đoạn hoặc giáp cảnh sau.
#[test]
fn text_after_the_last_word_joins_only_a_scene_that_ends_there() {
    follows(&[("a", "Mở. 1(Một.)1")], &[("a", "Mở. 1(Một. Thêm nữa.)1")]);
    follows(&[("a", "1(Một.)1 Hết.")], &[("a", "1(Một.)1 Thêm. Hết.")]);
    follows(
        &[("a", "Mở. 1(Một.)1")],
        &[("a", "Mở. 1(Một.)1"), ("b", "Đoạn mới.")],
    );
    follows(
        &[("a", "Mở. 1(Một.)1"), ("z", "Hết.")],
        &[
            ("a", "Mở. 1(Một thêm.)1"),
            ("b", "Đoạn thêm."),
            ("z", "Hết."),
        ],
    );
    // Chữ đổi ở cuối cảnh mà đoạn mới tình cờ có chữ cũ: vẫn là đoạn mới.
    follows(
        &[("a", "1(Gió lên. Sáu cười.)1")],
        &[("a", "1(Gió lên. Sáu khóc.)1"), ("b", "Hắn cười.")],
    );
}

// Nghiệm thu P-G36 ca 4: Enter giữa đoạn đầu hoặc đoạn cuối, cảnh vẫn đủ chữ cũ.
#[test]
fn splitting_a_paragraph_keeps_the_part_that_moved_down() {
    follows(
        &[("a", "Mở. 1(Một. Hai."), ("b", "Ba. Bốn.)1")],
        &[
            ("a", "Mở. 1(Một."),
            ("x", "Hai."),
            ("b", "Ba."),
            ("y", "Bốn.)1"),
        ],
    );
    follows(
        &[("a", "1(Một. Hai.)1 Hết.")],
        &[("a", "1(Một."), ("x", "Mới gõ. Hai.)1 Hết.")],
    );
    // Tách ba, và viết đoạn mới sau phần cuối.
    follows(
        &[("a", "1(Một. Hai. Ba.)1")],
        &[
            ("a", "1(Một."),
            ("x", "Hai."),
            ("y", "Ba.)1"),
            ("z", "Xong."),
        ],
    );
    // Enter ngay đầu cảnh rồi viết đoạn mới phía trên: đoạn đó không thuộc cảnh.
    follows(
        &[("a", "1(Một. Hai.)1")],
        &[("a", "Trước."), ("x", "1(Một. Hai.)1")],
    );
    // Phần sang đoạn mới chỉ có dấu câu.
    follows(&[("a", "1(Một …)1")], &[("a", "1(Một"), ("x", "…)1")]);
}

// Nghiệm thu P-G36 ca 5: nối đoạn đầu vào đoạn trên, nối đoạn cuối với đoạn dưới.
#[test]
fn joining_paragraphs_carries_the_scene_into_the_receiving_paragraph() {
    follows(
        &[
            ("a", "Mở."),
            ("b", "1(Một."),
            ("c", "Hai.)1"),
            ("d", "Kết."),
        ],
        &[("a", "Mở.1(Một."), ("c", "Hai.)1Kết.")],
    );
    // Cả cảnh nằm trong đoạn được nối.
    follows(
        &[("a", "Mở đầu."), ("b", "1(Một.)1 Hai.")],
        &[("a", "Mở đầu.1(Một.)1 Hai.")],
    );
    // Chọn từ giữa đoạn trên tới giữa đoạn đầu của cảnh rồi xóa.
    follows(
        &[
            ("a", "Mở đầu dài."),
            ("b", "1(Một hai ba. Bốn năm."),
            ("c", "Sáu.)1"),
        ],
        &[("a", "Mở 1(ba. Bốn năm."), ("c", "Sáu.)1")],
    );
    // Hai cảnh ở hai đoạn được nối: vẫn giáp nhau tại chỗ nối, chữ gõ thêm ở đó thuộc cảnh trước.
    follows(
        &[("a", "1(Một.)1"), ("b", "2(Hai.)2")],
        &[("a", "1(Một.)12(Hai.)2")],
    );
    follows(
        &[("a", "1(Một.)1"), ("b", "2(Hai.)2")],
        &[("a", "1(Một. Rồi )12(Hai.)2")],
    );
}

// Nghiệm thu P-G36 ca 6: mất đoạn đầu hoặc đoạn cuối thì co về đoạn còn lại, trở lại thì cảnh lại đủ.
#[test]
fn losing_an_end_paragraph_shrinks_the_scene_until_it_comes_back() {
    const FULL: Paragraphs<'_> = &[
        ("a", "1(Một."),
        ("b", "Hai."),
        ("c", "Ba.)1"),
        ("z", "Hết."),
    ];
    let shrunk: [Paragraphs<'_>; 3] = [
        &[("b", "1(Hai."), ("c", "Ba.)1"), ("z", "Hết.")],
        &[("a", "1(Một."), ("b", "Hai.)1"), ("z", "Hết.")],
        &[("b", "1(Hai.)1"), ("z", "Hết.")],
    ];
    for after in shrunk {
        let mut scenes = Scenes::new(FULL);
        move_to(&mut scenes, after);
        assert_eq!(scenes.open_issues(), 0);
        move_to(&mut scenes, FULL);
    }
    // Hai lần co rồi hoàn tác một lượt.
    let mut scenes = Scenes::new(FULL);
    move_to(&mut scenes, shrunk[1]);
    move_to(&mut scenes, shrunk[2]);
    move_to(&mut scenes, FULL);
}

// Nghiệm thu P-G36 ca 7: xóa cả cảnh có đúng một việc; hoàn tác thì cảnh về chỗ và việc tự đóng.
#[test]
fn undoing_a_deleted_scene_returns_it_and_closes_the_task() {
    let cases: [(Paragraphs<'_>, Paragraphs<'_>); 5] = [
        (
            &[
                ("a", "Mở."),
                ("b", "1(Một."),
                ("c", "Hai.)1"),
                ("d", "Hết."),
            ],
            &[("a", "Mở."), ("d", "Hết.")],
        ),
        // Trình soạn thảo để lại một đoạn trống khi xóa cả vùng chọn.
        (
            &[
                ("a", "Mở."),
                ("b", "1(Một."),
                ("c", "Hai.)1"),
                ("d", "Hết."),
            ],
            &[("a", "Mở."), ("b", ""), ("d", "Hết.")],
        ),
        // Cảnh ở giữa hai cảnh khác trong cùng đoạn.
        (
            &[("a", "2(Câu một. )21(Câu hai. )13(Câu ba.)3")],
            &[("a", "2(Câu một. )23(Câu ba.)3")],
        ),
        // Cảnh ở đầu và ở cuối đoạn, cạnh cảnh khác.
        (&[("a", "1(Một. )12(Hai.)2")], &[("a", "2(Hai.)2")]),
        // Chữ của cảnh còn một chỗ giống khác ở đoạn khác.
        (
            &[("a", "1(Sáu cười.)1"), ("b", "Sáu cười. Sáu cười.")],
            &[("b", "Sáu cười. Sáu cười.")],
        ),
    ];
    for (full, without) in cases {
        let mut scenes = Scenes::new(full);
        move_to(&mut scenes, without);
        assert_eq!(scenes.tallies()[1..], [1, 1], "{without:?}");
        move_to(&mut scenes, full);
        assert_eq!(scenes.tallies()[1..], [0, 0], "{full:?}");
        let codes: (String, i64) = scenes.f.read(|conn| {
            Ok(conn.query_row(
                "SELECT resolution_code, count(*) FROM tl_anchor_issues",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        });
        assert_eq!(codes, ("relinked".into(), 1));
    }
}

// Nghiệm thu P-G36 ca 8: cắt cả cảnh dán chỗ khác, đoạn nhận ID mới.
#[test]
fn a_cut_scene_follows_its_only_copy() {
    let before: Paragraphs<'_> = &[
        ("a", "1(Một."),
        ("b", "Hai.)1"),
        ("c", "2(Ba.)2"),
        ("d", "Hết."),
    ];
    follows(
        before,
        &[
            ("c", "2(Ba.)2"),
            ("d", "Hết."),
            ("x", "1(Một."),
            ("y", "Hai.)1"),
        ],
    );
    // Đoạn trống ở chỗ cắt không giữ cảnh lại.
    follows(
        before,
        &[
            ("a", ""),
            ("c", "2(Ba.)2"),
            ("x", "1(Một."),
            ("y", "Hai.)1"),
            ("d", "Hết."),
        ],
    );
    // Dán vào cuối đoạn của cảnh khác: hai cảnh giáp nhau, không chồng.
    follows(
        &[("a", "1(Một. )1Hai. 2(Ba.)2")],
        &[("a", "Hai. 2(Ba.)21(Một. )1")],
    );
    // Hai bản dán, hoặc dán lọt giữa cảnh khác: hỏi lại.
    follows(
        before,
        &[
            ("c", "2(Ba.)2"),
            ("x", "Một."),
            ("y", "Hai."),
            ("x2", "Một."),
            ("y2", "Hai."),
        ],
    );
    follows(
        &[("a", "1(Một.)1"), ("c", "2(Ba. Bốn.)2")],
        &[("c", "2(Ba. Một. Bốn.)2")],
    );
}

// Nghiệm thu P-G36 ca 8: cảnh bị cắt không nhận chữ giống mà cảnh khác đang giữ.
#[test]
fn a_deleted_scene_does_not_take_text_that_belongs_to_another() {
    follows(
        &[("a", "1(Sáu cười.)1"), ("b", "2(Đêm. Sáu cười.)2")],
        &[("b", "2(Đêm. Sáu cười.)2")],
    );
}

// Nghiệm thu P-G36 ca 9: gõ đúng ranh giới thì thuộc cảnh trước; khúc xóa vắt qua cắt mỗi cảnh một phần.
#[test]
fn the_border_between_two_scenes_never_overlaps() {
    let before: Paragraphs<'_> = &[("a", "1(Câu một. )12(Rồi hai. Đêm ba.)2")];
    for after in [
        "1(Câu một. Thêm. )12(Rồi hai. Đêm ba.)2",
        // Chữ gõ trùng chữ đầu của cảnh sau.
        "1(Câu một. Rồi chen. )12(Rồi hai. Đêm ba.)2",
        "1(Câu )12(hai. Đêm ba.)2",
        "1(Câu mới)12( Đêm ba.)2",
    ] {
        follows(before, &[("a", after)]);
    }
    // Hai cảnh vốn chồng nhau thì vẫn chồng như cũ.
    follows(
        &[("a", "1(Một. 2(Hai. )1Ba.)2")],
        &[("a", "1(Một. 2(Hai rồi. )1Ba.)2")],
    );
}

/// Ghi mất bằng ca dùng của M4 khi chữ vẫn còn, như kho đã bị luật cũ gỡ chỗ.
fn mark_lost(scenes: &Scenes, scene: usize) {
    use super::super::super::parts::{PartKey, Problem, Role, report};
    let key = PartKey {
        context_id: scenes.f.target.context_id,
        part_id: scenes.parts[scene - 1].1,
    };
    let now = NOW + 1;
    scenes
        .f
        .fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            report(tx, key, Role::Prose, Problem::Lost, now).map(drop)
        })
        .unwrap();
}

// Nghiệm thu P-G36 ca 10: kho đang dùng có cảnh mất chỗ mà chữ còn, lượt lưu nào của Chương cũng dò.
#[test]
fn an_old_lost_scene_returns_when_its_text_has_one_place() {
    let before: Paragraphs<'_> = &[("a", "1(Một."), ("b", "Hai.)1"), ("z", "Hết.")];
    let mut scenes = Scenes::new(before);
    mark_lost(&scenes, 1);
    assert_eq!(scenes.open_issues(), 1);
    move_to(
        &mut scenes,
        &[("a", "1(Một."), ("b", "Hai.)1"), ("z", "Hết rồi.")],
    );
    assert_eq!(scenes.open_issues(), 0);

    // Hai chỗ cùng nguyên văn, hoặc chỗ đó đã thuộc cảnh khác: vẫn chờ tác giả.
    for (before, after) in [
        ("1(Sáu cười.)1 Sáu cười. Hết.", "Sáu cười. Sáu cười. Xong."),
        (
            "2(Đêm. 1(Sáu cười.)1 Gió.)2 Hết.",
            "2(Đêm. Sáu cười. Gió.)2 Xong.",
        ),
    ] {
        let mut scenes = Scenes::new(&[("a", before)]);
        mark_lost(&scenes, 1);
        move_to(&mut scenes, &[("a", after)]);
        assert_eq!(scenes.open_issues(), 1);
    }
}

// Nghiệm thu P-G36 ca 10: hai cảnh đang mất có cùng nguyên văn thì không cảnh nào được gắn.
#[test]
fn two_lost_scenes_with_the_same_text_both_wait() {
    let mut scenes = Scenes::new(&[
        ("a", "1(Sáu cười.)1"),
        ("b", "2(Sáu cười.)2"),
        ("z", "Hết."),
    ]);
    move_to(&mut scenes, &[("z", "Hết.")]);
    move_to(&mut scenes, &[("x", "Sáu cười."), ("z", "Hết.")]);
    assert_eq!(scenes.open_issues(), 2);
    // Cả hai chữ về đúng chỗ cũ thì cả hai cảnh trở lại.
    move_to(
        &mut scenes,
        &[
            ("a", "1(Sáu cười.)1"),
            ("b", "2(Sáu cười.)2"),
            ("z", "Hết."),
        ],
    );
    assert_eq!(scenes.open_issues(), 0);
}

// Nghiệm thu P-G36 ca 10: tác giả đã bỏ gắn thì chữ trở lại cũng không gắn lại.
#[test]
fn an_unlinked_scene_does_not_return() {
    let full: Paragraphs<'_> = &[("a", "1(Một.)1"), ("z", "Hết.")];
    let mut scenes = Scenes::new(full);
    move_to(&mut scenes, &[("z", "Hết.")]);
    scenes
        .f
        .fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            super::super::super::parts::unlink(
                tx,
                super::super::super::parts::PartKey {
                    context_id: scenes.f.target.context_id,
                    part_id: scenes.parts[0].1,
                },
                super::super::super::parts::Role::Prose,
                NOW + 1,
            )
        })
        .unwrap();
    scenes.save(&[("a", "Một."), ("z", "Hết.")]);
    assert_eq!(scenes.binding(1).attachment, Attachment::Lost);
}

// Nghiệm thu P-G36 ca 10b: một trăm lượt viết tiếp không thêm lần gắn, không giữ bản lưu giữa buổi.
#[test]
fn a_hundred_saves_at_the_end_add_no_history() {
    let mut scenes = Scenes::new(&[("a", "1(Một.)1"), ("b", "2(Hai.)2")]);
    let mut text = "Hai.".to_owned();
    for round in 0..100 {
        text.push_str(if round % 7 == 0 { " Sáu" } else { " đi" });
        scenes.save(&[("a", "Một."), ("b", &text)]);
    }
    assert_eq!(scenes.tallies(), [3, 0, 0]);
    let binding = scenes.binding(2);
    assert_eq!(binding.binding_no, 2);
    assert_eq!(binding.range.revision_id, scenes.revision);
    assert_eq!(binding.boundary_excerpt, Some(text));
    scenes.assert_parts_follow();

    let held = || -> i64 {
        scenes.f.read(|conn| {
            Ok(conn.query_row(
                "SELECT count(DISTINCT revision_id) FROM anchor_revisions",
                [],
                |row| row.get(0),
            )?)
        })
    };
    let revisions = || -> i64 {
        scenes.f.read(|conn| {
            Ok(conn.query_row("SELECT count(*) FROM doc_revisions", [], |row| row.get(0))?)
        })
    };
    assert_eq!(held(), 2);
    let before = revisions();
    assert!(before > 100);
    let year = 366 * 24 * 60 * 60 * 1000;
    let later = scenes.f.read(|conn| {
        Ok(
            conn.query_row("SELECT max(saved_utc_ms) FROM doc_revisions", [], |row| {
                row.get::<_, i64>(0)
            })?,
        )
    }) + year;
    prune_history(&scenes.f.fixture.vault, later).unwrap();
    assert!(revisions() < 20, "{} of {before} kept", revisions());
}

// Nghiệm thu P-G36, Hợp đồng: lần gắn còn bảng khác trỏ tới thì giữ nguyên và ghi lần mới.
#[test]
fn a_binding_used_elsewhere_is_not_rewritten() {
    let mut scenes = Scenes::new(&[("a", "1(Một.)1")]);
    move_to(&mut scenes, &[("a", "1(Một. Hai.)1")]);
    let used = scenes.binding(1);
    let evidence = Uuid::new_v4();
    scenes
        .f
        .fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO relation_evidence (evidence_id, context_id, link_object_id, link_kind,
                    anchor_id, binding_no, basis_role, created_utc_ms)
                 SELECT ?1, ?2, object_id, kind, ?4, ?5, 'x', ?6 FROM objects WHERE object_id = ?3",
                params![
                    evidence.as_bytes(),
                    scenes.f.target.context_id.to_bytes(),
                    scenes.parts[0].0.as_bytes(),
                    scenes.anchors[0].as_bytes(),
                    used.binding_no,
                    NOW
                ],
            )?;
            Ok(())
        })
        .unwrap();
    move_to(&mut scenes, &[("a", "1(Một. Hai. Ba.)1")]);
    assert_eq!(scenes.binding(1).binding_no, used.binding_no + 1);
    let kept = scenes
        .f
        .read(|conn| anchor::read_binding(conn, scenes.anchors[0], used.binding_no));
    assert_eq!(kept, Some(used));
}

// Nghiệm thu P-G36 ca 11: khôi phục mốc cũ như lượt lưu, cả lúc mất lẫn lúc trở lại, dù cảnh đã được
// sửa sau mốc đó.
#[test]
fn restoring_an_earlier_revision_moves_loses_and_returns_scenes() {
    let first: Paragraphs<'_> = &[("a", "1(Một."), ("b", "Hai.)1"), ("z", "Hết.")];
    let mut scenes = Scenes::new(first);
    let start = scenes.revision;
    move_to(
        &mut scenes,
        &[("a", "1(Một rưỡi."), ("b", "Hai.)1"), ("z", "Hết.")],
    );
    move_to(&mut scenes, &[("z", "Hết.")]);
    assert_eq!(scenes.open_issues(), 1);
    scenes.restore(start, first);
    assert_eq!(scenes.tallies()[1..], [0, 0]);

    let mut scenes = Scenes::new(first);
    let start = scenes.revision;
    let blank = scenes.f.blank;
    scenes.restore(blank, &[]);
    assert_eq!(scenes.open_issues(), 1);
    scenes.restore(start, first);
    assert_eq!(scenes.tallies()[1..], [0, 0]);
}

// Nghiệm thu P-G36 ca 11: đầu làm việc sang phiên bản khác, cảnh so với bản nó đang gắn.
#[test]
fn a_new_version_compares_with_the_bound_revision() {
    let mut scenes = Scenes::new(&[("a", "1(Một. Hai.)1 Hết.")]);
    scenes.revision = ver_create(
        &scenes.f.fixture.vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: scenes.f.target.context_id,
            doc_id: scenes.f.target.doc_id,
            expected_rev: scenes.revision,
            source_revision_id: Some(scenes.f.blank),
            label: None,
        },
        NOW,
    )
    .unwrap()
    .revision_id;
    move_to(&mut scenes, &[("a", "1(Một. Ba.)1 Hết.")]);
    assert_eq!(scenes.open_issues(), 0);
}

// Nghiệm thu P-G36 ca 12: Timeline tắt vẫn dời, vẫn gắn lại và đóng việc trong cùng lượt lưu.
#[test]
fn a_disabled_timeline_still_returns_the_scene() {
    let full: Paragraphs<'_> = &[("a", "1(Một.)1"), ("z", "Hết.")];
    let mut scenes = Scenes::new(full);
    move_to(&mut scenes, &[("z", "Hết.")]);
    assert_eq!(scenes.tallies()[1..], [1, 1]);
    set_feature(
        &scenes.f.fixture.vault,
        ScopeTarget::Story(scenes.f.fixture.story),
        false,
    );
    move_to(&mut scenes, full);
    assert_eq!(scenes.tallies()[1..], [0, 0]);
    move_to(&mut scenes, &[("a", "1(Một hai.)1"), ("z", "Hết.")]);
}

// Nghiệm thu P-G36 ca 12: gửi lại cùng `op_id` không ghi thêm; lỗi khi đóng việc quay lui cả lượt lưu.
#[test]
fn replay_and_failure_leave_the_returning_scene_consistent() {
    let mut scenes = Scenes::new(&[("a", "1(Một.)1"), ("z", "Hết.")]);
    move_to(&mut scenes, &[("z", "Hết.")]);
    let full = [("a", "Một."), ("z", "Hết.")];
    let fail = "CREATE TRIGGER fail_close BEFORE UPDATE ON review_queue
                BEGIN SELECT RAISE(ABORT, 'close failed'); END";
    let run = |sql: &str| {
        scenes
            .f
            .fixture
            .vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(sql)?))
            .unwrap();
    };
    run(fail);
    let tallies = scenes.tallies();
    let failed = scenes.request(scenes.revision, &full);
    assert_eq!(scenes.f.send(failed).unwrap_err().code, "db.integrity");
    assert_eq!(scenes.tallies(), tallies);
    assert_eq!(scenes.binding(1).attachment, Attachment::Lost);

    run("DROP TRIGGER fail_close");
    let first = scenes.request(scenes.revision, &full);
    let mut replay = scenes.request(scenes.revision, &full);
    replay.op_id = first.op_id;
    let saved = scenes.f.send(first).unwrap();
    let after = scenes.tallies();
    assert_eq!(after, [tallies[0] + 1, 0, 0]);
    assert_eq!(
        scenes.f.send(replay).unwrap().revision_id,
        saved.revision_id
    );
    assert_eq!(scenes.tallies(), after);
}

// Ca kề P-G36: kéo một đoạn đi chỗ khác không kéo cảnh phủ lên cảnh khác; kéo cả cảnh thì cảnh theo.
#[test]
fn dragging_paragraphs_does_not_spread_a_scene_over_another() {
    let before: Paragraphs<'_> = &[
        ("a", "1(Một."),
        ("b", "Hai."),
        ("c", "Ba.)1"),
        ("d", "2(Bốn."),
        ("e", "Năm.)2"),
    ];
    follows(
        before,
        &[
            ("a", "1(Một."),
            ("b", "Hai.)1"),
            ("d", "2(Bốn."),
            ("e", "Năm.)2"),
            ("c", "Ba."),
        ],
    );
    follows(
        before,
        &[
            ("d", "2(Bốn."),
            ("e", "Năm.)2"),
            ("a", "1(Một."),
            ("b", "Hai."),
            ("c", "Ba.)1"),
        ],
    );
}

// Bất biến 6: bản trước lượt lưu đọc một lần, mỗi đoạn so một lần, dù có bao nhiêu cảnh.
#[test]
fn many_scenes_share_one_reading_of_the_previous_text() {
    let (text, starts) = crowded(50, |index| format!("Sáu {index:03}. "));
    let mut scenes = Scenes::new(&[("q", &text)]);
    for &at in &starts {
        scenes.attach("scene_prose", ("q", at), ("q", at + 8));
    }
    let edited = format!("Ừ, {text}");
    let ((), visits) = with_breakpoints(&[], || scenes.save(&[("q", &edited)])).unwrap();
    assert_eq!(scenes.open_issues(), 0);
    assert_eq!(visits["n3.anchor.read_source"], 1);
    assert_eq!(visits["n3.anchor.compare_paragraph"], 1);
}

// P-G63, duyệt vòng 1 (B2): dán lại cả Chương thì bản cũ chỉ dò một lần cho mọi cảnh, khi cảnh còn chỗ và khi cảnh
// đang mất.
#[test]
fn many_scenes_share_one_search_of_the_old_text() {
    let paragraphs = |ids: &str| -> Vec<(String, String)> {
        (0..30)
            .map(|at| (format!("{ids}{at}"), format!("Sáu {at:02} nhìn bến.")))
            .collect()
    };
    let first = paragraphs("q");
    let mut scenes = Scenes::new(&[]);
    scenes.send(first.clone()).unwrap();
    for (id, text) in &first {
        scenes.attach("scene_prose", (id, 0), (id, text.chars().count() as i64));
    }
    for (ids, gone) in [("n", false), ("m", true)] {
        if gone {
            scenes.save(&[("z", "Hết.")]);
            assert_eq!(scenes.open_issues(), 30);
        }
        let ((), visits) = with_breakpoints(&[], || scenes.send(paragraphs(ids)).unwrap()).unwrap();
        assert_eq!(scenes.open_issues(), 0);
        assert_eq!(visits["n3.anchor.search_old_text"], 1);
    }
}

// Nghiệm thu P-G36, Bất biến 6, số đo: Chương 20.000 tiếng, 500 cảnh, so với luật cũ của neo thường.
// Chạy tay ở bản phát hành với --ignored --nocapture.
#[test]
#[ignore = "500 scenes in 20000 words, timing only"]
fn saves_with_500_scenes() {
    use std::time::{Duration, Instant};
    let sentence = |index: usize| {
        format!("Sáu {index:03} nhìn bến, gió lùa qua mái chèo. ")
            + &"Đò sang sông chậm. ".repeat(7)
    };
    let texts: Vec<_> = (0..500)
        .collect::<Vec<_>>()
        .chunks(10)
        .map(|scenes| {
            scenes
                .iter()
                .map(|&index| sentence(index))
                .collect::<String>()
        })
        .collect();
    let ids: Vec<_> = (0..texts.len()).map(|index| format!("q{index}")).collect();
    let hooks: [(&str, Box<dyn AnchorSaveHook>); 2] = [
        ("excerpt", Box::new(ExcerptAnchorSave)),
        ("span", Box::new(TimelineAnchorSave)),
    ];
    for (name, hook) in hooks {
        let paragraphs: Vec<_> = ids
            .iter()
            .map(|id| &**id)
            .zip(texts.iter().map(|t| &**t))
            .collect();
        let mut scenes = Scenes::with_hook(&paragraphs, "scene_prose", hook);
        for (paragraph, (id, _)) in paragraphs.iter().enumerate() {
            let mut at = 0;
            for scene in paragraph * 10..paragraph * 10 + 10 {
                let end = at + sentence(scene).chars().count() as i64;
                scenes.attach("scene_prose", (id, at), (id, end));
                at = end;
            }
        }
        let median = |mut times: Vec<Duration>| {
            times.sort();
            times[times.len() / 2]
        };
        let mut changed = texts.clone();
        // Gõ ở đoạn cuối: một cảnh đổi. Thêm chữ ở đầu mọi đoạn: 500 cảnh cùng dời.
        for (kind, from) in [("typing", texts.len() - 1), ("moving all", 0)] {
            let mut times = Vec::new();
            for _ in 0..7 {
                for text in &mut changed[from..] {
                    text.insert_str(0, "Ừ, ");
                }
                let sent = ids.iter().cloned().zip(changed.iter().cloned()).collect();
                let clock = Instant::now();
                scenes.send(sent).unwrap();
                times.push(clock.elapsed());
            }
            eprintln!("{name}, {kind}: {:?}", median(times));
        }
        assert_eq!(scenes.open_issues(), 0);
    }
    // Cảnh đang mất: mỗi lượt lưu có thêm một lượt tìm trên cả Chương.
    let paragraphs: Vec<_> = ids
        .iter()
        .map(|id| &**id)
        .zip(texts.iter().map(|t| &**t))
        .collect();
    let mut scenes = Scenes::new(&paragraphs);
    for (id, _) in &paragraphs {
        scenes.attach("scene_prose", (id, 0), (id, 40));
    }
    scenes.save(&[("z", "Hết.")]);
    assert_eq!(scenes.open_issues(), 50);
    let replaced: Vec<_> = texts
        .iter()
        .map(|text| text.replace("Sáu", "Tám"))
        .collect();
    for round in 0..3 {
        let last = format!("Hết {round}.");
        let mut sent: Vec<_> = ids
            .iter()
            .map(|id| format!("n{id}"))
            .zip(replaced.clone())
            .collect();
        sent.push(("z".into(), last));
        let clock = Instant::now();
        scenes.send(sent).unwrap();
        eprintln!("50 lost scenes: {:?}", clock.elapsed());
    }
    assert_eq!(scenes.open_issues(), 50);
    // 500 cảnh mỗi cảnh một đoạn: chọn cả Chương rồi dán lại (đoạn nào cũng nhận ID mới), dán bản mỗi cảnh đã sửa
    // một từ, viết lại mọi cảnh tại chỗ (P-G63, duyệt vòng 1).
    let words = |text: &str| -> Vec<(String, String)> {
        (0..500)
            .map(|at| (format!("q{at}"), text.replace('#', &format!("{at:03}"))))
            .collect()
    };
    let text = words(
        &("Sáu # nhìn bến, gió lùa qua mái chèo. ".to_owned() + &"Đò sang sông chậm. ".repeat(7)),
    );
    let edited = words(
        &("Tám # nhìn bến, gió lùa qua mái chèo. ".to_owned() + &"Đò sang sông chậm. ".repeat(7)),
    );
    let rewritten = words(&"Nắng# lên# cao# rồi#, chợ# tan# dần#. ".repeat(5));
    let fresh = |texts: &[(String, String)]| -> Vec<_> {
        texts
            .iter()
            .map(|(id, text)| (format!("n{id}"), text.clone()))
            .collect()
    };
    for (kind, sent, lost) in [
        ("pasting the chapter back", fresh(&text), 0),
        ("pasting it back edited", fresh(&edited), 500),
        ("rewriting all in place", rewritten, 0),
    ] {
        let marked: Vec<_> = text.iter().map(|(id, text)| (&**id, &**text)).collect();
        let mut scenes = Scenes::new(&marked);
        for (id, text) in &marked {
            scenes.attach("scene_prose", (id, 0), (id, text.chars().count() as i64));
        }
        let clock = Instant::now();
        scenes.send(sent.clone()).unwrap();
        eprintln!("500 paragraphs, {kind}: {:?}", clock.elapsed());
        assert_eq!(scenes.open_issues(), lost, "{kind}");
        let mut more = sent;
        more.push(("y".into(), "Thêm.".into()));
        let clock = Instant::now();
        scenes.send(more).unwrap();
        eprintln!("    the next save: {:?}", clock.elapsed());
        assert_eq!(scenes.open_issues(), lost, "{kind}");
        // Dán lại đúng chữ cũ: cảnh đang mất thì trở về.
        let clock = Instant::now();
        scenes.send(fresh(&fresh(&text))).unwrap();
        eprintln!("    pasting the first text: {:?}", clock.elapsed());
    }
}

// Duyệt vòng 1 #1462, B1 (Bất biến 4): nối đoạn của hai cảnh rồi hoàn tác, mỗi cảnh về đúng đoạn của nó.
#[test]
fn undoing_a_join_keeps_neighbouring_scenes_apart() {
    const TWO: Paragraphs<'_> = &[("a", "1(Một.)1"), ("c", "2(Hai.)2"), ("z", "Hết.")];
    const JOINED: Paragraphs<'_> = &[("a", "1(Một.)12(Hai.)2"), ("z", "Hết.")];
    walk(&[TWO, JOINED, TWO, JOINED, TWO]);
    // Sửa ở chỗ nối trước khi hoàn tác.
    walk(&[
        TWO,
        JOINED,
        &[("a", "1(Một!)12(Hai.)2"), ("z", "Hết.")],
        TWO,
    ]);
    walk(&[
        TWO,
        JOINED,
        &[("a", "1(Một. Thêm.)12(Hai.)2"), ("z", "Hết.")],
        TWO,
    ]);
    // Tách ngay tại ranh giới, có hoặc không gõ thêm. Đoạn mới giữa hai cảnh không thuộc cảnh nào (ca 3).
    let shared: Paragraphs<'_> = &[("a", "1(Một. )12(Hai người.)2")];
    for after in [
        &[("a", "1(Một. )1"), ("x", "2(Hai người.)2")][..],
        &[("a", "1(Một.)1"), ("x", "2(Hai người.)2")],
        &[("a", "1(Một. Thêm.)1"), ("x", "2(Hai người.)2")],
        &[("a", "1(Một. )1"), ("x", "Mới. 2(Hai người.)2")],
        &[("a", "1(Một. )1"), ("x", "Mới."), ("y", "2(Hai người.)2")],
        &[("a", "1(Một. )1"), ("x", ""), ("y", "2(Hai người.)2")],
    ] {
        follows(shared, after);
    }
}

// Duyệt vòng 1 #1462, B1 (Bất biến 4): xóa cảnh giữa, nối hai cảnh còn lại rồi hoàn tác.
#[test]
fn undoing_a_join_over_a_deleted_scene_keeps_all_three_apart() {
    const THREE: Paragraphs<'_> = &[
        ("a", "1(Một.)1"),
        ("c", "2(Hai.)2"),
        ("d", "3(Ba.)3"),
        ("z", "Hết."),
    ];
    const TWO: Paragraphs<'_> = &[("a", "1(Một.)1"), ("d", "3(Ba.)3"), ("z", "Hết.")];
    const JOINED: Paragraphs<'_> = &[("a", "1(Một.)13(Ba.)3"), ("z", "Hết.")];
    walk(&[THREE, TWO, JOINED, TWO, THREE]);
    walk(&[THREE, TWO, JOINED, THREE]);
    walk(&[
        THREE,
        TWO,
        JOINED,
        &[("a", "1(Một!)13(Ba.)3"), ("z", "Hết.")],
        THREE,
    ]);
    let mut scenes = Scenes::new(THREE);
    let start = scenes.revision;
    move_to(&mut scenes, TWO);
    move_to(&mut scenes, JOINED);
    scenes.restore(start, THREE);
    assert_eq!(scenes.tallies()[1..], [0, 0]);
}

// Duyệt vòng 1 #1462, B1 (Bất biến 4): cảnh trở lại không chui vào giữa cảnh mà trước đó nó đứng ngoài;
// cảnh vốn lồng trong cảnh khác thì vẫn về chỗ lồng.
#[test]
fn a_returning_scene_enters_only_a_scene_that_held_it() {
    let mut scenes = Scenes::new(&[]);
    scenes.save(&[("a", "Một."), ("c", "Hai."), ("b", "Ba.")]);
    let between = scenes.revision;
    scenes.save(&[("a", "Một."), ("b", "Ba."), ("c", "Hai.")]);
    scenes.attach("scene_prose", ("a", 0), ("b", 3));
    scenes.attach("scene_prose", ("c", 0), ("c", 4));
    move_to(&mut scenes, &[("a", "1(Một."), ("b", "Ba.)1")]);
    scenes.restore(between, &[("a", "1(Một."), ("c", "Hai."), ("b", "Ba.)1")]);
    assert_eq!(scenes.open_issues(), 1);

    const NESTED: Paragraphs<'_> = &[("a", "1(Một."), ("c", "2(Hai.)2"), ("b", "Ba.)1")];
    const OUTER: Paragraphs<'_> = &[("a", "1(Một."), ("b", "Ba.)1")];
    walk(&[NESTED, OUTER, NESTED]);
    // Chữ của cảnh trong gõ sau khi gắn.
    const GROWN: Paragraphs<'_> = &[("a", "1(Một."), ("c", "2(Hai rưỡi.)2"), ("b", "Ba.)1")];
    walk(&[NESTED, GROWN, OUTER, GROWN]);
}

// Duyệt vòng 1 #1462, B2 (Bất biến 3): cảnh đã sửa rồi mất, hoàn tác nhiều bước trong một lượt lưu.
#[test]
fn undoing_past_the_last_edit_returns_the_whole_scene() {
    const FULL: Paragraphs<'_> = &[("a", "1(Một."), ("b", "Hai.)1"), ("z", "Hết.")];
    const EDITED: Paragraphs<'_> = &[("a", "1(Một rưỡi."), ("b", "Hai.)1"), ("z", "Hết.")];
    const GONE: Paragraphs<'_> = &[("z", "Hết.")];
    // Xóa cả vùng chọn để lại đoạn đầu trống.
    const EMPTIED: Paragraphs<'_> = &[("a", ""), ("z", "Hết.")];
    for gone in [GONE, EMPTIED] {
        walk(&[FULL, EDITED, gone, FULL]);
        walk(&[FULL, EDITED, gone, EDITED, FULL]);
        // Chữ viết sau khi gắn, nên không lần gắn nào còn giữ đúng nguyên văn trở lại.
        walk(&[
            &[("a", "1(Mưa."), ("b", "Gió.)1"), ("z", "Hết.")],
            FULL,
            EDITED,
            gone,
            FULL,
        ]);
    }
    // Cảnh đã trở lại một lần rồi lại mất.
    walk(&[FULL, EDITED, GONE, EDITED, GONE, FULL]);
    // Cảnh nằm trong một đoạn, giữa chữ khác.
    for gone in ["Gió.  Hết.", "Gió. Hết."] {
        walk(&[
            &[("a", "Gió. 1(Mưa.)1 Hết.")],
            &[("a", "Gió. 1(Sáu nhìn bến.)1 Hết.")],
            &[("a", "Gió. 1(Sáu nhìn bến xa.)1 Hết.")],
            &[("a", gone)],
            &[("a", "Gió. 1(Sáu nhìn bến.)1 Hết.")],
        ]);
    }
}

// Duyệt vòng 1 #1462, B2 (Bất biến 3): cảnh bị xóa dần qua hai lượt lưu, rồi chữ về một lượt hay từng đoạn.
#[test]
fn a_scene_deleted_in_steps_returns_with_its_full_range() {
    const FULL: Paragraphs<'_> = &[("a", "1(Một."), ("b", "Hai.)1"), ("z", "Hết.")];
    const FIRST: Paragraphs<'_> = &[("a", "1(Một.)1"), ("z", "Hết.")];
    const LAST: Paragraphs<'_> = &[("b", "1(Hai.)1"), ("z", "Hết.")];
    const GONE: Paragraphs<'_> = &[("z", "Hết.")];
    for part in [FIRST, LAST] {
        walk(&[FULL, part, GONE, FULL]);
        walk(&[FULL, part, GONE, part, FULL]);
    }
    // Sửa, xóa dần, rồi hoàn tác qua cả lượt sửa.
    const EDITED: Paragraphs<'_> = &[("a", "1(Một rưỡi."), ("b", "Hai.)1"), ("z", "Hết.")];
    const EDITED_FIRST: Paragraphs<'_> = &[("a", "1(Một rưỡi.)1"), ("z", "Hết.")];
    let written: Paragraphs<'_> = &[("a", "1(Mưa."), ("b", "Gió.)1"), ("z", "Hết.")];
    walk(&[written, FULL, EDITED, EDITED_FIRST, GONE, FULL]);
    walk(&[
        written,
        FULL,
        EDITED,
        EDITED_FIRST,
        GONE,
        EDITED_FIRST,
        FULL,
    ]);
    // Cảnh chưa mất hẳn: đoạn cuối về cùng lượt với một chỗ sửa khác.
    walk(&[written, FULL, EDITED, EDITED_FIRST, FULL]);

    // Một đoạn, xóa dần từ cuối.
    let whole: Paragraphs<'_> = &[("a", "1(Một hai ba.)1")];
    let start: Paragraphs<'_> = &[("a", "1(Một)1")];
    let empty: Paragraphs<'_> = &[("a", "")];
    walk(&[whole, start, empty, whole]);
    walk(&[whole, start, empty, start, whole]);
    walk(&[&[("a", "1(Mưa.)1")], whole, start, empty, whole]);
    walk(&[
        &[("a", "Gió. 1(Một hai ba.)1 Hết.")],
        &[("a", "Gió. 1(Một)1 Hết.")],
        &[("a", "Gió.  Hết.")],
        &[("a", "Gió. 1(Một hai ba.)1 Hết.")],
    ]);
}

// Ca kề của B2: chữ mới gõ vào chỗ cảnh vừa mất không phải chữ trở lại; vùng tác giả tự gắn lại là ý mới
// nhất, không lùi qua đó.
#[test]
fn new_text_or_a_new_manual_range_does_not_bring_back_the_old_one() {
    walk(&[
        &[("a", "1(Một hai ba.)1")],
        &[("a", "1(Một hai.)1")],
        &[("a", "")],
        &[("a", "Trời sáng.")],
    ]);
    let full: Paragraphs<'_> = &[("a", "1(Một."), ("b", "Hai.)1"), ("z", "Hết.")];
    let mut scenes = Scenes::new(full);
    let by_hand = range(scenes.revision, ("a", 0), ("a", 4));
    let anchor_id = scenes.anchors[0];
    scenes
        .f
        .fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            let attachment = Attachment::Relinked;
            let number = anchor::relink(tx, anchor_id, "m04_tl", &by_hand, attachment, NOW + 1)?;
            tx.execute("UPDATE tl_scene_parts SET prose_binding_no = ?1", [number])?;
            Ok(())
        })
        .unwrap();
    let narrowed: Paragraphs<'_> = &[("a", "1(Một.)1"), ("b", "Hai."), ("z", "Hết.")];
    scenes.assert_shown(narrowed);
    move_to(&mut scenes, &[("z", "Hết.")]);
    move_to(&mut scenes, narrowed);
}

// Duyệt vòng 1 #1462, Nên sửa: chữ gõ dính vào từ đầu hay từ cuối của cảnh là sửa chính từ đó.
#[test]
fn letters_added_to_the_first_or_last_word_stay_in_the_scene() {
    for (before, after) in [
        ("Gió. 1(ói nhìn.)1 Hết.", "Gió. 1(nói nhìn.)1 Hết."),
        ("Gió. 1(ói nhìn.)1 Hết.", "Gió. Rồi 1(nói nhìn.)1 Hết."),
        ("Gió. 1(Sáu nhì)1. Hết.", "Gió. 1(Sáu nhìn)1. Hết."),
        ("Gió. 1(Sáu nhì)1. Hết.", "Gió. 1(Sáu nhìn)1 bến. Hết."),
        ("Gió. 1(Sáu.)1 Hết.", "Gió. Rồi 1(Sáu.)1 Hết."),
    ] {
        follows(&[("a", before)], &[("a", after)]);
    }
}

// Ca kề của B1, B2: xóa trống một đoạn mà các cảnh dùng chung rồi hoàn tác. Cảnh qua nhiều đoạn chỉ mất
// một phần, không được nuốt chỗ của cảnh vừa trở lại.
#[test]
fn emptying_a_shared_paragraph_and_undoing_restores_every_scene() {
    walk(&[
        &[("a", "1(Một.)12(Hai.)23(Ba."), ("b", "Bốn.)3")],
        &[("a", "3("), ("b", "Bốn.)3")],
        &[("a", "1(Một.)12(Hai.)23(Ba."), ("b", "Bốn.)3")],
    ]);
    walk(&[
        &[
            ("a", "1(Một."),
            ("b", "Hai.)12(Ba.)23(Bốn.)3"),
            ("z", "Hết."),
        ],
        &[("a", "1(Một."), ("b", ")1"), ("z", "Hết.")],
        &[
            ("a", "1(Một."),
            ("b", "Hai.)12(Ba.)23(Bốn.)3"),
            ("z", "Hết."),
        ],
    ]);
    // Hai cảnh cùng chỉ còn một nửa.
    walk(&[
        &[("a", "1(Một."), ("b", "Hai.)12(Ba."), ("c", "Bốn.)2")],
        &[("a", "1(Một."), ("b", ")12("), ("c", "Bốn.)2")],
        &[("a", "1(Một."), ("b", "Hai.)12(Ba."), ("c", "Bốn.)2")],
    ]);
}

// Ca kề của B1: hai cảnh giáp nhau ở đầu một đoạn, nối đoạn dưới lên rồi hoàn tác.
#[test]
fn a_border_at_the_start_of_a_paragraph_stays_when_it_splits() {
    let apart: Paragraphs<'_> = &[("a", "1(Một."), ("b", ")12("), ("c", "Ba bốn.)2")];
    let full: Paragraphs<'_> = &[("a", "1(Một."), ("b", "Hai.)12(Ba."), ("c", "Ba bốn.)2")];
    walk(&[
        full,
        apart,
        &[("a", "1(Một."), ("b", ")12(Ba bốn.)2")],
        &[("a", "1(Một."), ("b", ")1"), ("n", "2(Ba bốn.)2")],
        &[("a", "1(Một."), ("b", ")12(Ba bốn.)2")],
        apart,
        full,
    ]);
}

// Duyệt vòng 2 #1462, B1' (Bất biến 4; ca 3, 4, 9): Enter ở ranh giới và sửa chữ hai bên trong cùng một
// lượt lưu. Từ đầu của cảnh sau không sang cảnh trước.
#[test]
fn a_break_and_an_edit_at_the_border_in_one_save_keep_each_word_in_its_scene() {
    let shared: Paragraphs<'_> = &[
        ("a", "1(Sáu nhìn bến, )12(bà Tư đến ngồi.)2"),
        ("z", "Hết."),
    ];
    for (above, below) in [
        ("1(Sáu nhìn bến.)1", "2(Bà Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến, )1", "2(Bà Tư đến ngồi.)2"),
        ("1(Sáu nhìn bế.)1", "2(Bà Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến xa.)1", "2(Bà Tư đến ngồi.)2"),
        ("1(Sáu nhìn trời.)1", "2(Cô Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến, )1", "2(Cô Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến, )1", "2(Bà cụ Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến, )1", "2(Mấy cô Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến, rồi thôi.)1", "2(Mấy cô Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến.)1", "— 2(Bà Tư đến ngồi.)2"),
        ("1(Sáu nhìn bến.)1", "Mưa rơi. 2(bà Tư đến ngồi.)2"),
    ] {
        let split: Paragraphs<'_> = &[("a", above), ("x", below), ("z", "Hết.")];
        follows(shared, split);
        // Hoàn tác cả hai trong một lượt lưu. Trừ khi từ ở cả hai bên ranh giới đều bị thay và số từ
        // khác nhau: chữ trở lại không cho biết từ nào của cảnh nào, nên thuộc cảnh trước (ca 9).
        if !below.contains(" 2(") && !above.contains("rồi thôi") {
            walk(&[shared, split, shared]);
        }
    }
    // Đoạn viết chen sau đó không thuộc cảnh nào.
    walk(&[
        shared,
        &[
            ("a", "1(Sáu nhìn bến, )1"),
            ("x", "2(Bà Tư đến ngồi.)2"),
            ("z", "Hết."),
        ],
        &[
            ("a", "1(Sáu nhìn bến, )1"),
            ("m", "Mưa rơi mãi."),
            ("x", "2(Bà Tư đến ngồi.)2"),
            ("z", "Hết."),
        ],
    ]);
    // Ranh giới ngay sau một từ bị thay bằng chữ ở cả hai đoạn.
    follows(
        &[("a", "1(Trời mưa suốt đi)12(. sang sông với Sáu.)2")],
        &[
            ("a", "1(Trời mưa suốt đêm.)1"),
            ("x", "2(Đò sang sông với Sáu.)2"),
        ],
    );
    // Enter trước dấu cách ở ranh giới.
    follows(
        &[("a", "1(Một. )12(Hai người.)2")],
        &[("a", "1(Một.)1"), ("x", "Mới. 2(Hai người.)2")],
    );
}

// Duyệt vòng 2 #1462, B1': như trên với một cảnh bắt đầu hoặc hết ở giữa đoạn.
#[test]
fn a_break_and_an_edit_at_the_edge_of_a_lone_scene_leave_new_text_outside() {
    let opens: Paragraphs<'_> = &[("a", "Gió lên, 1(bà Tư đến.)1")];
    let below: Paragraphs<'_> = &[("a", "Gió lên, "), ("x", "1(Bà Tư đến.)1")];
    walk(&[
        opens,
        below,
        &[
            ("a", "Gió lên, "),
            ("m", "Mưa rơi mãi."),
            ("x", "1(Bà Tư đến.)1"),
        ],
    ]);
    walk(&[opens, below, opens]);
    follows(opens, &[("a", "Gió lên."), ("x", "1(Cô Tư đến.)1")]);
    let closes: Paragraphs<'_> = &[("a", "1(Sáu nhìn bến, )1bà Tư đến.")];
    follows(closes, &[("a", "1(Sáu nhìn bến.)1"), ("x", "Bà Tư đến.")]);
    follows(closes, &[("a", "1(Sáu nhìn bến.)1"), ("x", "Cô Tư đến.")]);
    // Từ cuối của cảnh xuống đoạn mới vẫn thuộc cảnh (ca 4).
    follows(
        &[("a", "1(Sáu nhìn à)1 bến.")],
        &[("a", "1(Sáu nhìn"), ("x", "À)1 bến.")],
    );
}

// Duyệt vòng 2 #1462, B1' (iii): nối đoạn, sửa từ đầu của cảnh sau, rồi hoàn tác cả hai một lượt.
#[test]
fn undoing_a_join_and_an_edit_together_restores_both_scenes() {
    const TWO: Paragraphs<'_> = &[
        ("a", "1(Trời mưa suốt đêm.)1"),
        ("b", "2(Bà Tư đến ngồi.)2"),
        ("z", "Hết."),
    ];
    const JOINED: Paragraphs<'_> = &[
        ("a", "1(Trời mưa suốt đêm.)12(Bà Tư đến ngồi.)2"),
        ("z", "Hết."),
    ];
    for edited in [
        "1(Trời mưa suốt đêm.)12(Cô Tư đến ngồi.)2",
        "1(Trời mưa suốt đêm.)12(Mấy cô Tư đến ngồi.)2",
        "1(Trời mưa suốt đêm, )12(bà Tư đến ngồi.)2",
        "1(Trời mưa suốt ngày, )12(cô Tư đến ngồi.)2",
    ] {
        let edited: Paragraphs<'_> = &[("a", edited), ("z", "Hết.")];
        walk(&[TWO, JOINED, edited, TWO]);
        // Nối và sửa trong cùng một lượt lưu.
        walk(&[TWO, edited, TWO]);
    }
}

// Ca kề của B1' khi không xuống đoạn: đổi dấu câu ở ranh giới và viết hoa từ sau nó.
#[test]
fn an_edit_across_the_border_gives_each_scene_its_own_words() {
    let before: Paragraphs<'_> = &[("a", "1(Sáu nhìn bến, )12(bà Tư đến.)2")];
    for after in [
        "1(Sáu nhìn bến. )12(Bà Tư đến.)2",
        "1(Sáu nhìn bến xa. )12(Bà Tư đến.)2",
        "1(Sáu nhìn trời. )12(Cô Tư đến.)2",
    ] {
        walk(&[before, &[("a", after)], before]);
    }
    // Thay cả từ cuối lẫn dấu câu của cảnh rồi hoàn tác: dấu câu về cùng từ.
    walk(&[
        &[("a", "1(Người gọi nhau.)1 Chợ vắng.")],
        &[("a", "1(Người gọi ai)1 Chợ vắng.")],
        &[("a", "1(Người gọi nhau.)1 Chợ vắng.")],
    ]);
    walk(&[
        &[("a", "1(Người gọi nhau. )12(Chợ vắng.)2")],
        &[("a", "1(Người gọi ai)12(Chợ vắng.)2")],
        &[("a", "1(Người gọi nhau. )12(Chợ vắng.)2")],
    ]);
}

/// Mọi vị trí đầu từ của một đoạn, kèm cuối đoạn.
fn word_starts(text: &str) -> Vec<usize> {
    let chars: Vec<_> = text.chars().collect();
    (0..=chars.len())
        .filter(|&at| at == 0 || at == chars.len() || (chars[at - 1] == ' ' && chars[at] != ' '))
        .collect()
}

/// Mọi bản sau khi bôi xóa từ một đầu từ của đoạn `first` tới một đầu từ của đoạn `last`.
fn cuts(texts: &[(String, String)], first: usize, last: usize) -> Vec<Vec<(String, String)>> {
    let mut found = Vec::new();
    for from in word_starts(&texts[first].1) {
        for to in word_starts(&texts[last].1) {
            if first == last && from >= to {
                continue;
            }
            let head = texts[first].1.chars().take(from);
            let tail = texts[last].1.chars().skip(to);
            let mut left = texts[..first].to_vec();
            left.push((texts[first].0.clone(), head.chain(tail).collect()));
            left.extend_from_slice(&texts[last + 1..]);
            found.push(left);
        }
    }
    found
}

// Quyết định TL vòng 3 #1462 (B3; Bất biến 3, 4): bôi xóa qua ranh giới hai cảnh, lưu, hoàn tác, lưu.
// Quét mọi cặp đầu từ, mỗi đoạn một vị trí: hai cảnh luôn về đúng chỗ, cùng neo, không còn việc nào.
#[test]
fn undoing_any_cut_across_two_scenes_restores_both() {
    let pairs = [
        (
            "1(Bến chờ về sông người bến đến.)1",
            "2(Bay nắng về ngồi.)2",
        ),
        ("1(Trời mưa suốt đêm.)1", "2(Bà Tư đến ngồi chờ đò.)2"),
        (
            "1(Sáu nhìn bến, gió lên.)1",
            "2(Đò sang sông, Sáu nhìn theo.)2",
        ),
    ];
    let mut wrong = Vec::new();
    for (above, below) in pairs {
        let full: Paragraphs<'_> = &[("c", above), ("e", below), ("z", "Hết.")];
        let texts = unmark(full).0;
        for cut in cuts(&texts, 0, 1) {
            let mut scenes = Scenes::new(full);
            scenes.send(cut).unwrap();
            let between = scenes.shown();
            scenes.send(texts.clone()).unwrap();
            let after = scenes.shown();
            let is_back = after
                .iter()
                .map(|(id, text)| (&**id, &**text))
                .eq(full.iter().copied());
            if !is_back || scenes.tallies()[1..] != [0, 0] {
                wrong.push((between, after));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

// Ca kề của B3: cảnh đã sửa sau khi gắn, cảnh nhiều đoạn, xóa trùm cảnh ở giữa, cảnh lồng nhau, hai cảnh
// cùng đoạn. Xóa rồi hoàn tác lặp lại trên cùng một kho; xóa rồi khôi phục mốc.
#[test]
fn undoing_or_restoring_a_cut_works_whatever_happened_before() {
    let z = ("z", "Hết.");
    let cases: [(&[Paragraphs<'_>], usize, usize); 6] = [
        (
            &[
                &[
                    ("c", "1(Bến đợi về sông.)1"),
                    ("e", "2(Mây nắng về ngồi.)2"),
                    z,
                ],
                &[
                    ("c", "1(Bến chờ về sông.)1"),
                    ("e", "2(Bay nắng về ngồi.)2"),
                    z,
                ],
            ],
            0,
            1,
        ),
        // Chữ ngoài cảnh 2 đổi sau lần gắn, nên cả đoạn không còn giống lần đó mà phần của cảnh thì còn.
        (
            &[
                &[
                    ("c", "1(Bến chờ về sông.)1"),
                    ("e", "2(Bay nắng về.)2 3(Mưa rơi.)3"),
                ],
                &[
                    ("c", "1(Bến chờ về sông.)1"),
                    ("e", "2(Bay nắng về.)2 3(Mưa to.)3"),
                ],
            ],
            0,
            1,
        ),
        (
            &[
                &[
                    ("a", "1(Gió lên."),
                    ("c", "Bến đợi về sông.)1"),
                    ("e", "2(Mây nắng về."),
                    ("f", "Chợ vắng.)2"),
                ],
                &[
                    ("a", "1(Gió lên."),
                    ("c", "Bến chờ về sông.)1"),
                    ("e", "2(Bay nắng về."),
                    ("f", "Chợ vắng.)2"),
                ],
            ],
            1,
            2,
        ),
        (
            &[&[
                ("c", "1(Bến chờ về sông.)1"),
                ("m", "3(Mưa rơi.)3"),
                ("e", "2(Bay nắng về ngồi.)2"),
            ]],
            0,
            2,
        ),
        (
            &[&[
                ("c", "Gió. 1(Bến chờ về.)1"),
                ("e", "2(Bay 3(nắng về)3 ngồi.)2 Mưa."),
            ]],
            0,
            1,
        ),
        (
            &[
                &[("c", "1(Bến đợi về sông. )12(Mây nắng về ngồi.)2"), z],
                &[("c", "1(Bến chờ về sông. )12(Bay nắng về ngồi.)2"), z],
            ],
            0,
            0,
        ),
    ];
    for (steps, first, last) in cases {
        let full = *steps.last().unwrap();
        let cuts = cuts(&unmark(full).0, first, last);
        let mut scenes = walk(steps);
        for cut in &cuts {
            scenes.send(cut.clone()).unwrap();
            move_to(&mut scenes, full);
            assert_eq!(scenes.tallies()[1..], [0, 0], "{cut:?}");
        }
        for cut in cuts.into_iter().step_by(5) {
            let mut scenes = walk(steps);
            let before = scenes.revision;
            scenes.send(cut).unwrap();
            scenes.restore(before, full);
            assert_eq!(scenes.tallies()[1..], [0, 0]);
        }
    }
}

// Ca kề của B3: bôi xóa qua ranh giới, lưu, xóa nốt phần còn lại, lưu, rồi hoàn tác cả hai một lượt.
#[test]
fn undoing_a_cut_and_a_deletion_together_restores_both_scenes() {
    let full: Paragraphs<'_> = &[
        ("c", "1(Tư sông. gió bến bà Đò)1"),
        ("d", "2(Tư Tư gió chợ)2"),
        ("z", "Hết."),
    ];
    for cut in cuts(&unmark(full).0, 0, 1) {
        let mut scenes = Scenes::new(full);
        scenes.send(cut).unwrap();
        move_to(&mut scenes, &[("z", "Hết.")]);
        move_to(&mut scenes, full);
        assert_eq!(scenes.tallies()[1..], [0, 0]);
    }
}

// Quyết định TL vòng 3 #1462, giới hạn của luật: chữ giống một lần gắn trước mà cảnh còn chữ ở đoạn khác thì không co lại.
// Trong Chương có đoạn khác cùng nguyên văn thì theo ID đoạn (P-G63 ca 1c; trước đó luật không dùng được ở ca này).
#[test]
fn a_verbatim_paragraph_is_not_enough_on_its_own() {
    walk(&[
        &[("a", "1(Một.)1")],
        &[("a", "1(Một. Hai.)1")],
        &[("a", "1(Một."), ("b", "Hai.)1")],
    ]);
    // Hai đoạn của cảnh trở lại mà đảo thứ tự.
    walk(&[
        &[("a", "1(Một."), ("b", "Hai.)1")],
        &[("a", "1(Một.Hai.)1")],
        &[("b", "Hai."), ("a", "1(Một.)1")],
    ]);
    let twin = ("w", "Bay nắng về ngồi.");
    let mut scenes = Scenes::new(&[
        ("c", "1(Bến chờ về sông.)1"),
        ("e", "2(Bay nắng về ngồi.)2"),
        twin,
    ]);
    scenes.save(&[("c", "Bến ngồi."), twin]);
    scenes.save(&[("c", "Bến chờ về sông."), ("e", "Bay nắng về ngồi."), twin]);
    scenes.assert_shown(&[
        ("c", "1(Bến chờ về sông.)1"),
        ("e", "2(Bay nắng về ngồi.)2"),
        twin,
    ]);
}
