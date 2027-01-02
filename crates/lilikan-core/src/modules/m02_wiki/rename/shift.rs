//! Chỗ mới của neo M2 sau khi thay chữ. Vùng thay đã biết nên tính thẳng, không dò chữ trích.

use rusqlite::Transaction;
use uuid::Uuid;

use super::super::OWNER_PART;
use crate::{
    common::error::AppError,
    foundation::n3_editor::{
        DocTarget,
        anchor::Boundary,
        prose::{Prose, TextEdit},
    },
};

/// Mọi neo của M2 trong Doc mà vùng hoặc chữ đổi vì `edits`, kèm vùng mới: tên vừa thay, tên khác cùng
/// đoạn, và nguồn trích có tên đó ở trong. Neo đã mất, hoặc đang gắn theo chữ của phiên bản khác, để
/// nguyên cho lượt lưu sau xét.
pub(super) fn own_anchors(
    tx: &Transaction<'_>,
    target: DocTarget,
    prose: &Prose,
    edits: &[TextEdit],
) -> Result<Vec<(Uuid, Boundary, Boundary)>, AppError> {
    let ids = tx
        .prepare_cached(
            "SELECT anchor_id FROM text_anchors
             WHERE doc_id = ?1 AND context_id = ?2 AND owner_part = ?3 ORDER BY anchor_id",
        )?
        .query_map(
            rusqlite::params![
                target.doc_id.to_bytes(),
                target.context_id.to_bytes(),
                OWNER_PART
            ],
            |row| row.get(0).map(Uuid::from_bytes),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let mut moves = Vec::new();
    for id in ids {
        let Some((start, end)) = super::places::standing(tx, id, prose)? else {
            continue;
        };
        let moved = (
            shifted(&start, edits, Side::Start),
            shifted(&end, edits, Side::End),
        );
        if moved != (start.clone(), end.clone()) || touches(&start, &end, edits) {
            moves.push((id, moved.0, moved.1));
        }
    }
    Ok(moves)
}

/// Chữ bên trong vùng có đổi. Vùng qua nhiều đoạn thì coi là có, kẻo chữ trích của neo lệch với bài.
fn touches(start: &Boundary, end: &Boundary, edits: &[TextEdit]) -> bool {
    start.paragraph_id != end.paragraph_id
        || edits.iter().any(|edit| {
            edit.paragraph_id == start.paragraph_id
                && edit.start < end.offset
                && start.offset < edit.end
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Start,
    End,
}

/// Biên nằm giữa chữ bị thay thì ra mép của chữ mới, để vùng vẫn chứa trọn tên.
fn shifted(at: &Boundary, edits: &[TextEdit], side: Side) -> Boundary {
    let mut offset = at.offset;
    for edit in edits
        .iter()
        .filter(|edit| edit.paragraph_id == at.paragraph_id)
    {
        let length = edit.text.chars().count() as i64;
        if edit.end <= at.offset {
            offset += length - (edit.end - edit.start);
        } else if edit.start < at.offset {
            offset += match side {
                Side::Start => edit.start - at.offset,
                Side::End => edit.start + length - at.offset,
            };
        }
    }
    Boundary {
        paragraph_id: at.paragraph_id.clone(),
        offset,
    }
}
