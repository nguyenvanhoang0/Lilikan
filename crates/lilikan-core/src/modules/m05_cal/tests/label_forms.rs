//! Nhãn tới bậc đã biết, năm, tên bậc và dạng ngắn (phiếu P-G10).
use super::*;
use crate::{
    common::core_text::TextLanguage,
    contracts::calendar::v1::LabelStyle::{self, Full, Short},
    modules::m05_cal::{
        commands::{CalConvertItem, CalConvertReq, CalConverted, cal_convert},
        label::{LabelForm, year_before_anchor},
    },
};

fn at(levels: &[(&str, i128)]) -> Position {
    levels.iter().map(|&(id, v)| (id.into(), v)).collect()
}
fn minute(c: &Calendar, levels: &[(&str, i128)]) -> f64 {
    to_world_min(c, &at(levels)).unwrap()
}
fn show(c: &Calendar, w: f64, form: LabelForm) -> String {
    c.label(w, &form).unwrap().0
}
fn full(c: &Calendar, w: f64) -> String {
    show(c, w, LabelForm::default())
}
/// Nhãn tới bậc `level`.
fn upto(c: &Calendar, w: f64, level: &str, style: LabelStyle) -> String {
    let form = LabelForm::new(Some(level.into()), None, Some(style)).unwrap();
    show(c, w, form)
}
/// Nhãn của mốc dài `length` phút.
fn long(c: &Calendar, w: f64, length: f64) -> String {
    show(c, w, LabelForm::new(None, Some(length), None).unwrap())
}
/// Ghi `levels` rồi đọc lại bằng chính độ dài lõi tính, như màn làm.
fn reread(c: &Calendar, levels: &[(&str, i128)]) -> String {
    let w = minute(c, levels);
    let length = c.entered_length(&at(levels), w).unwrap();
    show(c, w, LabelForm::new(None, length, None).unwrap())
}
fn edited(code: &str, edits: &[BasicEdit<'_>]) -> Calendar {
    let mut out = None;
    run(true, |t, s| {
        let id = add(t, s, code);
        for edit in edits {
            edit_basic(t, id, copy(edit), 4).unwrap();
        }
        out = Some(load_calendar(t, id).unwrap());
    });
    out.unwrap()
}
fn copy<'a>(edit: &BasicEdit<'a>) -> BasicEdit<'a> {
    match edit {
        BasicEdit::RenameLevel(id, name) => BasicEdit::RenameLevel(id, name),
        BasicEdit::SetEvenN(id, n) => BasicEdit::SetEvenN(id, *n),
        BasicEdit::SetAnchor(anchor) => BasicEdit::SetAnchor(*anchor),
        BasicEdit::SetTable(id, v, r) => BasicEdit::SetTable(id, v.clone(), *r),
        _ => panic!("edit not used here"),
    }
}

// P-G10, ca 1: Gregory chỉ năm, tới tháng, tới ngày, tới giờ.
#[test]
fn gregorian_stops_at_the_known_level() {
    let c = model("greg");
    let year = [("nam", 812)];
    let month = [("nam", 812), ("thang", 3)];
    let day = [("nam", 812), ("thang", 3), ("ngay", 9)];
    assert_eq!(reread(&c, &year), "năm 812");
    assert_eq!(reread(&c, &month), "tháng 3 năm 812");
    assert_eq!(reread(&c, &day), "Thứ Sáu, 09/03/0812");
    let w = minute(&c, &day);
    assert_eq!(upto(&c, w, "nam", Full), "năm 812");
    assert_eq!(upto(&c, w, "thang", Full), "tháng 3 năm 812");
    assert_eq!(upto(&c, w, "ngay", Full), "Thứ Sáu, 09/03/0812");
    let hour = w + 240.;
    assert_eq!(upto(&c, hour, "gio", Full), "Thứ Sáu, 09/03/0812 · 4 giờ");
    // Tới phút, tới giây thì như nay.
    assert_eq!(upto(&c, hour, "phut", Full), "Thứ Sáu, 09/03/0812 · 04:00");
    assert_eq!(upto(&c, hour, "giay", Full), full(&c, hour));
}

