//! Bài viết của mục qua gộp và hoàn tác. Chỉ đổi mục trỏ tới Doc, không sửa nội dung Doc.

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    super::{
        edit,
        section::{ProfileSection, place, read_sections},
    },
    MovedLinks, decode, state_conflict,
};
use crate::{
    common::{error::AppError, id::DocId},
    foundation::n3_editor::is_empty_body_doc,
};

/// Một bài đã chuyển từ mục của nguồn sang mục của đích.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(in crate::modules::m02_wiki) struct MovedBody {
    pub(in crate::modules::m02_wiki) doc_id: Uuid,
    from_section: String,
    to_section: String,
    /// Bài rỗng của đích phải nhường chỗ. Chỉ nhật ký này còn trỏ tới nó.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::modules::m02_wiki) displaced_doc_id: Option<Uuid>,
    /// Mọi mục đang ẩn ở đích làm khuất bài vốn đang hiện ở nguồn, mục lớn trước.
    #[serde(
        default,
        alias = "hidden_section",
        deserialize_with = "one_or_more",
        skip_serializing_if = "Vec::is_empty"
    )]
    hidden_sections: Vec<String>,
}

/// Nhật ký trước P-K22 chỉ ghi một mục, dưới tên `hidden_section`.
fn one_or_more<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Logged {
        Many(Vec<String>),
        One(String),
    }
    Ok(match Logged::deserialize(from)? {
        Logged::Many(codes) => codes,
        Logged::One(code) => vec![code],
    })
}

/// Một mục đang ẩn ở hồ sơ giữ lại.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeHiddenSection")]
pub struct HiddenSection {
    pub code: String,
    /// Tên mục, trống khi danh mục của phạm vi không có mã này.
    pub name: Option<String>,
}

/// Số bài đang hiện ở nguồn mà sang đích thì khuất, và mọi mục phải hiện lại để thấy chúng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeHiddenBodies")]
pub struct HiddenBodies {
    /// Mục lớn trước mục nhỏ.
    pub sections: Vec<HiddenSection>,
    pub count: u32,
}

/// Dựng từ nhật ký để gửi lại cùng lượt vẫn ra cùng các mục.
pub(super) fn hidden_bodies(
    conn: &Connection,
    scope: Uuid,
    destination: Uuid,
    moved: &[MovedBody],
) -> Result<Vec<HiddenBodies>, AppError> {
    let there = read_sections(conn, scope, destination, true)?;
    Ok(group_hidden(
        &there,
        moved.iter().map(|body| body.hidden_sections.clone()),
    ))
}

fn group_hidden(
    there: &[ProfileSection],
    covers: impl Iterator<Item = Vec<String>>,
) -> Vec<HiddenBodies> {
    let mut found: Vec<HiddenBodies> = Vec::new();
    for codes in covers.filter(|codes| !codes.is_empty()) {
        let same = |item: &&mut HiddenBodies| item.sections.iter().map(|s| &s.code).eq(&codes);
        if let Some(item) = found.iter_mut().find(same) {
            item.count += 1;
            continue;
        }
        let sections = codes.into_iter().map(|code| HiddenSection {
            name: find(there, &code).and_then(|section| section.name.clone()),
            code,
        });
        found.push(HiddenBodies {
            sections: sections.collect(),
            count: 1,
        });
    }
    found
}

/// Mọi bài rỗng đã nhường chỗ trong một nhật ký gộp.
pub(in crate::modules::m02_wiki) fn displaced_in(log: &Value) -> Result<Vec<Uuid>, AppError> {
    Ok(displaced(&decode(&log.to_string())?).collect())
}

fn displaced(log: &MovedLinks) -> impl Iterator<Item = Uuid> + '_ {
    log.moved_bodies
        .iter()
        .filter_map(|body| body.displaced_doc_id)
}

/// Bài rỗng còn chờ hoàn tác ở hồ sơ và ở mọi hồ sơ đã gộp vào nó. Không bảng nào khác trỏ tới
/// chúng, nên Lưu trữ và xóa vĩnh viễn hồ sơ phải mang theo.
pub(in crate::modules::m02_wiki) fn displaced_bodies(
    conn: &Connection,
    profile: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let mut logs = conn.prepare(
        "WITH RECURSIVE kept(id) AS (
           SELECT ?1 UNION
           SELECT r.from_profile_id FROM kept JOIN wiki_redirects r ON r.to_profile_id = kept.id
         )
         SELECT m.moved_links FROM wiki_merges m JOIN kept ON m.kept_profile_id = kept.id
         WHERE m.undone_utc_ms IS NULL",
    )?;
    let rows = logs.query_map([profile.as_bytes()], |row| row.get::<_, String>(0))?;
    let mut found = Vec::new();
    for raw in rows {
        found.extend(displaced(&decode(&raw?)?));
    }
    Ok(found)
}

