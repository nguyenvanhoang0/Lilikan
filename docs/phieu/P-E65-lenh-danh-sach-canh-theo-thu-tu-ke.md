# P-E65 · Lệnh đọc mọi cảnh của Truyện theo thứ tự kể

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-E42](P-E42-noi-man-menh-de.md), [P-E38](P-E38-noi-man-quan-he.md), [P-E44](P-E44-noi-wiki-x-timeline.md): ô chọn mốc theo cảnh.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1172](https://github.com/nguyenvanhoang0/Lilikan/pull/1172). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 7 (TL 29/12).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A84](P-A84-diem-noi-chung-cua-lenh.md) (đường đọc có giao dịch); **Mở khóa** [P-E42](P-E42-noi-man-menh-de.md), [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**3 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E65`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/timeline.rs` | dòng 1–139 | 1–139 | 320 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 126–144 | 126–144 | 606 |
| 3 | `docs/phat-trien/hop-dong/doc/timeline.v1.toml` | dòng 1–29 | 1–29 | 220 |

## Mục tiêu

Cửa sổ thật gọi một lệnh và nhận mọi Chương, mọi cảnh của «Mùa gió chướng» theo thứ tự kể, có số «20.4», tên cảnh, tên Chương. Nay phải gọi `tl_chapter_scenes_get` từng Chương: 3.000 lượt ở Truyện dài.

## Phạm vi sửa

`src-tauri/src/timeline.rs`, `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m04_tl/commands.rs` và phần đọc (kiểu Req, Res); cầu mẫu ở `app/src/lib/bridge/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- `tl_narrative_list { story_id }` (loại `query`): `enabled`, `chapters[] { chapter_id, number, title, volume_id, scenes[] { scene_id, number, title } }` theo thứ tự kể. Dùng lại phép xếp của `narrative_units`, không viết phép thứ hai.
- Chương chưa chia cảnh vẫn có, `scenes` trống. Cảnh dự kiến (chưa có bản văn) trả ở `planned[]` riêng, không đánh số.
- Timeline tắt: `enabled` sai, Chương đọc từ N2, `scenes` trống, không lỗi (`narrative_units` trả lỗi khi tắt); nhờ cờ này màn phân biệt với «chưa chia cảnh».
- **Số cảnh do lệnh này đặt luật:** số Chương, dấu chấm, thứ tự cảnh trong Chương. Chương không có số thì `number` của cảnh chỉ là thứ tự, màn ghi kèm tên Chương.
- Thêm một việc nhỏ cùng tệp: `tl_scene_create_from_text` báo mô-đun qua danh sách `SCENE` ở `module_hooks.rs` như ba lệnh cảnh kia, để cảnh mới có việc «thiếu giờ» (câu 2 của [#1226](https://github.com/nguyenvanhoang0/Lilikan/pull/1226)). Kèm một ca.

## Miền hỗ trợ

- Trong miền: MHT-02; 3.000 Chương, 10.000 cảnh.
- **Ngoài miền:** nhánh phụ; lọc, phân trang.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chương không có số; Chương chưa chia cảnh khi Timeline bật và khi tắt.
- [ ] Thứ tự khớp `narrative_units` ở mọi Chương; khớp cả `tl_chapter_scenes_get` khi [P-B48](P-B48-noi-timeline-canh.md) đã gộp; trên kho mẫu; sau khi dời Chương, Lưu trữ cảnh.
- [ ] 3.000 Chương, 10.000 cảnh: số câu SQL không tăng theo số Chương; ghi thời gian và cỡ JSON.
- [ ] Kho chỉ đọc; Timeline tắt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