// P-G10, ca 1 và bất biến 1: năm nào, tháng nào ghi vào cũng đọc lại đúng bậc đó, kể cả tháng 28
// ngày, năm nhuận và neo lẻ.
#[test]
fn every_entered_level_reads_back_as_itself() {
    for code in ["greg", "amduong"] {
        for anchor in [0., 0.1 + 0.2, -123_456.789] {
            let c = edited(code, &[BasicEdit::SetAnchor(anchor)]);
            for year in [-299, 0, 1, 3, 4, 100, 812] {
                assert_eq!(
                    reread(&c, &[("nam", year)]),
                    upto(&c, minute(&c, &[("nam", year)]), "nam", Full)
                );
                for month in 1..=12 {
                    let entered = [("nam", year), ("thang", month)];
                    let w = minute(&c, &entered);
                    assert_eq!(reread(&c, &entered), upto(&c, w, "thang", Full));
                    let entered = [("nam", year), ("thang", month), ("ngay", 28)];
                    let w = minute(&c, &entered);
                    assert_eq!(reread(&c, &entered), upto(&c, w, "ngay", Full));
                }
            }
        }
    }
}

// P-G10, ca 2, 2b: lịch chỉ đếm ngày và lịch có mùa, tuần.
#[test]
fn day_counting_calendars_stop_at_the_known_level() {
    let plain = model("ngay");
    let w = minute(&plain, &[("ngay", 278)]);
    assert_eq!(reread(&plain, &[("ngay", 278)]), "ngày 278");
    assert_eq!(upto(&plain, w + 280., "ngay", Full), "ngày 278");
    assert_eq!(upto(&plain, w + 280., "gio", Full), "ngày 278 · 4 giờ");
    assert_eq!(upto(&plain, w + 280., "gio", Short), "ngày 278 · 4 giờ");

    let c = model("chuky");
    let w = minute(&c, &[("ngay", 278)]) + 280.;
    let seasons = "ngày 278 · Mùa Lặng · tuần 40";
    assert_eq!(upto(&c, w, "ngay", Full), seasons);
    assert_eq!(upto(&c, w, "gio", Full), format!("{seasons} · 4 giờ"));
    assert_eq!(upto(&c, w, "ngay", Short), "ngày 278");
    assert_eq!(upto(&c, w, "gio", Short), "ngày 278 · 4 giờ");
    // Mốc dài hơn một ngày: chưa biết ngày nào nên không suy ra mùa, tuần.
    assert_eq!(long(&c, w, 7. * 1440.), "ngày 278");
    // Không gửi gì thì như nay, không có giờ.
    assert_eq!(full(&c, w), seasons);
    assert_eq!(
        show(&c, w, LabelForm::new(None, None, Some(Short)).unwrap()),
        "ngày 278 · 4 giờ"
    );
}

// P-G10, ca 2c, 2d và ranh giới «dài ít nhất bằng»: mốc ghi ở nơi khác xem theo Âm dương.
#[test]
fn a_length_picks_the_smallest_level_that_covers_it() {
    let c = model("amduong");
    // Giữa ngày: độ dài so với cả ngày, không phải phần còn lại của ngày.
    let w = minute(&c, &[("nam", 2), ("thang", 5), ("ngay", 11)]) + 280.;
    let day = upto(&c, w, "ngay", Full);
    assert!(!day.contains(':') && !day.contains("giờ"), "{day}");
    assert_eq!(long(&c, w, 1440.), day);
    assert_eq!(long(&c, w, 1440.5), upto(&c, w, "thang", Full));
    assert_eq!(long(&c, w, 60.), upto(&c, w, "gio", Full));
    assert_eq!(long(&c, w, 61.), day);
    // Tháng Giêng Gregory 31 ngày dài hơn mọi tháng Âm dương.
    assert_eq!(long(&c, w, 31. * 1440.), upto(&c, w, "nam", Full));
    // Từ một phút trở xuống là mốc chính xác.
    assert_eq!(long(&c, w, 1.), full(&c, w));

    let greg = model("greg");
    let entered = [("nam", 812)];
    let start = minute(&greg, &entered);
    let length = greg.entered_length(&at(&entered), start).unwrap();
    let year = show(&c, start, LabelForm::new(None, length, None).unwrap());
    assert_eq!(year, upto(&c, start, "nam", Full));
    assert!(
        year.starts_with("năm ") && !year.contains("tháng"),
        "{year}"
    );
    // Dài hơn mọi bậc thì chỉ hiện bậc lớn nhất.
    assert_eq!(long(&c, start, 1e9), year);

    // Neo lẻ làm độ dài một ngày lệch dưới 1 ms; ngày vẫn là ngày.
    let c = edited("amduong", &[BasicEdit::SetAnchor(0.1 + 0.2)]);
    for d in 0..200 {
        let w = f64::from(d) * 1440. + 700.;
        assert_eq!(long(&c, w, 1440.), upto(&c, w, "ngay", Full));
    }
}

