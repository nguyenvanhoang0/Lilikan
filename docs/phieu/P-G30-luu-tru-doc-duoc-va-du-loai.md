# P-G30 · Lưu trữ: đọc được chữ, nhận ra mục chưa tên, có cả Arc (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:00 (UTC+07:00)
- **Ảnh hưởng đến** Lưu trữ, Timeline.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 13:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1311-luu-tru-xoa.md), MD-151, MD-152, MD-153. Gom ba mục cùng một danh sách để giảm lượt CI (chủ dự án 29/12 21:23). TL sửa 30/12 theo mô phỏng [#1420](https://github.com/nguyenvanhoang0/Lilikan/pull/1420).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N2), Hợp đồng · **Mô phỏng** #1420 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md), [P-A83](P-A83-xem-truoc-khi-luu-tru.md) đã gộp); **Mở khóa** [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md)

## Mục lục đọc

**10 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G30`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 118–297 | 118–297 | 650 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 1–90 | 1–90 | 361 |
| 3 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 30–37 | 30–37 | 354 |
| 4 | `docs/phieu/P-A74-lenh-luu-tru-va-khoi-phuc.md` | dòng 30–80 | 30–80 | 950 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 1–117 | 1–117 | 620 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 333–370 | 333–370 | 157 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/mod.rs` | dòng 135–153 | 135–153 | 57 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 125–170 | 125–170 | 160 |
| 9 | `src-tauri/src/library.rs` | dòng 262–284 | 262–284 | 48 |
| 10 | `src-tauri/src/version.rs` | dòng 123–137 | 123–137 | 89 |

## Mục tiêu

Cắt Chương 9 từ tháng trước, nay cần lại đoạn tả bến sông: lõi trả được chữ của Chương 9 mà không phải khôi phục. Mười nháp chưa đặt tên đã cất thì mỗi nháp có dòng đầu của nó. Arc vừa xóa có trong danh sách Lưu trữ. Nay cả ba đều không: đọc trả `notfound.archived`, mọi nháp là «Chưa đặt tên», và Arc không ở đâu cả.

## Bất biến

1. Đọc mục ở Lưu trữ không đổi gì: không khôi phục, không tạo mốc, không đổi điểm Viết tiếp, không cấp quyền sửa.
2. Danh sách có đủ mọi loại mà app nói là «đã vào Lưu trữ».
3. Dòng đầu tính cùng một hàm với danh sách nháp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đọc Chương, bản thảo, bản dịch ở Lưu trữ | nội dung bản đang có, tên, tổng số tiếng, chỉ đọc |
| 2 | Chương có v1, v2 | bản chính; danh sách phiên bản đọc được, xem được từng bản |
| 3 | Mục đang dùng, mục đã xóa hẳn | đọc bằng lệnh này thì `notfound.object` |
| 4 | Nháp, Chương, ý chưa có tên | danh sách trả dòng đầu; ô tìm lọc ở màn (P-F65), lõi không thêm tham số tìm |
| 5 | 3.000 mục ở Lưu trữ | dòng đầu đọc theo lô, số câu SQL không theo số mục |
| 6 | Xóa Arc đã gắn 14 Chương | có trong danh sách với loại Arc, tên, Truyện; `tl_arc_restore` lấy lại đủ |
| 7 | Timeline đang tắt | Arc vẫn hiện; khôi phục trả `module.off` như nay (P-A74 ca 13), để màn nói «Bật Timeline để lấy lại Arc» |
| 8 | Lọc theo loại, theo Truyện; phân trang | đúng cả với Arc |
| 9 | Kho chỉ đọc | đọc được |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `n1_vault/`, `n3_editor/`, `n4_versions/` (chỉ đọc) và bộ thử; `crates/lilikan-core/src/modules/m04_tl/` (thêm loại `tl_arc` theo trait `ReviewTargetNames` sẵn có, N2 không đọc bảng `tl_*`), `m01_idea/` (dòng đầu của ý); `src-tauri/src/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (**một** lệnh đọc `vault_archive_doc_get`, trường mới ở `vault_archive_list`, phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- `vault_archive_doc_get` trả cùng dạng nội dung với `ver_revision_get`, để khung chỉ đọc sẵn có dùng lại được.
- Trường mới của danh sách là không bắt buộc ở kiểu sinh, để màn hiện tại không gãy.
- Ý, hồ sơ Wiki ở Lưu trữ đã đọc được ở trang của chúng: không làm lại.
- `vault_archive_doc_get` nhận mục, và Doc hay mốc nếu cần; trả Doc, tên, số tiếng, nội dung và **danh sách phiên bản** kèm mốc cuối mỗi bản. `ver_list`, `ver_revision_get` vẫn chặn mục ở Lưu trữ như nay.
- Dòng đầu đọc theo lô: hàm của danh sách nháp nay đọc nội dung từng dòng, chép nguyên là trượt ca 5. Tách thành một hàm nhận nhiều mục, danh sách nháp dùng lại; #1415 đã thêm `first_lines` ở N4, dùng nếu hợp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 3.000 mục ở Lưu trữ.
- **Ngoài miền:** tìm theo chữ trong Lưu trữ; xóa vĩnh viễn; cảnh, mệnh đề, lịch đã bỏ (có lối riêng).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md)).

## Bàn giao

Điền trước khi mở PR.