/// Các mục của hồ sơ có bài viết sẽ chuyển khi gộp, kèm bài đó. Bài chưa từng có chữ ở lại.
fn written<'a>(
    conn: &Connection,
    sections: &'a [ProfileSection],
) -> Result<Vec<(&'a ProfileSection, DocId)>, AppError> {
    let mut found = Vec::new();
    for section in sections {
        if let Some(doc) = section.body_doc_id
            && !is_empty_body_doc(conn, doc)?
        {
            found.push((section, doc));
        }
    }
    Ok(found)
}

/// Mục ở đích nhận thẳng được bài: chưa có bài, hoặc chỉ có bài rỗng sẽ nhường chỗ.
fn takes_body(conn: &Connection, target: &ProfileSection) -> Result<bool, AppError> {
    match target.body_doc_id {
        Some(old) => is_empty_body_doc(conn, old),
        None => Ok(true),
    }
}

/// Mọi mục đang ẩn ở đích sẽ làm khuất bài đang hiện ở `section` của nguồn. Đọc trên các mục của đích
/// trước khi bài chuyển, để xem trước và lượt gộp nói cùng một điều.
fn covering(
    conn: &Connection,
    from: &[ProfileSection],
    there: &[ProfileSection],
    section: &ProfileSection,
) -> Result<Vec<String>, AppError> {
    if hidden_by(from, section).is_some() {
        return Ok(Vec::new());
    }
    let (target, parent) = match find(there, &section.code) {
        Some(target) => (Some(target), target.parent_code.as_deref()),
        None => (None, section.parent_code.as_deref()),
    };
    let parent = parent.and_then(|code| find(there, code));
    // Mục nhỏ thêm mới lấy cờ của nguồn, nên chỉ mục lớn chứa nó mới làm khuất được.
    let landing = match target {
        Some(target) if target.parent_code.is_none() || takes_body(conn, target)? => Some(target),
        _ => None,
    };
    Ok(parent
        .into_iter()
        .chain(landing)
        .filter(|item| item.hidden)
        .map(|item| item.code.clone())
        .collect())
}

/// Số bài sẽ chuyển, và các bài trong đó đang hiện mà sang đích thì khuất.
pub(super) fn covered_bodies(
    conn: &Connection,
    scope: Uuid,
    source: Uuid,
    destination: Uuid,
) -> Result<(u32, Vec<HiddenBodies>), AppError> {
    let from = read_sections(conn, scope, source, true)?;
    let there = read_sections(conn, scope, destination, true)?;
    let (mut bodies, mut covers) = (0, Vec::new());
    for (section, _) in written(conn, &from)? {
        bodies += 1;
        covers.push(covering(conn, &from, &there, section)?);
    }
    Ok((bodies, group_hidden(&there, covers.into_iter())))
}

/// Hai hồ sơ của một lượt gộp, cùng phạm vi.
pub(super) struct Pair {
    pub merge_id: Uuid,
    pub scope: Uuid,
    pub source: Uuid,
    pub destination: Uuid,
}

impl Pair {
    /// Chuyển mọi bài có chữ của nguồn sang đích, không nối hai bài và không làm lộ bài đang ẩn.
    /// Trả các bài đã chuyển và các mục đã thêm ở đích, mục lớn trước mục nhỏ của nó.
    pub(super) fn move_bodies(
        &self,
        tx: &Transaction<'_>,
    ) -> Result<(Vec<MovedBody>, Vec<String>), AppError> {
        let from = read_sections(tx, self.scope, self.source, true)?;
        let mut written = written(tx, &from)?;
        // Mục nhỏ có thể nằm dưới mục lớn vừa được thêm.
        written.sort_by_key(|(section, _)| section.parent_code.is_some());

        let mut moved = Vec::with_capacity(written.len());
        let mut added = Vec::new();
        for (section, doc) in written {
            let hidden = hidden_by(&from, section).is_some();
            let there = read_sections(tx, self.scope, self.destination, true)?;
            let hidden_sections = covering(tx, &from, &there, section)?;
            let mut displaced_doc_id = None;
            let to_section = match find(&there, &section.code) {
                None => {
                    self.add_section(tx, &from, &there, section, &mut added)?;
                    section.code.clone()
                }
                Some(target) => {
                    if takes_body(tx, target)? && (target.hidden || !hidden) {
                        displaced_doc_id = target.body_doc_id.map(|old| old.0);
                        target.code.clone()
                    } else {
                        let code = self.add_beside(tx, &there, target, hidden)?;
                        added.push(code.clone());
                        code
                    }
                }
            };
            // `body_doc_id` là duy nhất, nên nguồn phải nhả trước khi đích nhận.
            set_body(tx, self.source, &section.code, None)?;
            set_body(tx, self.destination, &to_section, Some(doc.0))?;
            moved.push(MovedBody {
                doc_id: doc.0,
                from_section: section.code.clone(),
                to_section,
                displaced_doc_id,
                hidden_sections,
            });
        }
        Ok((moved, added))
    }