// P-G10, ca 3 và bất biến 2: hai vòng can chi không chung nhãn.
#[test]
fn lunar_labels_carry_the_year_number() {
    let c = model("amduong");
    for (year, day_name) in [(1, "Giáp Thìn"), (61, "Bính Thìn"), (121, "Mậu Thìn")] {
        let w = minute(&c, &[("nam", year), ("thang", 8), ("ngay", 15)]);
        let date = format!("ngày 15 tháng Tám năm {year} (Giáp Tý)");
        assert_eq!(upto(&c, w, "ngay", Full), format!("{date} · {day_name}"));
        assert_eq!(full(&c, w), format!("{date} · {day_name} · 00:00"));
        assert_eq!(
            upto(&c, w, "ngay", Short),
            format!("15 tháng Tám năm {year}")
        );
        assert_eq!(
            upto(&c, w, "thang", Full),
            format!("tháng Tám năm {year} (Giáp Tý)")
        );
        assert_eq!(upto(&c, w, "nam", Short), format!("năm {year}"));
    }
}

// P-G10, ca 4: tên bậc đã đổi đi vào chữ cứng và phần đầu tên của mẫu.
#[test]
fn renamed_levels_reach_every_label() {
    let c = edited(
        "amduong",
        &[
            BasicEdit::RenameLevel("thang", "trăng"),
            BasicEdit::RenameLevel("nam", "Mùa lúa"),
            BasicEdit::RenameLevel("ngay", "rạng"),
            BasicEdit::RenameLevel("gio", "canh"),
        ],
    );
    let w = minute(&c, &[("nam", 1), ("thang", 8), ("ngay", 15), ("gio", 4)]);
    let date = "rạng 15 trăng Tám mùa lúa 1 (Giáp Tý)";
    assert_eq!(
        upto(&c, w, "gio", Full),
        format!("{date} · Giáp Thìn · 4 canh")
    );
    assert_eq!(upto(&c, w, "thang", Short), "trăng Tám mùa lúa 1");
    let leap = minute(&c, &[("nam", 3), ("thang", 5)]);
    assert_eq!(upto(&c, leap, "thang", Short), "trăng Tư nhuận mùa lúa 3");

    let c = edited("greg", &[BasicEdit::RenameLevel("thang", "trăng")]);
    let w = minute(&c, &[("nam", 5), ("thang", 3)]);
    assert_eq!(upto(&c, w, "thang", Full), "trăng 3 năm 5");
    // «Thứ Hai» không bắt đầu bằng tên bậc ngày.
    let c = edited("greg", &[BasicEdit::RenameLevel("ngay", "rạng")]);
    assert_eq!(full(&c, 0.), "Thứ Hai, 01/01/0001 · 00:00");

    // Chữ cứng đứng sau thẻ, và chữ hoa giữ như tên mẫu.
    let c = edited("ngay", &[BasicEdit::RenameLevel("gio", "canh")]);
    assert_eq!(full(&c, 240.), "ngày 1 · 4 canh");
    let c = edited(
        "chuky",
        &[
            BasicEdit::RenameLevel("mua", "vụ"),
            BasicEdit::RenameLevel("tuan", "phiên"),
        ],
    );
    assert_eq!(full(&c, 0.), "ngày 1 · Vụ Khô · phiên 1");
}

