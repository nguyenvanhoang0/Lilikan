# P-M59 · Hợp đồng đọc Dữ kiện theo mốc `moc.v1` chạy trên dữ liệu thật

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** tìm trạng thái theo mốc TK-07 ([P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)), màn Wiki × Timeline (9-7).
- **Bản sửa của** Không có. Hàng 9-8 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. TL đã viết hợp đồng, schema, bản giả và truy vấn tham chiếu cùng phiếu này. Sửa 24/12 (TL) theo mô phỏng #716, chủ dự án đồng ý 08:26: đầu cuối là Chương thì tới hết Chương, hồ sơ đã gộp bỏ qua, chỗ đặt ca trên kho mẫu, Mục tiêu nêu đủ kết quả.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #716 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** [P-M58](P-M58-lich-su-thay-doi-du-kien.md) ([P-M47](P-M47-trang-thai-theo-moc.md) đã gộp); **Mở khóa** 9-7 (Kế hoạch đợt 4)

## Mục lục đọc

**11 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M59`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | toàn tệp | 1–39 | 533 |
| 2 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 295–410 | 295–410 | 807 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 26–70 | 26–70 | 145 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 248–288 | 248–288 | 152 |
| 5 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 1–60 | 1–60 | 181 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 89–137 | 89–137 | 157 |
| 7 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 79–226 | 79–226 | 324 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/tests.rs` | dòng 58–103 | 58–103 | 111 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 310–320 | 310–320 | 21 |
| 10 | `crates/lilikan-core/tests/import_package.rs` | dòng 1–40 | 1–40 | 70 |
| 11 | `crates/lilikan-core/src/modules/m07_facts/history.rs` | dòng 1–98 | 1–98 | 305 |

## Mục tiêu

Tìm kiếm hỏi «ai từng làm nghề chài lưới từ Chương 1 tới Chương 5» và nhận Cha Hạnh ở đơn vị 1–2 và Mẹ ở đơn vị 4–6, kèm bản ghi làm căn cứ. Ông chưa đủ dữ kiện nên nằm riêng ở `unresolved`, không bị bỏ qua lặng lẽ.

## Phạm vi sửa

`crates/lilikan-core/src/contracts/facts.rs` (mới), `contracts/mod.rs`, `contracts/fixture.rs` và bộ thử (ngoại lệ làn TL, phiếu cho phép); `crates/lilikan-core/src/modules/m07_facts/`; một tệp mới ở `crates/lilikan-core/tests/` cho ca trên kho mẫu: bộ thử trong `m07_facts` không được gọi M2, M4 (RG-01 của `check_boundaries.py`), còn bộ thử tích hợp gọi được API công khai của cả ba (khuôn `tests/import_package.rs`). Không sửa `docs/phat-trien/hop-dong/`; lệch thì dừng và hỏi TL.

## Hợp đồng

- Trait `FactsProvider<Tx>` với `state_at`, `fact_history`, `states_query` theo `moc.v1.toml`, kiểu theo `moc.v1.schema.json`. `state_at`, `fact_history` gọi thẳng hàm của P-M47, P-M58.
- Đơn vị kể là cặp `chapter_id`, `scene_id`, đúng một ID: sai thì `input.invalid`; ID không có vị trí: `notfound.object`. `from` sau `to`: `input.invalid` (`to_chapter_id` hoặc `to_scene_id`).
- **Đầu và cuối của khoảng:** `from_chapter_id` là đơn vị **đầu** của Chương, `to_chapter_id` là đơn vị **cuối** của Chương, nên «Chương 1 tới Chương 2» gồm mọi cảnh của Chương 2. Cảnh là chính nó.
- **Hồ sơ đã gộp** (có chuyển hướng) bỏ qua trong `states_query`, vì `objects.lifecycle` của nó vẫn `active` sau khi gộp; nhận ra qua `profile_get` của `wiki.v1` (`redirected_from`), đọc theo lô. Dữ kiện trùng hệt còn nằm ở hồ sơ cũ (P-M57) vì vậy không thành hit thứ hai.
- So giá trị có phân biệt kiểu như P-M47: `1`, `1.0` và `true` khác nhau.
- `states_query` tính bằng đúng quy tắc phủ của `state_at`, tại mọi đơn vị trong khoảng; đọc bản ghi một lượt, không gọi lại cơ sở dữ liệu theo từng đơn vị. Đổi biên sang chỉ số một lần cho mỗi bản ghi bằng bảng tra; dùng chung phần chọn kết quả với `state_at`, không dò lại dãy đơn vị.
- `wiki.time` hoặc `tl.lin` tắt: `contract.provider_off`; bên cung cấp đổi `module.off` của hàm P-M47, P-M58 thành mã này.

## Miền hỗ trợ

