# P-G32 · Wiki: xem trước, gộp và hoàn tác gộp hồ sơ qua lệnh thật (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:00 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Quan hệ, Mệnh đề, Dữ kiện.
- **Bản sửa của** Không có. Tách 30/12 từ [P-E30](P-E30-noi-gop-ho-so-wiki.md) theo mô phỏng [#1407](https://github.com/nguyenvanhoang0/Lilikan/pull/1407): phiếu nối màn không đủ chỗ cho phần lõi. TL sửa 30/12 theo mô phỏng [#1419](https://github.com/nguyenvanhoang0/Lilikan/pull/1419). TL chốt 30/12 theo mô phỏng vòng 2 [#1450](https://github.com/nguyenvanhoang0/Lilikan/pull/1450).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Hợp đồng · **Mô phỏng** #1450 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md), [P-M82](P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md), [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md), [P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md) đã gộp); **Mở khóa** [P-E30](P-E30-noi-gop-ho-so-wiki.md), [P-K22](P-K22-gop-ho-so-giu-du-truong.md)

## Mục lục đọc

**13 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G32`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–77 | 1–77 | 363 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 112–380 | 112–380 | 924 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 233–277 | 233–277 | 163 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 1–60 | 1–60 | 182 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 1–60 | 1–60 | 223 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 1–60 | 1–60 | 189 |
| 7 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 131–136 | 131–136 | 228 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 433–464 | 433–464 | 82 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 373–574 | 373–574 | 624 |
| 10 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 496–543 | 496–543 | 137 |
| 11 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 173–369 | 173–369 | 574 |
| 12 | `src-tauri/src/module_hooks.rs` | dòng 1–68 | 1–68 | 241 |
| 13 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 74–78 | 74–78 | 14 |

## Mục tiêu

Xem trước gộp «Sáu lái đò» vào «Ông Sáu» trả đúng 4 quan hệ, 2 mệnh đề, 7 chỗ trong bản văn, một quan hệ thành tự trỏ. Gộp thì số thật bằng số đó. Đóng app, mở lại, hoàn tác được. Nay lõi gộp được nhưng không xem trước được, và chưa có lệnh nào.

## Bất biến

1. Xem trước không ghi gì. Số ở xem trước bằng số thật khi hai hồ sơ chưa đổi; hai bên dùng chung luật.
2. Từ lúc xem trước tới lúc gộp mà hai hồ sơ hoặc chỗ dùng đã đổi: `conflict.stale`, không ghi gì. Sửa chữ trong bài viết không tính; thêm hay bỏ bài thì tính.
3. Hoàn tác theo thứ tự lượt mới nhất trước; bị chặn thì nêu lượt đang chặn.
4. Mô-đun đang tắt vẫn được đếm và vẫn chuyển; kết quả nêu tên công cụ đang tắt.
5. Gửi lại cùng `op_id` trả kết quả cũ, xét **trước** khi so dấu; lượt đó đã hoàn tác thì `conflict.state` như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu; chỗ trong bản văn chỉ đếm liên kết đã xác nhận, còn chỗ đứng |
| 2 | Thêm một quan hệ, một mệnh đề hay một dữ kiện sau khi xem trước | `conflict.stale` ở cả ba |
| 3 | Gộp A vào B, B vào C, hoàn tác lượt đầu; A vào C, B vào C, hoàn tác lượt đầu | `conflict.state`, nêu **mã lượt** đang chặn ở cả hai. Nay kiểu đầu dừng sớm ở `require_mergeable` với câu «already redirects», không nêu lượt |
| 4 | Sửa trường trỏ tới hồ sơ khác đã chuyển, rồi hoàn tác | `conflict.state`, không đổi gì |
| 5 | Tắt Mệnh đề, Quan hệ rồi xem trước, gộp, bật lại | có đếm, đã chuyển |
| 6 | Gửi lại cùng `op_id` sau khi gộp | kết quả cũ, không `conflict.stale` |
| 7 | 2.000 chỗ dùng | số câu SQL không tăng theo số chỗ |
| 8 | Hai hồ sơ không có loại nào chung (ít nhất một bên chưa có loại, gồm cả hai bên đều trống, thì gộp được); khác phạm vi; nguồn có bài mà P-K09 chưa gộp; hồ sơ ở Lưu trữ | xem trước trả mã lý do `other_type`, `other_scope`, `source_has_body`, `archived`; gọi gộp thẳng thì `conflict.state` cùng mã đó |
| 9 | Cần biết nên giữ bên nào | xem trước trả tổng trường và liên kết của **cả hai** bên |
| 10 | Mở lại kho | `wiki_merge_list` trả (mã lượt, hồ sơ nguồn và tên, giờ gộp, hoàn tác được không, lượt đang chặn) các lượt chưa hoàn tác của một hồ sơ, mới nhất trước, kèm lượt nào hoàn tác được ngay |
| 11 | Hai hồ sơ không quan hệ, tên và bí danh không chung từ nào sau khi bỏ dấu | xem trước trả hai dấu đó; không trả điểm số |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/`; `crates/lilikan-core/src/contracts/profile_merge.rs` (thêm một hàm **chỉ đọc**: đếm chỗ dùng và góp vào dấu trạng thái); `m03_rel/direct/merge.rs`, `m06_prop/merge.rs`, `m07_facts/merge.rs` (cài hàm đó); bộ thử của bốn mô-đun và `crates/lilikan-core/tests/`; `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `loi.toml` (bốn mã lý do ở mô tả `conflict.state`, phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- Lệnh: `wiki_merge_preview`, `wiki_merge_list` (query, mới, phiếu cho phép); `wiki_profile_merge`, `wiki_merge_undo` (mutation, đã có tên trong danh mục).
- Dấu trạng thái là một chuỗi do lõi tạo; giao diện chỉ gửi lại, không đọc. Hàm gộp so dấu trong cùng giao dịch ghi.
- `field_choices` để P-K22 làm; phiếu này trả số trường sẽ ở lại hồ sơ cũ.
- So tên dùng `bo_dau.py` phiên bản 1, như Tìm kiếm.
- Xem trước và kết quả gộp trả **cùng một kiểu số đếm**, tách: quan hệ đang dùng, quan hệ ở Lưu trữ, cấp bậc, kỹ năng, mệnh đề, dữ kiện, chỗ trong bản văn, bài viết; kèm số bài đang hiện sẽ rơi vào mục đang ẩn ở đích.
- `m02_wiki` không import mô-đun khác: `src-tauri/src/wiki.rs` lắp ba điểm nối, theo khuôn `module_hooks.rs`.
- Đếm chỗ trong bản văn bằng một câu đệ quy, không gọi `resolve_profile_in` từng dòng.
- Dấu trạng thái gồm tập (mục, `body_doc_id`) của hai hồ sơ, không gồm chữ: xóa bài rồi viết bài mới ở cùng mục cũng là đổi.
- Mã lý do đặt trong `detail` dạng `{"reason":"other_type"}`, theo tiền lệ `detail.kind` của `conflict.state`.
- **Đếm gì:** «dữ kiện» gồm cả `moc_fact_states` và `moc_relation_states` của cặp trùng; «mệnh đề» là số mệnh đề **khác nhau** có hồ sơ ở bất kỳ bảng nào của M6; `wiki_attribute_refs` là số riêng, «trường của hồ sơ khác đang trỏ tới».
- Số bài viết và số bài sẽ rơi vào mục ẩn là lời báo ở xem trước. Khi P-K09 chưa gộp, nguồn có bài thì gộp vẫn bị chặn (ca 8).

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