// P-G10, ca 4: tên tác giả tự đặt giữ nguyên; lịch không còn mã mẫu giữ mọi tên.
#[test]
fn names_the_author_chose_stay() {
    let mut c = edited("amduong", &[BasicEdit::RenameLevel("thang", "trăng")]);
    let naming = c.data.names.iter_mut().find(|n| n.id == "thangten");
    let list = &mut naming.unwrap().list1;
    list[6] = json!("tháng Cô Hồn");
    // Trùng tên mẫu nhưng ở vị trí khác thì cũng là tên tác giả đặt.
    list[7] = json!("tháng Chạp");
    let month = |c: &Calendar, m| {
        let w = minute(c, &[("nam", 1), ("thang", m)]);
        upto(c, w, "thang", Short)
    };
    assert_eq!(month(&c, 7), "tháng Cô Hồn năm 1");
    assert_eq!(month(&c, 8), "tháng Chạp năm 1");
    assert_eq!(month(&c, 9), "trăng Chín năm 1");

    run(true, |t, s| {
        let id = add(t, s, "amduong");
        edit_basic(t, id, BasicEdit::RenameLevel("thang", "trăng"), 4).unwrap();
        t.execute(
            "UPDATE cal_calendars SET template_code=NULL WHERE calendar_id=?",
            [id.as_bytes()],
        )
        .unwrap();
        let c = load_calendar(t, id).unwrap();
        let w = minute(&c, &[("nam", 1), ("thang", 8), ("ngay", 15)]);
        assert_eq!(upto(&c, w, "ngay", Short), "15 tháng Tám năm 1");
    });
}

// P-G10, ca 5: số tháng nguyên thì không có tháng nhuận, tháng thêm ra ghi số.
#[test]
fn whole_month_counts_have_no_leap_month() {
    for (months, renamed) in [(13., false), (16., false), (16., true)] {
        let mut edits = vec![BasicEdit::SetEvenN("nam", months)];
        if renamed {
            edits.push(BasicEdit::RenameLevel("thang", "trăng"));
        }
        let c = edited("amduong", &edits);
        let word = if renamed { "trăng" } else { "tháng" };
        for year in [1, 3] {
            let names: Vec<_> = (1..=months as i128)
                .map(|m| {
                    let w = minute(&c, &[("nam", year), ("thang", m)]);
                    upto(&c, w, "thang", Short)
                })
                .collect();
            assert_eq!(names[3], format!("{word} Tư năm {year}"));
            assert_eq!(names[4], format!("{word} Năm năm {year}"));
            assert_eq!(names[11], format!("{word} Chạp năm {year}"));
            for (i, name) in names.iter().enumerate().skip(12) {
                assert_eq!(name, &format!("{word} {} năm {year}", i + 1));
            }
        }
    }
}

// P-G10, ca 6: năm nhuận thật như nay (hồi quy, xanh trên mã cũ khi bỏ qua số năm). Số lẻ trên 13
// thì chỉ năm dài hơn thường mới nhuận, và không quay lại «tháng Giêng».
#[test]
fn real_leap_years_keep_their_leap_month() {
    let months = |c: &Calendar, year| -> Vec<_> {
        (1..)
            .map_while(|m| to_world_min(c, &at(&[("nam", year), ("thang", m)])).ok())
            .map(|w| {
                let label = upto(c, w, "thang", Short);
                label.split(" năm ").next().unwrap().to_string()
            })
            .collect()
    };
    let c = model("amduong");
    let (short, leap) = (months(&c, 1), months(&c, 3));
    assert_eq!((short.len(), leap.len()), (12, 13));
    assert!(!short.contains(&"tháng Tư nhuận".into()));
    assert_eq!(leap[3..6], ["tháng Tư", "tháng Tư nhuận", "tháng Năm"]);
    assert_eq!(leap[12], "tháng Chạp");

    let c = edited("amduong", &[BasicEdit::SetEvenN("nam", 13.5)]);
    let (short, leap) = (months(&c, 1), months(&c, 2));
    assert_eq!((short.len(), leap.len()), (13, 14));
    assert_eq!(short[4], "tháng Năm");
    assert_eq!(short[12], "tháng 13");
    assert_eq!(leap[4], "tháng Tư nhuận");
    assert_eq!(leap[12..], ["tháng Chạp", "tháng 13"]);
}