MHT-01, MHT-02, MHT-05. 500 hồ sơ, 5.000 bản ghi của một thuộc tính, 3.000 đơn vị kể.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Trait, bản giả, bên cung cấp; Bàn giao

## Nghiệm thu

- [x] Mọi ca của `gia/moc.v1.json` trên kho dựng từ dữ liệu mẫu, kết quả trùng và đạt schema.
- [x] Dãy của P-M47 (sáu đơn vị). Cha: chài lưới `[Ch.1, cảnh 2.2)`, buôn ghe từ cảnh 2.2. Mẹ: chài lưới từ Ch.3. Ông: đầu `unknown` tới Ch.3. Kết quả:

| Hỏi, từ Ch.1 tới Ch.5 | hits | unresolved |
|---|---|---|
| `sometime`, mọi giá trị | Cha chài lưới 1–2, Cha buôn ghe 3–6, Mẹ chài lưới 4–6 | Ông |
| `sometime`, chài lưới | Cha 1–2, Mẹ 4–6 | Ông |
| `changed`, mọi giá trị | Cha buôn ghe 3, Mẹ chài lưới 4 | Ông |
| `throughout`, từ Ch.3 | Cha buôn ghe 4–6, Mẹ chài lưới 4–6 | — |

- [x] `sometime`, buôn ghe, Chương 1 tới Chương 2: Cha 3–3 (cảnh 2.2 là cảnh cuối của Chương 2).
- [x] Gộp một hồ sơ, để lại một bản ghi ở hồ sơ cũ: `states_query` không trả hồ sơ cũ, ở cả `hits` lẫn `unresolved`.
- [x] Tắt `wiki.time`, rồi tắt `tl.lin`: cả ba hàm trả `contract.provider_off`.
- [x] Đơn vị Cần đối chiếu không thành hit, hồ sơ nằm ở `unresolved`.
- [x] Hồ sơ Lưu trữ không có trong `states_query`, vẫn đọc được bằng `fact_history`.
- [x] Đo ở cỡ của Miền hỗ trợ, ghi thời gian vào Bàn giao.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #821, duyệt vòng 1 Đạt, CI xanh ở `e6164cc`, gộp `9968614` 25/12) (PR #821, duyệt vòng 1 Đạt, CI xanh ở `e6164cc`, gộp `9968614` 25/12)

## Không làm

Nối vào trang Tìm kiếm; thời gian thế giới, nhiều dòng; quan hệ theo mốc (9-5); ai biết, tiết lộ.

## Bàn giao

- **Đã đọc** 11/11 mục phiếu, 12/12 mục bước, Rust 1/1. Đọc thêm: `m07_facts/storage.rs` và bộ thử M7 (dùng chung cách nạp và kho thử), `contracts/rel.rs`, `m03_rel/direct/reader.rs` (khuôn bên cung cấp), `m04_tl/reader.rs` (kho mẫu bị từ chối).
- **Đã xong** — trait `FactsProvider` ở `contracts/facts.rs`, bản giả, và `FactsReader` ở `m07_facts/reader.rs`. Tìm theo khoảng và tra tại mốc chọn kết quả bằng cùng một hàm (`StateAt::pick`). Tìm theo khoảng chỉ tính lại ở các đơn vị mà cách phủ có thể đổi, không đi từng đơn vị.
- **Đổi trong M7** — `Phase` nay là kiểu của hợp đồng, M7 xuất lại dưới tên cũ. `Fact::load` nhận hồ sơ trống để đọc cả thuộc tính. `ID_BATCH_SIZE` của `contracts` mở cho cả crate.
- **Bộ thử** — 13 ca mới của bên cung cấp đỏ trên khung rỗng rồi xanh, 2 ca bản giả. `agrees_with_state_at_on_every_unit` so 360 lượt tìm trên dữ liệu ngẫu nhiên cố định với `state_at` tại từng đơn vị. Kho mẫu có nội dung giữ chỗ `{}` mà Timeline thật không đọc, nên `tests/facts_contract.rs` thay bằng nội dung do Editor lưu.
- **Đo** (debug, Linux, Timeline và Wiki giả) — 5.000 bản ghi, 3.000 đơn vị kể: 500 hồ sơ khoảng 55 ms, dồn vào một hồ sơ khoảng 390–520 ms. Chưa đo với Timeline và Wiki thật ở cỡ này.
- **Kiểm** — fmt, clippy, bộ kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt. `cargo test`: Tauri và bộ thử tích hợp đạt hết; lõi 2.008 đạt, 3 ca `n5_search::rebuild_faults` về tệp chỉ đọc đỏ vì máy chạy bằng root, chạy lại bằng người dùng thường thì đạt.
- **Còn mở** — Không có. Phiếu kế: 9-7.
- **Tiêu hao** — 1 phiên; không đo được % hạn mức.
- **Câu hỏi cho TL** — Không có.
