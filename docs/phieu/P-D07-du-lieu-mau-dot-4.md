# P-D07 · Bộ dữ liệu mẫu đợt 4 cho vỏ giao diện và bộ thử

- **Tạo lúc** 2026-12-21 17:15 (UTC+07:00)
- **Ảnh hưởng đến** giao diện đợt 4 (8A-8 Quan hệ, 8B-8 Lịch, 8C-8 Mệnh đề, 9-7 Wiki × Timeline) dựng trên cầu mẫu; mẫu «Mùa gió chướng» ở `app/src/lib/samples/`; [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md) §1, §3 hàng 4-D.
- **Bản sửa của** Không có. Phiếu 4-D của Kế hoạch đợt 4, viết 21/12 theo lệnh chủ dự án 16:37. Khuôn [P-D06](P-D06-du-lieu-mau-dot-3.md). Sửa 24/12 (TL) theo mô phỏng #712, chủ dự án đồng ý 08:26: biên dữ kiện theo Chương, quan hệ Lưu trữ là quan hệ thứ năm, bảy cảnh có giờ, nêu rõ hồ sơ và thuộc tính; phần cấp bậc, kỹ năng, nơi chốn tách sang P-D08.

- **Làn** D · **Bước** Đợt 4 (4-D) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #712 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M41](P-M41-menh-de-luot.md) (`m06_prop/0002`), [P-M42](P-M42-quan-he-truc-tiep.md) (`m03_rel/0003`, loại mẫu), [P-M43](P-M43-ddl-du-kien-theo-moc-bo-sung.md) (`m07_moc/0002`), [P-M46](P-M46-lich-hu-cau-co-ban.md) (`m05_cal/0002`, quy đổi) đều đã gộp); **Mở khóa** [P-D08](P-D08-du-lieu-mau-the-gioi-dot-4.md); dựng 8B-8, 8C-8, 9-7 trên cầu mẫu

## Mục lục đọc

**12 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D07`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-D06-du-lieu-mau-dot-3.md` | Hợp đồng | 28–38 | 272 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 48–90 | 48–90 | 284 |
| 3 | `app/src/lib/samples/workspace-round-three.test.js` | dòng 1–60 | 1–60 | 206 |
| 4 | `docs/phieu/P-M46-lich-hu-cau-co-ban.md` | Bất biến | 35–48 | 1.182 |
| 5 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | Bảng ca | 44–64 | 411 |
| 6 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | 7 · Ca nghiệm thu dùng dữ liệu mẫu | 141–153 | 371 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 90–103 | 90–103 | 62 |
| 8 | `app/src/lib/samples/workspace-round-three.test.js` | dòng 163–178 | 163–178 | 49 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 6–132 | 6–132 | 481 |
| 10 | `docs/phieu/P-M41-menh-de-luot.md` | dòng 33–44 | 33–44 | 245 |
| 11 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1935–1939 | 1935–1939 | 178 |
| 12 | `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` | dòng 90–136 | 90–136 | 441 |

## Mục tiêu

Mẫu «Mùa gió chướng» có thêm dữ liệu của bốn mô-đun đợt 4, liên kết chéo bằng ID có sẵn (6 hồ sơ Hạnh, Ông Sáu, Bến Gió, Sáu lái đò đã gộp, Đèn bão, Gió chướng; 2 Chương, 8 cảnh):

