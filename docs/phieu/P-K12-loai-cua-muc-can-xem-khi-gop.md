# P-K12 · Gộp hồ sơ: mỗi mục cần xem lại ghi rõ là loại gì

- **Tạo lúc** 2026-12-29 08:15 (UTC+07:00)
- **Ảnh hưởng đến** hộp gộp hồ sơ ([P-E30](P-E30-noi-gop-ho-so-wiki.md)), Cần đối chiếu.
- **Bản sửa của** Không có. Viết 29/12 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539): danh sách `needs_review` nay trộn ID quan hệ, mệnh đề, bậc và kỹ năng, bên đọc không biết mỗi ID là gì. Chủ dự án đồng ý 29/12 08:09. TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 5. TL sửa theo mô phỏng [#1160](https://github.com/nguyenvanhoang0/Lilikan/pull/1160) 29/12.

- **Làn** D · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Mô phỏng** #1160 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M55](P-M55-cay-ky-nang.md) đã gộp #1071); **Mở khóa** [P-E30](P-E30-noi-gop-ho-so-wiki.md)

## Mục lục đọc

**7 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K12`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–47 | 1–47 | 225 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 27–220 | 27–220 | 600 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 349–463 | 349–463 | 358 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 430–478 | 430–478 | 138 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 228–277 | 228–277 | 161 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 249–313 | 249–313 | 166 |
| 7 | `crates/lilikan-core/tests/profile_merge.rs` | dòng 938–962 | 938–962 | 93 |

## Mục tiêu

Tác giả gộp «Sáu lái đò» vào «Ông Sáu». Kết quả nói được: 2 quan hệ, 1 mệnh đề và 1 lần giữ bậc cần xem lại. Hôm nay kết quả chỉ là bốn ID.

## Bất biến

1. Mỗi mục có đúng một loại: `relation`, `proposition`, `rank_holding`, `skill_learned`. `unknown` chỉ dành cho nhật ký cũ không dò ra.
2. Nhật ký gộp **cũ**, chỉ có ID, vẫn đọc được và vẫn hoàn tác được.
3. Gửi lại cùng `op_id` trả đúng danh sách như lần đầu, kể cả loại.
4. Không đổi mục nào vào danh sách, không đổi luật gộp, **không đổi thứ tự** (theo ID trong từng mô-đun; `derive(Ord)` với `kind` đứng trước sẽ đổi).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu (bộ thử gắn đủ M3, M6, M7) | bốn mục, đủ loại |
| 2 | Gộp làm hai quan hệ trùng nhau (P-M82) | mục có loại `relation` |
| 3 | Kho có nhật ký dạng cũ, một mục đã bị xóa từ lúc gộp; đọc lại, hoàn tác | được, đủ mọi mục như lần đầu, đúng thứ tự; loại do chủ của ID trả lời, mục đã xóa thì `unknown`; nhật ký giữ nguyên |
| 4 | Gửi lại cùng `op_id` sau khi mở lại kho | như lần đầu |
| 5 | Gói **chỉ có Wiki** có nhật ký dạng cũ và dạng mới: sao lưu, phục hồi, hoàn tác | được cả hai. Phần có quan hệ, mệnh đề kiểm ở P-M84, P-M86 |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/profile_merge.rs`; phần gộp của `m02_wiki/`, `m03_rel/`, `m06_prop/`, `m07_facts/` và bộ thử; `crates/lilikan-core/tests/profile_merge*`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: mô tả của `wiki_profile_merge`, và phần «dùng:» của bảy lệnh `idea_tag_rename`, `idea_tag_remove`, `idea_use_*` đổi thành «E06» (phiếu cho phép). Không migration, không lệnh Tauri.

## Hợp đồng

- `needs_review` đổi từ `Vec<Uuid>` sang danh sách `{ kind, id }` ở `MergePart`, ở `merge_relations` và ở `MergeOutcome`.
- JSON của `moved_links.needs_review` nhận cả hai dạng khi đọc: chuỗi (cũ) và `{ kind, id }` (mới); ghi dạng mới.
- **Dò loại cho nhật ký cũ:** M2 không đọc bảng của mô-đun khác. `ProfileMergeHook` thêm `review_kind(tx, id)`, mặc định trống; M3, M6 cài cho bảng của mình; M7 để mặc định, vì ID M7 đưa vào danh sách là ID quan hệ, thuộc M3. Không ai nhận, hay mã loại lạ do bản sau ghi, thì loại là `unknown`, màn ghi «mục khác».
- `package/copies.rs` của M2 dựng nhật ký rỗng: vẫn đúng ở dạng mới.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** đưa các mục này vào Cần xử lý; tên hiện của từng mục.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; ca 1, 2 đỏ trước khi sửa, ca 3, 5 dùng nhật ký cũ ghi cố định.
- [x] Bộ thử gộp của M2, M3, M6, M7 đạt; chỉ sửa kiểu của kỳ vọng, không sửa giá trị.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1196 đã duyệt Đạt.

## Không làm

Giao diện; đổi luật gộp.

## Bàn giao

- **Đã đọc** 7/7. Đọc thêm: `package/records.rs`, `package/copies.rs` (nơi đọc và dựng lại nhật ký), `m03_rel/ranks/`, `m03_rel/skills/` (dựng dữ liệu cho bộ thử), báo cáo mô phỏng #1160.
- **Đã xong** Kết quả gộp và nhật ký ghi `{ kind, id }` cho từng mục. Gửi lại sau khi mở lại kho trả đúng loại như lần đầu, kể cả khi hàng đã bị xóa. Nhật ký cũ chỉ có ID vẫn đọc và hoàn tác được: M3, M6 trả lời loại, không ai nhận thì `unknown`, nhật ký giữ nguyên. Thứ tự và cách bỏ ID trùng như cũ.
- **Kiểm** Bộ đầy đủ đạt trên cây đã lấy `main`, trừ ba ca `p_c13` về tệp chỉ đọc do chạy bằng root; người dùng thường thì đạt 21/21. Gài lỗi xếp danh sách theo loại: ca 1 và ca 4 đỏ. Không có ca Người kiểm.
- **Đỏ trước** Năm ca trong `tests/profile_merge/review_kinds.rs` và ca gói `review_list_survives_restore_in_both_forms` đều đỏ trên mã cũ. Danh sách mã cũ in ra khớp với nhật ký cũ ghi cố định ở ca 3. Phần nhật ký cũ của ca 3, ca 5 (lưu, hoàn tác) là hồi quy, chỉ đỏ ở chỗ thiếu loại.
- **Sửa bộ thử cũ** Chỉ đổi kiểu của kỳ vọng ở M3, M6, M7; không đổi giá trị. `Case::edge` tách thêm `edge_as` để đặt ID cố định.
- **Cần biết khi gộp** #1156, #1175 cũng sửa `lenh_nen_v0.toml`: bên gộp sau lấy main và chạy lại `tools/gen_ts.py`.
- **Còn mở** [P-E30](P-E30-noi-gop-ho-so-wiki.md) dùng `kind` để đếm theo loại. Bản sao riêng khi nhập gói vẫn có danh sách rỗng, như trước.
- **Tiêu hao** Một phiên, không đo được % hạn mức.

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 29/12):** PR #1196 đã gộp vào `main` qua PR ghép #1238. Không có câu hỏi.