    /// Bảo đảm đích có mục `code` của nguồn để nhận trường. Nguồn có giá trị ở mục chưa thêm vào trang
    /// thì đích cũng vậy.
    pub(super) fn ensure_section(
        &self,
        tx: &Transaction<'_>,
        from: &[ProfileSection],
        code: &str,
        added: &mut Vec<String>,
    ) -> Result<(), AppError> {
        let there = read_sections(tx, self.scope, self.destination, true)?;
        match find(from, code) {
            Some(section) if find(&there, code).is_none() => {
                self.add_section(tx, from, &there, section, added)
            }
            _ => Ok(()),
        }
    }

    /// Thêm mục của nguồn, kèm mục lớn chứa nó nếu đích chưa có.
    fn add_section(
        &self,
        tx: &Transaction<'_>,
        from: &[ProfileSection],
        there: &[ProfileSection],
        section: &ProfileSection,
        added: &mut Vec<String>,
    ) -> Result<(), AppError> {
        if let Some(parent) = section.parent_code.as_deref()
            && find(there, parent).is_none()
        {
            let root =
                find(from, parent).ok_or_else(|| state_conflict("Wiki section has no parent"))?;
            self.add_same(tx, there, root, root.hidden)?;
            added.push(root.code.clone());
        }
        self.add_same(tx, there, section, hidden_by(from, section).is_some())?;
        added.push(section.code.clone());
        Ok(())
    }

