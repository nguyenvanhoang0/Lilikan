//! Nhãn của một phút. Giá trị chuẩn chép từ bản thử A16 (`X.render`) chạy trên cùng bốn mẫu.
use super::*;
use crate::{common::core_text::TextLanguage, modules::m05_cal::label::LabelForm};

fn label(c: &Calendar, w: f64) -> String {
    c.label(w, &LabelForm::default()).unwrap().0
}
fn render(c: &Calendar, template: &str, w: f64) -> String {
    let parts = from_world_min(c, w).unwrap();
    c.render(
        template,
        c.base_unit(w).unwrap(),
        &parts,
        TextLanguage::default(),
    )
    .unwrap()
}

// Nghiệm thu P-M98: tháng nhuận chỉ có ở năm dài hơn danh sách tên, can chi ngày và năm.
#[test]
fn lunar_months_shift_only_in_long_years() {
    let c = model("amduong");
    for (w, expected) in [
        // Năm đầu có 12 tháng: tên theo thứ tự, kể cả tháng thứ năm và tháng cuối.
        (
            2945.,
            "ngày 3 tháng Giêng năm 1 (Giáp Tý) · Bính Dần · 01:05",
        ),
        (
            129_665.,
            "ngày 3 tháng Tư năm 1 (Giáp Tý) · Giáp Ngọ · 01:05",
        ),
        (
            172_865.,
            "ngày 3 tháng Năm năm 1 (Giáp Tý) · Giáp Tý · 01:05",
        ),
        (
            469_505.,
            "ngày 3 tháng Chạp năm 1 (Giáp Tý) · Canh Dần · 01:05",
        ),
        // Năm thứ ba có 13 tháng.
        (
            1_150_625.,
            "ngày 3 tháng Tư năm 3 (Bính Dần) · Quý Mùi · 01:05",
        ),
        (
            1_192_385.,
            "ngày 3 tháng Tư nhuận năm 3 (Bính Dần) · Nhâm Tý · 01:05",
        ),
        (
            1_235_585.,
            "ngày 3 tháng Năm năm 3 (Bính Dần) · Nhâm Ngọ · 01:05",
        ),
        (
            1_533_665.,
            "ngày 3 tháng Chạp năm 3 (Bính Dần) · Kỷ Dậu · 01:05",
        ),
        // Trước gốc lịch, danh sách vẫn xoay vòng.
        (
            -100_000.,
            "ngày 20 tháng Mười năm 1 trước mốc (Quý Hợi) · Giáp Dần · 13:20",
        ),
    ] {
        assert_eq!(label(&c, w), expected, "{w}");
    }
}

// Nghiệm thu P-M98: «Không năm» có tuần, mùa ngoài chuỗi chính và số trên 1.000.
#[test]
fn levels_outside_the_main_chain_are_counted() {
    let c = model("chuky");
    for (day, expected) in [
        (0., "ngày 1 · Mùa Khô · tuần 1"),
        (200., "ngày 201 · Mùa Mưa · tuần 29"),
        (1233., "ngày 1.234 · Mùa Gió · tuần 177"),
        (-1235., "ngày −1.234 · Mùa Mưa · tuần −176"),
    ] {
        let w = day * 1440. + 90.;
        assert_eq!(label(&c, w), expected);
        let (_, parts) = c.label(w, &LabelForm::default()).unwrap();
        assert_eq!(parts, from_world_min(&c, w).unwrap());
    }
}

// Nghiệm thu P-M98: mẫu Gregory dùng độ rộng 4, bậc bảng đếm được từ đầu lịch.
#[test]
fn gregorian_and_plain_day_labels() {
    let c = model("greg");
    for (w, expected, counts) in [
        (0., "Thứ Hai, 01/01/0001 · 00:00", "1 1 1 tháng 1"),
        (
            2_188_800.,
            "Thứ Ba, 01/03/0005 · 00:00",
            "51 1.521 218 tháng 3",
        ),
        (
            -1.,
            "Chủ nhật, 31/12/0001 trước mốc · 23:59",
            "0 0 0 tháng 12",
        ),
        (
            1_051_198_560.,
            "Thứ Sáu, 03/09/1999 · 00:00",
            "23.985 730.000 104286 tháng 9",
        ),
    ] {
        assert_eq!(label(&c, w), expected);
        assert_eq!(
            render(&c, "{thang.g} {ngay.g} {tuan} {thangten}", w),
            counts
        );
    }
    assert_eq!(label(&model("ngay"), 4410.), "ngày 4 · 1 giờ");
}

// Nghiệm thu P-M98: thẻ lạ giữ nguyên, độ rộng một chữ số, dấu « · » thừa ở hai đầu.
#[test]
fn tags_and_spacing() {
    let c = model("chuky");
    let w = -1235. * 1440. + 90.;
    for (template, expected) in [
        ("{ngay:5}|{gio:2}|{mua:3}", "−01234|01|−013"),
        (
            "{la}|{ngay.la}|{ngay:12}|{ngay:}|{}",
            "{la}|{ngay.la}|{ngay:12}|{ngay:}|{}",
        ),
        ("{a{ngay}|{ngay", "{a−1234|{ngay"),
        (" ·  {ngay}   · x · ", "−1234 · x"),
        ("", ""),
    ] {
        assert_eq!(render(&c, template, w), expected, "{template}");
    }
}

// Nghiệm thu P-M98: số trong bậc cha của nhãn trùng `from_world_min` ở mọi bậc chuỗi chính.
#[test]
fn numbers_in_the_parent_match_the_position() {
    let mut seed = 98;
    for code in ["greg", "amduong", "ngay", "chuky"] {
        let c = model(code);
        for _ in 0..300 {
            let w = (sample(&mut seed) % 5_000_000_000) as f64;
            let x = c.base_unit(w).unwrap();
            for (id, value) in from_world_min(&c, w).unwrap() {
                let level = &c.data.levels[&id];
                if matches!(level.spec, Spec::Sub { .. }) {
                    continue;
                }
                let k = c.count_at(&id, x).unwrap();
                let place = c.place_in_parent(&id, k).unwrap().0;
                assert_eq!(place + i128::from(level.count), value, "{code}.{id} at {w}");
            }
        }
    }
}

// Nghiệm thu P-M98: thiếu mẫu `day` thì dùng `ngan`. Bậc trỏ vòng trả lỗi, không tràn ngăn xếp.
#[test]
fn missing_day_template_and_looping_levels() {
    let mut c = model("chuky");
    c.data.display = json!({"ngan": "{ngay}"});
    assert_eq!(label(&c, 0.), "1");
    c.data.display = json!({"day": "{tuan}"});
    if let Some(Level {
        spec: Spec::Even { from, .. },
        ..
    }) = c.data.levels.get_mut("tuan")
    {
        *from = "tuan".into();
    }
    assert_eq!(
        c.label(0., &LabelForm::default()).unwrap_err().code,
        "input.invalid"
    );
}
