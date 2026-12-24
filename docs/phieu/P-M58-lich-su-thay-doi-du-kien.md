# P-M58 · Lịch sử thay đổi của dữ kiện theo mốc

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** `moc.v1` ([P-M59](P-M59-hop-dong-doc-moc-v1.md)), mục Tình trạng của hồ sơ, màn Wiki × Timeline.
- **Bản sửa của** Không có. Phần lịch sử của hàng 9-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Phần báo khi dời mốc chờ [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md). Sửa 23/12 (TL) theo báo cáo định kì 10:30, chủ dự án đồng ý 14:01: `conflicting` theo đúng `state_at`. Sửa 23/12 (TL) theo mô phỏng #696, chủ dự án đồng ý 22:07: khoảng bị đảo khi dời Chương, đầu và cuối `unknown`, hồ sơ đã gộp, kiểu trả về, cỡ đo.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #696 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M47](P-M47-trang-thai-theo-moc.md) đã gộp); **Mở khóa** P-M59

## Mục lục đọc

**8 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M58`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 82–154 | 82–154 | 244 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 155–243 | 155–243 | 230 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 245–286 | 245–286 | 156 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 1–55 | 1–55 | 175 |
| 5 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | Bất biến | 28–43 | 864 |
| 6 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 19–38 | 19–38 | 350 |
| 7 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 349–374 | 349–374 | 193 |
| 8 | `crates/lilikan-core/src/modules/m07_facts/tests/states.rs` | dòng 129–286 | 129–286 | 419 |

## Mục tiêu

Nghề của cha Hạnh: chài lưới từ Chương 1, buôn ghe từ cảnh 2.2, chưa quyết từ Chương 4. Tác giả mở lịch sử thấy ba dòng theo đúng thứ tự kể. Dời Chương 4 lên trước Chương 2 thì thứ tự đổi theo, không hàng nào bị ghi lại.

## Bất biến

1. **Lịch sử là chuỗi bản ghi theo mốc**, không phải nhật ký các lần sửa (Kế hoạch đợt 4, 9-3).
2. **Thứ tự tính lúc đọc**, đúng quy tắc của `fact_history` ở `docs/phat-trien/hop-dong/doc/moc.v1.toml`: đầu `unknown` trước, rồi vị trí tăng dần, rồi biên đã mất, cuối cùng `fact_id`.
3. **Không giấu chỗ hỏng.** Bản ghi mất biên vẫn có trong danh sách, vị trí để trống. `conflicting` khi có ít nhất một đơn vị mà `state_at` trả `conflict` và bản ghi phủ **chắc chắn** đơn vị đó với giá trị khác `null`, để lịch sử và tra cứu nói cùng một điều. Không lấy cả `fact_ids`: tập đó gồm mọi bản ghi đã xét, kể cả bản ghi không chắc.
4. **Một chỗ đọc.** Dùng lại `view` và cách so biên của `state_at`; không viết câu SQL thứ hai cho cùng tập bản ghi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu; sau khi dời, «buôn ghe» có `start_index` lớn hơn `end_index`, không `conflicting` |
| 2 | Hai thuộc tính, không cho mã | gom theo mã, mỗi mã đúng thứ tự |
| 3 | Đầu `unknown` và đầu Chương 1 | `unknown` đứng trước |
| 4 | Cảnh 2.2 vào Lưu trữ | dòng «buôn ghe» còn, vị trí trống, xếp cuối |
| 5 | Ông Sáu giữ Chương 3–5, Bà ngoại giữ từ cảnh 2.2 | cả hai `conflicting` |
| 6 | Gọi bằng ID hồ sơ đã gộp | bản ghi gắn hồ sơ hiện hành; bản ghi còn gắn ID cũ chờ [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md), như `state_at` |
| 7 | Hồ sơ đang Lưu trữ | vẫn đọc được |
| 8 | Hồ sơ không có bản ghi; hồ sơ không có | danh sách rỗng; `notfound.object` |
| 9 | `wiki.time` tắt; `tl.lin` tắt | `module.off` như `state_at` |
| 10 | Chài lưới Chương 3–5 chắc chắn, «buôn ghe» có **đầu** `unknown` chồng lên | không dòng nào `conflicting` |
| 11 | Chài lưới Chương 3–5 chắc chắn, «buôn ghe» bắt đầu ở Chương 4, **cuối** `unknown` | cả hai `conflicting`: đơn vị đầu của khoảng cuối `unknown` là chắc chắn (P-M47 Bất biến 3) |
| 12 | `attribute_code` sai mẫu | `input.invalid` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/`. Không migration, không lệnh Tauri.