    /// Thêm mục của nguồn vào cuối ở đích, giữ mã. Tên mục nhỏ trùng thì thêm số.
    fn add_same(
        &self,
        tx: &Transaction<'_>,
        there: &[ProfileSection],
        section: &ProfileSection,
        hidden: bool,
    ) -> Result<(), AppError> {
        let parent = section.parent_code.as_deref();
        tx.execute(
            "INSERT INTO wiki_sections (profile_id, section_code, name, parent_section_code,
                                        position, collapsed, hidden)
             SELECT ?1, section_code, name, parent_section_code, 0, collapsed, ?4
             FROM wiki_sections WHERE profile_id = ?2 AND section_code = ?3",
            params![
                self.destination.as_bytes(),
                self.source.as_bytes(),
                section.code,
                hidden
            ],
        )?;
        if let (Some(parent), Some(name)) = (parent, section.name.as_deref()) {
            tx.execute(
                "UPDATE wiki_sections SET name = ?3 WHERE profile_id = ?1 AND section_code = ?2",
                params![
                    self.destination.as_bytes(),
                    section.code,
                    free_name(there, parent, name)
                ],
            )?;
        }
        place(tx, self.destination, parent, &section.code, None, false)?;
        Ok(())
    }

    /// Mục riêng cho bài của nguồn: ở trong nếu mục trùng là mục lớn, ngay sau nếu là mục nhỏ,
    /// vì Wiki chỉ có hai cấp mục.
    fn add_beside(
        &self,
        tx: &Transaction<'_>,
        there: &[ProfileSection],
        target: &ProfileSection,
        hidden: bool,
    ) -> Result<String, AppError> {
        let title: String = tx.query_row(
            "SELECT title FROM wiki_profiles WHERE profile_id = ?1",
            [self.source.as_bytes()],
            |row| row.get(0),
        )?;
        let (parent, position) = match target.parent_code.as_deref() {
            None => (target.code.as_str(), None),
            Some(parent) => {
                let after = there
                    .iter()
                    .filter(|item| item.parent_code.as_deref() == Some(parent))
                    .take_while(|item| item.code != target.code)
                    .count()
                    + 1;
                (
                    parent,
                    Some(i64::try_from(after).map_err(|_| AppError::new("internal.bug"))?),
                )
            }
        };
        let name = free_name(there, parent, format!("Từ hồ sơ {title}").trim());
        // Mã theo lượt gộp để chạy lại cùng lượt ra cùng mục.
        let code = edit::code(Uuid::new_v5(&self.merge_id, target.code.as_bytes()));
        tx.execute(
            "INSERT INTO wiki_sections (profile_id, section_code, name, parent_section_code,
                                        position, hidden)
             VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![self.destination.as_bytes(), code, name, parent, hidden],
        )?;
        place(tx, self.destination, Some(parent), &code, position, false)?;
        Ok(code)
    }

    /// Trả từng bài về mục cũ, kể cả bài đã sửa sau khi gộp, rồi gỡ các mục đã thêm mà không có
    /// gì mới. Bài không còn ở chỗ đã chuyển tới thì trả `conflict.state`.
    pub(super) fn return_bodies(
        &self,
        tx: &Transaction<'_>,
        moved: &[MovedBody],
        added: &[String],
    ) -> Result<(), AppError> {
        for body in moved.iter().rev() {
            let released = tx.execute(
                "UPDATE wiki_sections SET body_doc_id = NULL
                 WHERE profile_id = ?1 AND section_code = ?2 AND body_doc_id = ?3",
                params![
                    self.destination.as_bytes(),
                    body.to_section,
                    body.doc_id.as_bytes()
                ],
            )?;
            // Bài có thể chỉ nằm ở bản sao của đích sau một lượt nhập gói. Trỏ nguồn tới Doc không
            // còn trong kho là hỏng khóa ngoại, nên phải biết đích đã nhả rồi mới ghi.
            if released != 1 {
                return Err(moved_elsewhere());
            }
            let returned = tx.execute(
                "UPDATE wiki_sections SET body_doc_id = ?3
                 WHERE profile_id = ?1 AND section_code = ?2 AND body_doc_id IS NULL",
                params![
                    self.source.as_bytes(),
                    body.from_section,
                    body.doc_id.as_bytes()
                ],
            )?;
            if returned != 1 {
                return Err(moved_elsewhere());
            }
            if let Some(old) = body.displaced_doc_id {
                set_body(tx, self.destination, &body.to_section, Some(old))?;
            }
        }
        // Mục lớn được thêm trước mục nhỏ của nó, nên gỡ ngược để mục lớn kịp trống.
        for code in added.iter().rev() {
            self.remove_unused(tx, code)?;
        }
        Ok(())
    }

    fn remove_unused(&self, tx: &Transaction<'_>, code: &str) -> Result<(), AppError> {
        let sections = read_sections(tx, self.scope, self.destination, true)?;
        let Some(section) = find(&sections, code) else {
            return Ok(());
        };
        let has_fields = tx
            .prepare("SELECT 1 FROM wiki_attributes WHERE profile_id = ?1 AND section_code = ?2")?
            .exists(params![self.destination.as_bytes(), code])?;
        let has_children = sections
            .iter()
            .any(|item| item.parent_code.as_deref() == Some(code));
        if has_fields || has_children || section.body_doc_id.is_some() {
            return Ok(());
        }
        let parent = section.parent_code.as_deref();
        place(tx, self.destination, parent, code, None, true)?;
        tx.execute(
            "DELETE FROM wiki_sections WHERE profile_id = ?1 AND section_code = ?2",
            params![self.destination.as_bytes(), code],
        )?;
        Ok(())
    }
}

fn moved_elsewhere() -> AppError {
    state_conflict("Moved Wiki body changed place after merge")
}

fn find<'a>(sections: &'a [ProfileSection], code: &str) -> Option<&'a ProfileSection> {
    sections.iter().find(|item| item.code == code)
}

/// Mục làm khuất `section`: mục lớn chứa nó nếu đang ẩn, không thì chính nó.
fn hidden_by<'a>(sections: &'a [ProfileSection], section: &'a ProfileSection) -> Option<&'a str> {
    section
        .parent_code
        .as_deref()
        .and_then(|parent| find(sections, parent))
        .into_iter()
        .chain([section])
        .find(|item| item.hidden)
        .map(|item| item.code.as_str())
}

fn free_name(there: &[ProfileSection], parent: &str, name: &str) -> String {
    let taken: Vec<String> = there
        .iter()
        .filter(|item| item.parent_code.as_deref() == Some(parent))
        .filter_map(|item| edit::key(item.name.as_deref()?).ok())
        .collect();
    let mut candidate = name.to_owned();
    let mut number = 2;
    while edit::key(&candidate).is_ok_and(|key| taken.contains(&key)) {
        candidate = format!("{name} ({number})");
        number += 1;
    }
    candidate
}

fn set_body(
    tx: &Transaction<'_>,
    profile: Uuid,
    code: &str,
    doc: Option<Uuid>,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE wiki_sections SET body_doc_id = ?3 WHERE profile_id = ?1 AND section_code = ?2",
        params![
            profile.as_bytes(),
            code,
            doc.map(|doc| DocId(doc).to_bytes())
        ],
    )?;
    Ok(())
}