// P-G10, ca 7: năm trước mốc, khứ hồi, và chỉ bậc năm mới đổi.
#[test]
fn years_before_the_anchor_count_backwards() {
    for (year, before) in [(0, 1), (-299, 300)] {
        assert_eq!(year_before_anchor(year), before);
        assert_eq!(year_before_anchor(before), year);
        for code in ["greg", "amduong"] {
            let c = model(code);
            let w = minute(&c, &[("nam", year_before_anchor(before))]);
            let short = upto(&c, w, "nam", Short);
            assert_eq!(short, format!("năm {before} trước mốc"));
            assert_eq!(from_world_min(&c, w).unwrap()["nam"], year);
        }
    }
    let c = model("greg");
    assert_eq!(full(&c, -1.), "Chủ nhật, 31/12/0001 trước mốc · 23:59");
    assert_eq!(upto(&c, -1., "thang", Full), "tháng 12 năm 1 trước mốc");
    assert_eq!(full(&c, 0.), "Thứ Hai, 01/01/0001 · 00:00");
    let c = model("amduong");
    assert_eq!(upto(&c, -1., "nam", Full), "năm 1 trước mốc (Quý Hợi)");
    let c = model("chuky");
    let w = minute(&c, &[("ngay", -1234)]);
    assert_eq!(upto(&c, w, "ngay", Short), "ngày −1.234");
}

// P-G10, ca 8: lịch trong kho mang mẫu nhãn cũ đọc ra nhãn mới, đọc không ghi gì. Chuỗi mẫu cũ viết
// thẳng ở đây để đổi tệp mẫu sau này không làm ca xanh sai.
#[test]
fn stored_calendars_read_new_labels_without_a_write() {
    run(true, |t, s| {
        let id = add(t, s, "amduong");
        let stored = || -> (String, i64) {
            let display = t
                .query_row(
                    "SELECT display FROM cal_calendars WHERE calendar_id=?",
                    [id.as_bytes()],
                    |r| r.get(0),
                )
                .unwrap();
            (display, t.total_changes() as i64)
        };
        let old = "ngày {ngay} {thangten} năm {cannam} · {canchi} · {gio:2}:{phut:2}";
        let before = stored();
        assert_eq!(decode::<Value>(before.0.clone()).unwrap()["day"], old);
        let c = load_calendar(t, id).unwrap();
        assert_eq!(
            full(&c, 2945.),
            "ngày 3 tháng Giêng năm 1 (Giáp Tý) · Bính Dần · 01:05"
        );
        assert_eq!(upto(&c, 2945., "nam", Full), "năm 1 (Giáp Tý)");
        assert_eq!(stored(), before);
    });
}

// P-G10: lịch mang mẫu nhãn riêng vẫn dừng đúng bậc, đủ năm và đúng tên bậc.
#[test]
fn calendars_with_their_own_pattern_still_stop_at_the_level() {
    let mut c = edited("amduong", &[BasicEdit::RenameLevel("thang", "trăng")]);
    c.data.display = json!({"day": "{ngay}/{thang}"});
    let w = minute(&c, &[("nam", 5), ("thang", 2), ("ngay", 3), ("gio", 4)]);
    assert_eq!(full(&c, w), "3/2");
    assert_eq!(upto(&c, w, "nam", Full), "năm 5");
    assert_eq!(upto(&c, w, "ngay", Full), "ngày 3 trăng 2 năm 5");
    assert_eq!(upto(&c, w, "gio", Short), "ngày 3 trăng 2 năm 5 · 4 giờ");
}

