//! Đọc một trường của nhiều hồ sơ trên một khoảng của mạch kể (phiếu P-G79), cho lưới của P-E43.
use super::reader::{Positions, Track};
use super::*;
use crate::contracts::ID_BATCH_SIZE;

/// Phần lưới cần đọc.
#[derive(Clone, Copy, Debug)]
pub struct GridRequest<'a> {
    pub context_id: ContextId,
    /// Hồ sơ hiện hành của Truyện, sau chuyển hướng. Bên gọi đã kiểm; hàm không tự tìm ID thiếu.
    pub profile_ids: &'a [Uuid],
    pub attribute_code: &'a str,
    /// Chương đầu và Chương cuối, tính trọn cả hai.
    pub from: ChapterId,
    pub to: ChapterId,
}

/// Kết quả theo đơn vị kể, không theo Chương: tra tại một Chương là tính tới hết Chương, nên giá trị ở
/// các cảnh đầu chỉ thấy được ở đây.
#[derive(Debug, PartialEq)]
pub struct Grid {
    /// Các đơn vị kể của khoảng, cho biết đơn vị nào thuộc Chương nào.
    pub units: Vec<NarrativeUnit>,
    /// Theo thứ tự hồ sơ được hỏi.
    pub rows: Vec<GridRow>,
}

/// Một hồ sơ. Các băng liền nhau và phủ hết khoảng.
#[derive(Debug, PartialEq)]
pub struct GridRow {
    pub profile_id: Uuid,
    pub bands: Vec<GridBand>,
}

/// Đoạn đơn vị kề nhau, tính cả hai đầu, mà [`Facts::read_at`] ở cảnh nào cũng trả đúng `reading`.
#[derive(Debug, PartialEq)]
pub struct GridBand {
    pub from: u64,
    pub to: u64,
    pub reading: Reading,
}

/// Số câu SQL không theo số ô: dữ kiện và cờ «nhiều điều» mỗi thứ một câu, giá trị chung một câu cho mỗi
/// 500 hồ sơ. Lỗi phạm vi và tính năng như [`Facts::read_at`]; Chương đầu đứng sau Chương cuối trả
/// `input.invalid`.
pub fn read_grid<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    request: GridRequest,
) -> Result<Grid, AppError> {
    let GridRequest {
        context_id,
        profile_ids,
        attribute_code,
        ..
    } = request;
    let story = readable_story(tx, context_id, Some(attribute_code))?;
    let (mut units, kept) = narrative_line(tx, timeline, context_id)?;
    let positions = Positions::new(&units);
    let first = positions.first(Bound::Chapter(request.from));
    let first = first.ok_or_else(missing)?;
    let last = positions.last(Bound::Chapter(request.to));
    let last = last.ok_or_else(missing)?;
    if first > last {
        return Err(invalid("to_chapter_id", "invalid"));
    }
    let last_unit = units.last().map(|unit| unit.index.get());
    units.retain(|unit| (first..=last).contains(&unit.index.get()));

    let scope = Uuid::from_bytes(story);
    let many = !many_codes(tx, wiki, scope, [attribute_code])?.is_empty();
    let mut bases = HashMap::new();
    for batch in profile_ids.chunks(*ID_BATCH_SIZE.end()) {
        let found = wiki.base_values(
            tx,
            BaseValuesRequest {
                profile_ids: batch.to_vec(),
                codes: vec![attribute_code.into()],
            },
        )?;
        bases.extend(found.into_iter().map(|base| (base.profile_id, base.value)));
    }
    let mut facts = HashMap::<_, Vec<_>>::new();
    for fact in Fact::load_readable(tx, context_id, profile_ids, attribute_code)? {
        facts.entry(fact.subject).or_default().push(fact);
    }
    let rows = profile_ids.iter().map(|&profile_id| {
        let facts = facts.remove(&profile_id).unwrap_or_default();
        let base = bases.get(&profile_id).cloned();
        let track = Track::new(facts, &positions, &kept, last_unit, many, base);
        GridRow {
            profile_id,
            bands: track.bands(first, last),
        }
    });
    Ok(Grid {
        rows: rows.collect(),
        units,
    })
}
