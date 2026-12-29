# P-K12 · Gộp hồ sơ: mỗi mục cần xem lại ghi rõ là loại gì

- **Tạo lúc** 2026-12-29 08:15 (UTC+07:00)
- **Ảnh hưởng đến** hộp gộp hồ sơ ([P-E30](P-E30-noi-gop-ho-so-wiki.md)), Cần đối chiếu.
- **Bản sửa của** Không có. Viết 29/12 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539): danh sách `needs_review` nay trộn ID quan hệ, mệnh đề, bậc và kỹ năng, bên đọc không biết mỗi ID là gì. Chủ dự án đồng ý 29/12 08:09. TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 5.

- **Làn** D · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M55](P-M55-cay-ky-nang.md) (cùng sửa `m03_rel/direct/merge.rs`); **Mở khóa** [P-E30](P-E30-noi-gop-ho-so-wiki.md)

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K12`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–47 | 1–47 | 225 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 24–215 | 24–215 | 586 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 270–371 | 270–371 | 316 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 430–478 | 430–478 | 138 |

## Mục tiêu

Tác giả gộp «Sáu lái đò» vào «Ông Sáu». Kết quả nói được: 2 quan hệ, 1 mệnh đề và 1 lần giữ bậc cần xem lại. Hôm nay kết quả chỉ là bốn ID.

## Bất biến

1. Mỗi mục có đúng một loại: `relation`, `proposition`, `rank_holding`, `skill_learned`. `unknown` chỉ dành cho nhật ký cũ không dò ra.
2. Nhật ký gộp **cũ**, chỉ có ID, vẫn đọc được và vẫn hoàn tác được.
3. Gửi lại cùng `op_id` trả đúng danh sách như lần đầu, kể cả loại.
4. Không đổi mục nào vào danh sách, không đổi luật gộp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | bốn mục, đủ loại |
| 2 | Gộp làm hai quan hệ trùng nhau (P-M82) | mục có loại `relation` |
| 3 | Kho có nhật ký dạng cũ; đọc lại, hoàn tác | được, đủ mọi mục như lần đầu; loại do chủ của ID trả lời, không ai nhận thì `unknown`; nhật ký giữ nguyên |
| 4 | Gửi lại cùng `op_id` sau khi mở lại kho | như lần đầu |
| 5 | Sao lưu, phục hồi, rồi hoàn tác lượt gộp cũ và mới | được cả hai |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/profile_merge.rs`; phần gộp của `m02_wiki/`, `m03_rel/`, `m06_prop/`, `m07_facts/` và bộ thử; `crates/lilikan-core/tests/profile_merge*`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: mô tả của `wiki_profile_merge`, và phần «dùng:» của bảy lệnh `idea_tag_rename`, `idea_tag_remove`, `idea_use_*` đổi thành «E06» (phiếu cho phép). Không migration, không lệnh Tauri.

## Hợp đồng

- `needs_review` đổi từ `Vec<Uuid>` sang danh sách `{ kind, id }` ở `MergePart`, ở `merge_relations` và ở `MergeOutcome`.
- JSON của `moved_links.needs_review` nhận cả hai dạng khi đọc: chuỗi (cũ) và `{ kind, id }` (mới); ghi dạng mới.
- **Dò loại cho nhật ký cũ:** M2 không đọc bảng của mô-đun khác. `ProfileMergeHook` thêm `review_kind(tx, id)`, mặc định trống; M3, M6, M7 cài cho bảng của mình. Không ai nhận thì loại là `unknown`, màn ghi «mục khác».
- `package/copies.rs` của M2 dựng nhật ký rỗng: vẫn đúng ở dạng mới.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** đưa các mục này vào Cần xử lý; tên hiện của từng mục.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2 đỏ trước khi sửa, ca 3, 5 dùng nhật ký cũ ghi cố định.
- [ ] Bộ thử gộp của M2, M3, M6, M7 đạt; chỉ sửa kiểu của kỳ vọng, không sửa giá trị.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; đổi luật gộp.

## Bàn giao

Điền trước khi mở PR.