// P-G10: gửi cả hai, bậc lạ, bậc không nhập được và độ dài sai đều bị từ chối tại đúng ô.
#[test]
fn wrong_forms_are_refused() {
    let wrong = |error: AppError| {
        let field = error.fields.unwrap().remove(0);
        (error.code.to_string(), field.field, field.reason_key)
    };
    let refused = |field: &str, reason: &str| -> (String, String, String) {
        ("input.invalid".into(), field.into(), reason.into())
    };
    let form = |level: Option<&str>, length| LabelForm::new(level.map(Into::into), length, None);
    assert_eq!(
        wrong(form(Some("nam"), Some(1440.)).err().unwrap()),
        refused("length_min", "invalid")
    );
    for length in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(
            wrong(form(None, Some(length)).err().unwrap()),
            refused("length_min", "out_of_range")
        );
    }
    let c = model("greg");
    for level in ["la", "tuan", ""] {
        let form = form(Some(level), None).unwrap();
        assert_eq!(
            wrong(c.label(0., &form).unwrap_err()),
            refused("min_level", "unknown_level")
        );
    }
}

/// Mục đổi phút `w` ra chữ ngắn tới `level`, cho phép bỏ năm.
fn short_item(w: f64, level: &str) -> CalConvertItem {
    CalConvertItem::FromWorld {
        world_min: json!(w),
        min_level: Some(level.into()),
        length_min: None,
        style: Some(Short),
        omit_same_year: Some(true),
    }
}

// P-G10, ca 2e: bỏ năm so với mục đổi ra chữ được liền trước trong lô.
#[test]
fn a_batch_drops_the_year_only_when_it_repeats() {
    fixture(true, |vault, s| {
        let make = |code: &str| {
            vault
                .write(DbFile::Workspace, |t| Ok(add(t, s, code)))
                .unwrap()
        };
        let convert = |calendar_id, items| {
            let results = cal_convert(
                vault,
                CalConvertReq {
                    calendar_id,
                    items,
                    language_tag: None,
                },
            )
            .unwrap()
            .results;
            let text = |result| match result {
                CalConverted::Position { label, .. } => label,
                CalConverted::World { length_min, .. } => format!("{length_min:?}"),
                CalConverted::Error { field, reason_key } => format!("{field}: {reason_key}"),
            };
            results.into_iter().map(text).collect::<Vec<_>>()
        };
        let lunar = make("amduong");
        let c = vault
            .read(DbFile::Workspace, |t| load_calendar(t, lunar))
            .unwrap();
        let w = |year, month| minute(&c, &[("nam", year), ("thang", month), ("ngay", 15)]);
        let position = |levels: &[(&str, i64)]| CalConvertItem::ToWorld {
            position: levels
                .iter()
                .map(|&(id, v)| (id.into(), json!(v)))
                .collect(),
        };
        let mut both = short_item(w(1, 9), "ngay");
        if let CalConvertItem::FromWorld { length_min, .. } = &mut both {
            *length_min = Some(json!(1440));
        }
        let mut whole = short_item(w(61, 9), "ngay");
        if let CalConvertItem::FromWorld { style, .. } = &mut whole {
            *style = None;
        }
        assert_eq!(
            convert(
                lunar,
                vec![
                    short_item(w(1, 1), "ngay"),
                    short_item(w(1, 8), "ngay"),
                    short_item(w(61, 8), "ngay"),
                    // Mục lỗi và mục chiều kia không tính là mục liền trước.
                    both,
                    position(&[("nam", 1)]),
                    short_item(w(61, 9), "thang"),
                    // Chỉ có năm thì giữ; dạng đầy đủ luôn có năm.
                    short_item(w(61, 9), "nam"),
                    whole,
                    short_item(w(62, 1), "ngay"),
                ]
            ),
            [
                "15 tháng Giêng năm 1",
                "15 tháng Tám",
                "15 tháng Tám năm 61",
                "length_min: invalid",
                "Some(509760.0)",
                "tháng Chín",
                "năm 61",
                "ngày 15 tháng Chín năm 61 (Giáp Tý) · Ất Dậu",
                "15 tháng Giêng năm 62",
            ]
        );
        // Lịch Gregory viết ngày bằng số, bỏ cả dấu gạch trước năm.
        let greg = make("greg");
        let c = vault
            .read(DbFile::Workspace, |t| load_calendar(t, greg))
            .unwrap();
        let w = |year| minute(&c, &[("nam", year), ("thang", 9), ("ngay", 3), ("gio", 4)]);
        assert_eq!(
            convert(
                greg,
                vec![
                    short_item(w(0), "gio"),
                    short_item(w(0), "phut"),
                    short_item(w(1), "ngay")
                ]
            ),
            [
                "03/09/0001 trước mốc · 4 giờ",
                "03/09 · 04:00",
                "03/09/0001"
            ]
        );
        // Lịch không có năm thì không có gì để bỏ.
        let plain = make("ngay");
        assert_eq!(
            convert(
                plain,
                vec![short_item(0., "ngay"), short_item(1500., "gio")]
            ),
            ["ngày 1", "ngày 2 · 1 giờ"]
        );
    });
}