## Hợp đồng

`history(tx, timeline, wiki, context_id, profile_id, attribute_code: Option<&str>) -> Result<Vec<HistoryItem>, AppError>`, `HistoryItem` gồm `fact_id`, `attribute_code`, `value`, `start`, `end`, `start_index`, `end_index`, `conflicting`. Đọc các chế độ biên mà P-M47 nhận. Khoảng bị đảo sau khi dời Chương: trả hai chỉ số đúng như tính được; `start_index` không nhỏ hơn `end_index` nghĩa là không phủ đơn vị nào. Không thêm cờ vào `moc.v1`; việc báo khi dời thuộc phiếu sau P-A60.

## Miền hỗ trợ

MHT-01, MHT-02, MHT-05. Hồ sơ tới 500 bản ghi, Truyện 3.000 đơn vị kể. Tính `conflicting` theo mốc đổi giá trị, không gọi `state_at` cho từng đơn vị; đo cỡ này, ghi thời gian vào Bàn giao (P-M59 dùng lại hàm).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Hàm đọc, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #729, duyệt vòng 1 Đạt, CI xanh, gộp `fde64ee` 24/12)

## Không làm

Việc `moc_shift_impact` khi dời hoặc Lưu trữ mốc (phiếu sau P-A60); biên theo neo, thế giới, sự kiện; căn cứ trong bản văn; giao diện.

## Bàn giao

- **Đã đọc 12/12 mục bước + 8/8 mục phiếu**, Rust 1/1. Ngoài mục lục đã đối chiếu làn trong SO_HUU, mã và lỗi trong danh mục, kiểu M7 và bộ thử states.rs, cases.rs để dùng lại kho, dời Chương và tắt tính năng. Tra ràng buộc archive_op_id của N1 và mẫu shared_stamp/tests.rs của Wiki để dựng hồ sơ Lưu trữ. Xem cách tính cột Dòng, Chữ trong check_phieu_doc.py để cập nhật riêng mục lục này. Đã kiểm quyết định #696, #729 và mẫu PR.
- **Đã xong** — history đọc một hoặc mọi thuộc tính, xếp lại theo thứ tự kể và giữ biên mất hoặc đảo. Dùng chung View::read, Fact::load và coverage_at với tra tại mốc. Hai khoảng chắc chắn giao nhau thì cả hai phủ đầu muộn hơn. Chỉ so các cặp cùng thuộc tính, khác giá trị và không null ở đầu đó.
- **Kiểm** — 12/12 ca đạt. Đối chứng bằng view và load cũ qua hàm thử tạm vì chưa có history. Ca 1–5, 11 đỏ, ca 6–10, 12 hồi quy xanh. Đo debug Linux 80,218 ms cho 500 bản ghi cùng đầu, 3.000 đơn vị kể, gồm đọc SQLite và Timeline giả. fmt, Clippy, cargo test (2.107 đạt, 4 bỏ qua), SQLite, hợp đồng, mọi tools/check_*.py và ba lệnh pnpm đạt. quick_check hết 900 giây ở cargo test, lệnh riêng đã hoàn tất. Dùng môi trường có sẵn vì setup_env thiếu sudo.
- **Còn mở** — P-M57 chuyển dữ kiện gắn ID cũ. P-M63 xử lý bản ghi đã gỡ theo TL trên #729.
- **Tiêu hao** — 1 phiên thực hiện sau lần dừng ở cổng. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo.
- **Câu hỏi cho chủ dự án** — Không có.