- **M3 Quan hệ:** 5 quan hệ. Bốn quan hệ đang dùng: Hạnh với Ông Sáu và Ông Sáu với Hạnh, hai thái độ khác nhau (`respect`, `suspect`, mỗi thái độ một loại theo P-M42); Hạnh «đang ở» (`stay`) Bến Gió, khoảng tồn tại kết thúc ở Chương thứ nhất «Bên kia mùa nước lớn»; một quan hệ khác dùng loại mẫu. **Quan hệ thứ năm đã Lưu trữ**, kèm một lượt ở `archive_ops` và một dòng ở `archive_op_items`.
- **M5 Lịch:** 1 lịch mẫu Âm dương neo ở đầu Truyện, dòng `main` của ngữ cảnh chính (`name` là `null`); **7 cảnh** có giờ đầu (`line_id` trống, `start_mark` `["at", …]` và `start_world_min` khớp quy đổi của P-M46), chỉ «Đèn tắt bên sông» để trống vì đang có việc `scene_missing_time`; 1 cảnh có cả giờ cuối; thứ tự cảnh theo `plan_sort_key`; cảnh hồi tưởng là «Chuyện cũ trong quán», sớm hơn cảnh liền trước «Tiếng còi ngoài cửa biển».
- **M6 Mệnh đề:** 2 mệnh đề (một đang mở, một đã đóng có đáp án cuối), người tham gia, 4 lượt thuộc ba loại (`witness`, `say`, `pretend`) có người trong lượt và phản ứng theo bảng loại lượt của P-M41 (`witness` không có `from` và đáp án, `pretend` không có phản ứng, `say` có phản ứng của từng người nhận). Cảnh của mẫu chưa có bản văn nên lượt gắn cảnh ghi `chapter_id` là «Cầu Bến Gió».
- **M7 Dữ kiện theo mốc:** biên đều là **Chương**, vì cảnh của mẫu chưa có Chương nên không xếp được (P-M47 Bất biến 2). Nghề của Ông Sáu đổi ở Chương thứ hai «Cầu Bến Gió»; nơi ở của Hạnh từ Chương thứ hai là «tác giả chưa quyết» (`null`); người giữ Đèn bão là Ông Sáu và Hạnh chồng nhau ở Chương thứ hai, thành Cần đối chiếu.

Giao diện đợt 4 dựng trên cầu mẫu mà không phải tự bịa dữ liệu.

## Phạm vi sửa

`app/src/lib/samples/` (dữ liệu và bộ thử dữ liệu; trong `workspace-round-three.test.js` chỉ nới đúng dòng `objects: ["archive_op_id"]`, để ID đó phải có trong `archive_ops`). Thư mục thuộc làn B (`SO_HUU.toml`): ngoại lệ của phiếu này như P-D06, chỉ dữ liệu mẫu, ghi lý do trong PR. Không sửa thành phần, cầu hay `types/gen`.

## Hợp đồng

- Giữ mọi quy tắc của P-D06 (hình dạng theo kiểu TS sinh hoặc cột DDL **sau** các migration ở Cần có trước; mã từ `danh_muc_ma.toml`; nối đuôi, giữ nguyên dữ liệu cũ; mọi ID tham chiếu có trong mẫu; trạng thái dẫn xuất dựng bằng dữ liệu, không thêm trường).
- `objects` cho đối tượng mới: `cal_calendar`, `rel_relation`, `rel_type` (**kể cả loại mẫu**: `rel_types.type_id` trỏ `objects`), `prop_proposition` theo `[kind]` của danh mục. Mẫu chỉ mang các loại được dùng, không mang cả bộ loại mẫu.
- ID đã có trong `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` thì dùng lại; giá trị theo phiếu này. Gọi Chương bằng tên, không bằng số.
- Giờ cảnh: `start_world_min` tính đúng Bất biến 2 của P-M46 từ `start_mark`; bộ thử dữ liệu có một hàm nhỏ tính lại cho lịch Âm dương (bậc gom đều, không nhuận) và so khớp từng hàng.
- Bản ghi M7 dùng biên `chapter`, `ongoing`, `unknown` (P-M47 Bất biến 10); `line_id` trống.
- Ngày giờ ghi (`created_utc_ms`…) trong khoảng 01/12–05/12/2026 (UTC+07:00) như P-D06.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Dữ liệu bốn mô-đun
- [x] Bộ thử dữ liệu (ID tham chiếu, mã thuộc danh mục, số lượng, giờ cảnh khớp quy đổi)
- [x] Bàn giao

## Nghiệm thu

- [x] Số lượng và các ca đặc biệt ở Mục tiêu có trong mẫu.
- [x] Bộ thử dữ liệu đỏ khi đổi một ID tham chiếu thành ID không có, thử ở **từng** bảng mới, và khi sửa `start_world_min` hoặc giờ cuối của một cảnh lệch 1 phút.
- [x] Bộ thử dữ liệu kiểm: mọi biên dữ kiện là Chương có trong mẫu; hai người giữ Đèn bão cùng phủ một Chương; cảnh hồi tưởng sớm hơn cảnh liền trước; tên cột từng bảng mới khớp DDL sau migration.
- [ ] `pnpm` lint, check, test và bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh. (Cục bộ đã đạt phần dưới; chờ CI và Playwright.)
  Chủ dự án chốt gộp 28/12 19:41: PR #986 đã duyệt, CI xanh, bằng chứng ở Bàn giao và báo cáo duyệt.

## Không làm

