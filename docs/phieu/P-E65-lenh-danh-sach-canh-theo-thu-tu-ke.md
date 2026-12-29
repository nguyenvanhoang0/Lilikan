# P-E65 · Lệnh đọc mọi cảnh của Truyện theo thứ tự kể

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-E42](P-E42-noi-man-menh-de.md), [P-E38](P-E38-noi-man-quan-he.md), [P-E44](P-E44-noi-wiki-x-timeline.md): ô chọn mốc theo cảnh.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1172](https://github.com/nguyenvanhoang0/Lilikan/pull/1172).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A84](P-A84-diem-noi-chung-cua-lenh.md) (đường đọc có giao dịch); **Mở khóa** [P-E42](P-E42-noi-man-menh-de.md), [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**3 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E65`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/timeline.rs` | dòng 1–119 | 1–119 | 278 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 112–130 | 112–130 | 606 |
| 3 | `docs/phat-trien/hop-dong/doc/timeline.v1.toml` | dòng 1–29 | 1–29 | 220 |

## Mục tiêu

Cửa sổ thật gọi một lệnh và nhận mọi Chương, mọi cảnh của «Mùa gió chướng» theo thứ tự kể, có số «20.4», tên cảnh, tên Chương. Nay phải gọi `tl_chapter_scenes_get` từng Chương: 3.000 lượt ở Truyện dài.

## Phạm vi sửa

`src-tauri/src/timeline.rs`, `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m04_tl/commands.rs` và phần đọc (kiểu Req, Res); cầu mẫu ở `app/src/lib/bridge/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- `tl_narrative_list { story_id }` (loại `query`): `chapters[] { chapter_id, number, title, volume_id, scenes[] { scene_id, number, title } }` theo thứ tự kể. Dùng lại phép xếp của `narrative_units`, không viết phép thứ hai.
- Chương chưa chia cảnh vẫn có, `scenes` trống. Cảnh dự kiến (chưa có bản văn) trả ở `planned[]` riêng, không đánh số.
- Timeline tắt: trả Chương, `scenes` trống, không lỗi: màn vẫn ghi được theo Chương.
- Số «20.4» tính ở lõi, cùng luật với `tl_chapter_scenes_get`.

## Miền hỗ trợ

- Trong miền: MHT-02; 3.000 Chương, 10.000 cảnh.
- **Ngoài miền:** nhánh phụ; lọc, phân trang.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Thứ tự và số khớp `narrative_units`, `tl_chapter_scenes_get` ở mọi Chương của kho mẫu; sau khi dời Chương, Lưu trữ cảnh.
- [ ] 3.000 Chương, 10.000 cảnh: số câu SQL không tăng theo số Chương; ghi thời gian và cỡ JSON.
- [ ] Kho chỉ đọc; Timeline tắt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