// P-G10: chiều sang phút trả độ dài của bậc nhỏ nhất đã gửi; vị trí thiếu bậc giữa vẫn đổi được.
#[test]
fn converting_a_position_returns_its_length() {
    fixture(true, |vault, s| {
        let calendar_id = vault
            .write(DbFile::Workspace, |t| Ok(add(t, s, "greg")))
            .unwrap();
        let length = |levels: &[(&str, i64)]| {
            let position = levels.iter().map(|&(id, v)| (id.into(), json!(v)));
            let items = vec![CalConvertItem::ToWorld {
                position: position.collect(),
            }];
            match cal_convert(
                vault,
                CalConvertReq {
                    calendar_id,
                    items,
                    language_tag: None,
                },
            )
            .unwrap()
            .results
            .remove(0)
            {
                CalConverted::World { length_min, .. } => length_min,
                _ => panic!("expected a minute"),
            }
        };
        assert_eq!(length(&[("nam", 5)]), Some(365. * 1440.));
        assert_eq!(length(&[("nam", 5), ("thang", 2)]), Some(28. * 1440.));
        let day = [("nam", 5), ("thang", 2), ("ngay", 3)];
        assert_eq!(length(&day), Some(1440.));
        let mut exact = day.to_vec();
        exact.extend([("gio", 4), ("phut", 5)]);
        assert_eq!(length(&exact), None);
        assert_eq!(length(&[("nam", 5), ("ngay", 3)]), None);
    });
}

// Nghiệm thu P-U06 ca 7: chữ lõi thêm vào nhãn theo ngôn ngữ giao diện, tên bậc và tên tháng là dữ liệu.
#[test]
fn added_words_follow_the_interface_language() {
    fixture(true, |vault, s| {
        let lunar = vault
            .write(DbFile::Workspace, |t| Ok(add(t, s, "amduong")))
            .unwrap();
        let labels = |tag: Option<&str>| {
            let items = [1_192_385., -100_000.].map(|w| short_item(w, "ngay"));
            let req = CalConvertReq {
                calendar_id: lunar,
                items: items.into(),
                language_tag: tag.map(Into::into),
            };
            let results = cal_convert(vault, req).unwrap().results;
            results
                .into_iter()
                .map(|result| match result {
                    CalConverted::Position { label, .. } => label,
                    _ => panic!("expected a label"),
                })
                .collect::<Vec<_>>()
        };
        let vietnamese = ["3 tháng Tư nhuận năm 3", "20 tháng Mười năm 1 trước mốc"];
        let english = [
            "3 tháng Tư (leap) năm 3",
            "20 tháng Mười năm 1 before year 1",
        ];
        assert_eq!(labels(None), vietnamese);
        assert_eq!(labels(Some("en-US")), english);
        // Không gửi thẻ thì theo thiết lập của máy.
        vault
            .write(DbFile::Workspace, |t| {
                t.execute(
                    "INSERT INTO local_settings (setting_key, value, updated_utc_ms)
                     VALUES ('ui.lang', '\"en\"', 1)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        assert_eq!(labels(None), english);
        assert_eq!(labels(Some("vi")), vietnamese);

        let mut form = LabelForm::default();
        form.language = TextLanguage::English;
        let (label, _) = model("chuky").label(1233. * 1440., &form).unwrap();
        assert_eq!(label, "ngày 1,234 · Mùa Gió · tuần 177");
    });
}