Cầu mẫu cho lệnh (thuộc phiếu giao diện); suy ra quan hệ, gia phả; cây nơi chốn, cấp bậc, cây kỹ năng, Giới tính ([P-D08](P-D08-du-lieu-mau-the-gioi-dot-4.md)); sự kiện thế giới (8B-3); mốc tiết lộ, ai biết (bước 2 của M7).

## Bàn giao

- **Đã đọc** 12/12 mục `bat-dau` + 12/12 mục `P-D07` + báo cáo mô phỏng #712. Đọc thêm ngoài mục lục để khớp DDL sau migration và hàm lõi: `m03_rel/0001–0004`, `m05_cal/0001–0002`, `m06_prop/0001–0003`, `m07_moc/0001–0003`, `danh_muc_ma.toml`, `m05_cal/templates.json`, `m05_cal/mod.rs`, `m05_cal/conversion.rs`, `m07_facts/mod.rs`, `lich.schema.json`, `moc.schema.json`, `workspace.json`, `workspace.ts`, `workspace.test.js`, `workspace-round-three.test.js`.
- **Đã xong** Nối đuôi 12 dòng `objects` và 17 bảng mới vào `app/src/lib/samples/workspace.json`, dùng lại đủ 9 ID từ `du_lieu_mau/workspace.sql`.
  - M3: 4 `rel_types` đang dùng (`respect`, `suspect`, `stay`, `hold`), 5 `rel_relations` (4 đang dùng + 1 Lưu trữ qua `archive_ops`/`archive_op_items`), 5 `rel_spans`; Hạnh `stay` Bến Gió kết thúc ở «Bên kia mùa nước lớn».
  - M5: 1 lịch `amduong` neo `{"t":0}`, 5 `cal_levels`, 3 `cal_namings`, 1 `cal_regions` (`*`), 1 dòng `main` `cal_world_lines` (`name: null`, giữ `…fc`), 7 `cal_scene_times` (`line_id: null`; «Đêm trước khi đi» 397320 < «Chờ nước xuống» 397830; «Đèn tắt bên sông» trống, `review_queue[0]` trỏ tới; «Gặp ông lái đò» có giờ cuối; theo `plan_sort_key`, «Chuyện cũ trong quán» 300730 < «Tiếng còi ngoài cửa biển» 400620).
  - M6: 2 `prop_propositions` (1 mở, 1 đóng `author`), 4 `prop_answers`, 5 `prop_participants`, 4 `prop_turns` (`say`, `pretend`, `say`, `witness`, `chapter_id` «Cầu Bến Gió»), 8 `prop_turn_people` đúng P-M41.
  - M7: 6 `moc_fact_states` biên Chương/`ongoing`, `line_id: null` (Ông Sáu `nghe` đổi, Hạnh `dang_o` → `null`, Đèn bão `nguoi_giu` chồng nhau ở «Cầu Bến Gió»).
  - Bộ thử: `workspace-round-four.test.js` (25 ca, ghi thẳng `AMDUONG_TEMPLATE` thay cho `crates/…/templates.json`; kiểm `line_id: null`, `name: null`, `plan_sort_key`, `review_queue[0]`); `workspace-round-three.test.js` kiểm khóa `archive_op_id`; `workspace.test.js` miễn trừ 4 cột `TEXT *_id`, kiểm `tl_scenes[0].scene_id`.
- **Kiểm** `samples/*.test.js` 47/47; `app/src/**/*.test.js` 364/364; `check` (0 lỗi), `lint`, `format:check` đạt; SQLite `cal_*` 0 lỗi FK. Python: `kiem_tra.py` 2425/0, `kiem_hop_dong.py` 557/0, `kiem_bo_tep.py`, `kiem_tim_mau.py` đạt, `check_boundaries.py` 377/0, `check_generated_ts.py` khớp, `tools/test_*.py` 22/22. Rust: `cargo fmt --check` đạt (không đổi Rust). Chưa chạy Playwright và `cargo test` cục bộ, chờ CI.
- **Còn mở** Chờ CI và duyệt. Nối cầu mẫu thuộc phiếu giao diện; nơi chốn, cấp bậc, kỹ năng, giới tính thuộc P-D08.
- **Tiêu hao** 2 phiên tự động (Antigravity). Không có số đo hạn mức 5 giờ/ngữ cảnh.

**Câu hỏi cho chủ dự án** Không có.

**Đóng phiếu (TL, 28/12):** PR #986 đã gộp vào `main`, chủ dự án cho gộp 28/12 19:41.
