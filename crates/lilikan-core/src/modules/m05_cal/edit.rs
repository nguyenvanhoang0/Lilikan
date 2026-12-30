//! Kiểm toàn bộ lịch ứng viên trước khi ghi bất kỳ thay đổi nào.
use super::marks::calendar_in_use;
use super::*;
pub(super) const SCALE: i128 = 1_000_000;
pub(super) fn units(n: f64) -> i128 {
    (n * SCALE as f64).round() as i128
}
pub(super) fn validate(data: &Template, anchor: f64) -> Result<()> {
    if !anchor.is_finite() || anchor.abs() > 1e10 {
        return Err(invalid("anchor.t", "out_of_range"));
    }
    for (id, l) in &data.levels {
        match &l.spec {
            Spec::Even { n, .. } => {
                let field = format!("levels.{id}.n");
                if !n.is_finite() || *n <= 0. || *n > 1e6 {
                    return Err(invalid(&field, "out_of_range"));
                }
                if (*n * 1e6 - units(*n) as f64).abs() > 0.001 {
                    return Err(invalid(&field, "precision"));
                }
                if units(*n) == 0 {
                    return Err(invalid(&field, "out_of_range"));
                }
            }
            Spec::Sub { divide, .. } if !(1..=1_000_000).contains(divide) => {
                return Err(invalid(&format!("levels.{id}.divide"), "out_of_range"));
            }
            _ => (),
        }
    }
    for (id, l) in &data.levels {
        if let Spec::Table {
            lengths,
            remainder,
            within,
            ..
        } = &l.spec
        {
            let field = format!("levels.{id}.lengths");
            let bad = || invalid(&field, "out_of_range");
            if lengths.is_empty()
                || remainder.is_some_and(|i| i >= lengths.len())
                || lengths.iter().filter(|v| *v == "*").count() > 1
            {
                return Err(bad());
            }
            let mut total = 0_i128;
            for v in lengths {
                if v != "*" {
                    total += i128::from(
                        v.as_i64()
                            .filter(|x| (1..=1_000_000_000).contains(x))
                            .ok_or_else(bad)?,
                    );
                }
            }
            let Some(Spec::Even { n, leap, .. }) = data.levels.get(within).map(|l| &l.spec) else {
                return Err(bad());
            };
            // Cả ba chu kỳ 4, 100, 400 đều chia hết một triệu.
            let mean = units(*n)
                + leap
                    .iter()
                    .map(|[m, _, c]| i128::from(*c) * SCALE / i128::from(*m))
                    .sum::<i128>();
            if total * SCALE > mean {
                return Err(invalid(&field, "exceeds_parent"));
            }
        }
    }
    Ok(())
}
/// Ghi một lượt sửa hợp lệ, không phát sự kiện nếu dữ liệu giữ nguyên. Sai bậc hoặc số trả
/// input.invalid, lịch ở Lưu trữ trả notfound.archived. Tên cắt khoảng trắng hai đầu, trống trả
/// input.invalid, required.
pub fn edit_basic(t: &Transaction, id: Uuid, edit: BasicEdit, now: UtcMs) -> Result<()> {
    let mut c = load_calendar(t, id)?;
    calendar_in_use(t, c.scope, id)?;
    let key = match edit {
        BasicEdit::Rename(name) => {
            let name = required_name(name)?;
            if name == c.name {
                return Ok(());
            }
            t.execute(
                "UPDATE cal_calendars SET name=? WHERE calendar_id=?",
                params![name, id.as_bytes()],
            )?;
            None
        }
        BasicEdit::SetAnchor(anchor) => {
            if anchor == c.anchor {
                return Ok(());
            }
            validate(&c.data, anchor)?;
            t.execute(
                "UPDATE cal_calendars SET anchor=? WHERE calendar_id=?",
                params![json!({"t":anchor}).to_string(), id.as_bytes()],
            )?;
            None
        }
        BasicEdit::RenameLevel(k, _)
        | BasicEdit::SetEvenN(k, _)
        | BasicEdit::SetTable(k, ..)
        | BasicEdit::SetLeap(k, _) => Some(k),
    };
    if let Some(k) = key {
        let bad = || invalid("level_id", "unknown_level");
        let l = c.data.levels.get_mut(k).ok_or_else(bad)?;
        let before = (l.name.clone(), spec_json(&l.spec)?);
        match (edit, &mut l.spec) {
            (BasicEdit::RenameLevel(_, name), _) => l.name = required_name(name)?.into(),
            (BasicEdit::SetEvenN(_, v), Spec::Even { n, .. }) => *n = v,
            (BasicEdit::SetLeap(_, v), Spec::Even { leap, .. }) => {
                *leap = match v {
                    Leap::None => vec![],
                    Leap::Four => vec![[4, 0, 1]],
                    Leap::Gregorian => vec![[4, 0, 1], [100, 0, -1], [400, 0, 1]],
                }
            }
            (
                BasicEdit::SetTable(_, v, r),
                Spec::Table {
                    lengths, remainder, ..
                },
            ) => {
                *lengths = v;
                *remainder = r;
            }
            _ => return Err(bad()),
        }
        validate(&c.data, c.anchor)?;
        let l = &c.data.levels[k];
        let after = (l.name.clone(), spec_json(&l.spec)?);
        if before == after {
            return Ok(());
        }
        t.execute(
            "UPDATE cal_levels SET name=?,spec=? WHERE calendar_id=? AND level_id=?",
            params![after.0, after.1, id.as_bytes(), k],
        )?;
    }
    event(t, c.scope, id, now)
}
/// Thay các phần thuộc mẫu, giữ nguyên neo, vùng và giờ đã ghi. Mẫu sai trả input.invalid, lịch
/// ở Lưu trữ trả notfound.archived.
pub fn rebuild_from_template(t: &Transaction, id: Uuid, code: &str, now: UtcMs) -> Result<()> {
    let c = load_calendar(t, id)?;
    calendar_in_use(t, c.scope, id)?;
    let mut data = template(code)?;
    validate(&data, c.anchor)?;
    data.names.sort_by(|a, b| a.id.cmp(&b.id));
    if c.code == code && c.data == data {
        return Ok(());
    }
    replace_parts(t, id, code, &data)?;
    event(t, c.scope, id, now)
}
/// Đặt lại mẫu, bậc và tên gọi chụp trước khi dựng lại từ mẫu `built`, giữ tên lịch và neo hiện
/// tại. Đã đúng bản chụp thì không ghi. Lịch không còn đúng bằng mẫu `built` trả `conflict.state`,
/// bản chụp sai trả `input.invalid`, lịch ở Lưu trữ trả `notfound.archived`.
pub(super) fn undo_rebuild(
    t: &Transaction,
    id: Uuid,
    built: &str,
    code: &str,
    mut previous: Template,
    now: UtcMs,
) -> Result<()> {
    let c = load_calendar(t, id)?;
    calendar_in_use(t, c.scope, id)?;
    previous.names.sort_by(|a, b| a.id.cmp(&b.id));
    if c.code == code && c.data == previous {
        return Ok(());
    }
    let mut rebuilt = template(built)?;
    rebuilt.names.sort_by(|a, b| a.id.cmp(&b.id));
    if c.code != built || c.data != rebuilt {
        return Err(AppError::new("conflict.state").with_detail(id.to_string()));
    }
    template(code)?;
    check_links(&previous)?;
    validate(&previous, c.anchor)?;
    replace_parts(t, id, code, &previous)?;
    event(t, c.scope, id, now)
}
/// Bản chụp từ ngoài vào chưa qua khóa ngoại của kho, nên kiểm bậc được trỏ tới trước khi ghi.
fn check_links(data: &Template) -> Result<()> {
    let known = |id: &String| data.levels.contains_key(id);
    let links = |l: &Level| {
        l.parent.iter().all(known)
            && match &l.spec {
                Spec::One { .. } | Spec::Sub { .. } => true,
                Spec::Even { from, .. } => known(from),
                Spec::Table { from, within, .. } => known(from) && known(within),
            }
    };
    if !data.rate.is_finite()
        || data.rate <= 0.
        || !data.levels.values().all(links)
        || !data.names.iter().all(|n| known(&n.level))
    {
        return Err(invalid("previous", "invalid"));
    }
    Ok(())
}
fn replace_parts(t: &Transaction, id: Uuid, code: &str, data: &Template) -> Result<()> {
    t.execute(
        "DELETE FROM cal_namings WHERE calendar_id=?",
        [id.as_bytes()],
    )?;
    t.execute(
        "DELETE FROM cal_levels WHERE calendar_id=?",
        [id.as_bytes()],
    )?;
    t.execute("UPDATE cal_calendars SET template_code=?,world_min_per_unit=?,display=? WHERE calendar_id=?",params![code,data.rate,data.display.to_string(),id.as_bytes()])?;
    insert_parts(t, id, data)
}
