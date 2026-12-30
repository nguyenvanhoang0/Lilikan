# P-G32 · Wiki: xem trước, gộp và hoàn tác gộp hồ sơ qua lệnh thật (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:00 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Quan hệ, Mệnh đề, Dữ kiện.
- **Bản sửa của** Không có. Tách 30/12 từ [P-E30](P-E30-noi-gop-ho-so-wiki.md) theo mô phỏng [#1407](https://github.com/nguyenvanhoang0/Lilikan/pull/1407): phiếu nối màn không đủ chỗ cho phần lõi.

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md), [P-M82](P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md), [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md), [P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md) đã gộp); **Mở khóa** [P-E30](P-E30-noi-gop-ho-so-wiki.md), [P-K22](P-K22-gop-ho-so-giu-du-truong.md)

## Mục lục đọc

**7 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G32`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–77 | 1–77 | 363 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 112–380 | 112–380 | 924 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 233–277 | 233–277 | 163 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 1–60 | 1–60 | 181 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 1–60 | 1–60 | 223 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 1–60 | 1–60 | 189 |
| 7 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 131–136 | 131–136 | 228 |

## Mục tiêu

Xem trước gộp «Sáu lái đò» vào «Ông Sáu» trả đúng 4 quan hệ, 2 mệnh đề, 7 chỗ trong bản văn, một quan hệ thành tự trỏ. Gộp thì số thật bằng số đó. Đóng app, mở lại, hoàn tác được. Nay lõi gộp được nhưng không xem trước được, và chưa có lệnh nào.

## Bất biến

1. Xem trước không ghi gì. Số ở xem trước bằng số thật khi hai hồ sơ chưa đổi; hai bên dùng chung luật.
2. Từ lúc xem trước tới lúc gộp mà hai hồ sơ hoặc chỗ dùng đã đổi: `conflict.stale`, không ghi gì. Sửa chữ trong bài viết không tính; thêm hay bỏ bài thì tính.
3. Hoàn tác theo thứ tự lượt mới nhất trước; bị chặn thì nêu lượt đang chặn.
4. Mô-đun đang tắt vẫn được đếm và vẫn chuyển; kết quả nêu tên công cụ đang tắt.
5. Gửi lại cùng `op_id` trả kết quả cũ, xét **trước** khi so dấu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu; chỗ trong bản văn chỉ đếm liên kết đã xác nhận, còn chỗ đứng |
| 2 | Thêm một quan hệ, một mệnh đề hay một dữ kiện sau khi xem trước | `conflict.stale` ở cả ba |
| 3 | Gộp A vào B, B vào C, hoàn tác lượt đầu | `conflict.state`, nêu lượt B vào C |
| 4 | Sửa trường trỏ tới hồ sơ khác đã chuyển, rồi hoàn tác | `conflict.state`, không đổi gì |
| 5 | Tắt Mệnh đề, Quan hệ rồi xem trước, gộp, bật lại | có đếm, đã chuyển |
| 6 | Gửi lại cùng `op_id` sau khi gộp | kết quả cũ, không `conflict.stale` |
| 7 | 2.000 chỗ dùng | số câu SQL không tăng theo số chỗ |
| 8 | Hai hồ sơ khác loại; khác phạm vi; nguồn có bài mà P-K09 chưa gộp; hồ sơ ở Lưu trữ | xem trước trả lý do; gọi gộp thẳng thì từ chối cùng lý do |
| 9 | Cần biết nên giữ bên nào | xem trước trả tổng trường và liên kết của **cả hai** bên |
| 10 | Mở lại kho | `wiki_merge_list` trả các lượt chưa hoàn tác của một hồ sơ, mới nhất trước, kèm lượt nào hoàn tác được ngay |
| 11 | Hai hồ sơ không quan hệ, tên và bí danh không chung từ nào sau khi bỏ dấu | xem trước trả hai dấu đó; không trả điểm số |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/`; `crates/lilikan-core/src/contracts/profile_merge.rs` (thêm một hàm **chỉ đọc**: đếm chỗ dùng và góp vào dấu trạng thái); `m03_rel/direct/merge.rs`, `m06_prop/merge.rs`, `m07_facts/merge.rs` (cài hàm đó); bộ thử của bốn mô-đun và `crates/lilikan-core/tests/`; `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`; tệp sinh. Không migration.

## Hợp đồng

- Lệnh: `wiki_merge_preview`, `wiki_merge_list` (query, mới, phiếu cho phép); `wiki_profile_merge`, `wiki_merge_undo` (mutation, đã có tên trong danh mục).
- Dấu trạng thái là một chuỗi do lõi tạo; giao diện chỉ gửi lại, không đọc. Hàm gộp so dấu trong cùng giao dịch ghi.
- `field_choices` để P-K22 làm; phiếu này trả số trường sẽ ở lại hồ sơ cũ.
- So tên dùng `bo_dau.py` phiên bản 1, như Tìm kiếm.
- #1354 (`m03_rel`), #1385 (`m06_prop`), #1386 (`m02_wiki`) đang mở: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ có 2.000 chỗ dùng.
- **Ngoài miền:** gộp ba hồ sơ một lượt; gộp khác phạm vi; xét «cùng cảnh».

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; có một ca so số xem trước với số thật ở cả bốn mô-đun.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
