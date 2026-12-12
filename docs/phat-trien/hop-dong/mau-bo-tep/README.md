# Lilikan · Mẫu vòng SQLite ↔ bộ tệp

- **Tạo lúc:** 2026-12-12 09:43 (UTC+07:00)
- **Ảnh hưởng đến:** [P-A15](../../../phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md#bàn-giao) dùng mẫu bố trí tệp và codec, [P-A17](../../../phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md#bảng-ca) so đáp án khi dựng kho, [P-A18](../../../phieu/P-A18-nhap-goi-co-xem-truoc.md) dùng mẫu nhập.
- **Bản sửa của:** Không có

## Đối chiếu gói Truyện với SQLite

Bắt đầu từ [workspace.sql](../../sqlite/du_lieu_mau/workspace.sql). Giữ ID của Thư viện, ngữ cảnh gốc, Truyện, nhánh chính, Quyển 2, Chương 1, Doc 1, phiên bản 1, revision đầu, ảnh bìa và hồ sơ Hạnh. SQL dùng khóa tạm `k1` và hash ảnh lặp chữ số `2` để thử DDL. Gói dùng cây Doc hợp lệ và byte PNG thực để tính lại hai giá trị ấy. Các ID bổ sung chỉ thuộc fixture. Chữ mẫu lấy nguyên dạng từ [unicode_mau.json](../../sqlite/unicode_mau.json), nhóm `chong_nfc_*` và `chong_nfd_*`.

| Đối tượng | ID trong gói và SQLite đích |
|---|---|
| Thư viện, Truyện, nhánh chính | `00000000-0000-0000-0000-000000000001`, `00000000-0000-0000-0000-000000000002`, `00000000-0000-0000-0000-000000000010`, `00000000-0000-0000-0000-000000000011` |
| Quyển 1, Quyển 2 | `66587c41-95b0-4240-8e35-000000000112`, `00000000-0000-0000-0000-000000000012` |
| Chương 1, 2, 3 | `00000000-0000-0000-0000-000000000013`, `66587c41-95b0-4240-8e35-000000000113`, `66587c41-95b0-4240-8e35-000000000213` |
| Doc 1, 2, 3 | `00000000-0000-0000-0000-000000000014`, `66587c41-95b0-4240-8e35-000000000114`, `66587c41-95b0-4240-8e35-000000000214` |
| Phiên bản của Doc 1, 2, 3 | `00000000-0000-0000-0000-000000000015`, `66587c41-95b0-4240-8e35-000000000115`, `66587c41-95b0-4240-8e35-000000000215` |
| Hạnh | `00000000-0000-0000-0000-000000000021` |

| Revision | content_key |
|---|---|
| `00000000-0000-0000-0000-000000000016` | `1:65b3c2c75d353c2166c9776751aecbafba47ba62cbbf2d88c164ed63fc481604` |
| `66587c41-95b0-4240-8e35-000000000116` (đầu Doc 1 sau khôi phục) | `1:65b3c2c75d353c2166c9776751aecbafba47ba62cbbf2d88c164ed63fc481604` |
| `66587c41-95b0-4240-8e35-000000000216` (đầu Doc 2) | `1:97894dbf60d50ca194f53a08f368858a69553d1dcea8424c7a948e2f7c5c83ea` |
| `66587c41-95b0-4240-8e35-000000000316` (đầu Doc 3) | `1:e2945f4b58d296df1c0a1106521b81f94ef063f29168a778a8aa07a270724333` |

| Ảnh | ID | SHA-256 của 250 byte PNG |
|---|---|---|
| Bìa | `00000000-0000-0000-0000-000000000018` | `d3f71b3bc10f9c97954f448e565def1c1424392ad2a9254a74b744da18490feb` |
| Chân dung | `66587c41-95b0-4240-8e35-000000000118` | `f6b793f87dadea3db49ecd6b7377796dc4d742ea72282a3a1895f12e61e3bc35` |
| Dùng chung (chủ sở hữu Thư viện, Truyện tham chiếu) | `66587c41-95b0-4240-8e35-000000000218` | `6d5bade090ea0673f2e7e911e0453234d7b300cbcf94c3829dcc6ca865adef93` |

P-A17 dựng kho SQLite trống từ [goi-truyen](goi-truyen/manifest.json), rồi so ID trong các bảng Truyện, Quyển, Chương, Doc, phiên bản và hồ sơ. So các cặp ID revision và khóa trong `doc_revisions`, ba blob trong `content_blobs`, ba đầu Doc trong `doc_heads` và ba cặp ID ảnh và hash trong `asset_versions`. `scope_shared_refs` của Truyện trỏ tới đúng ID ảnh Dùng chung. ID SQLite là 16 byte, biểu diễn ở đây dưới dạng UUID có dấu gạch.

Nạp hai loại Chương từ SQL vào `chapter_kinds` trước khi nạp các Chương. Cả `main` (Chương) và `side` (Ngoại truyện) có `counts_in_order=1`, `numbering=main_seq`, `builtin=1`, `sort=0`. Hai Chương đầu dùng `main`, Chương 3 dùng `side`.

Mốc có ID đuôi `0116` là lượt `ver_restore` trong cùng phiên bản, giữ chung blob và có `is_content_write=0`. Đầu và tip cùng chuyển sang mốc mới, `last_content_write_utc_ms` vẫn là 2. Dòng `doc_pin` giữ revision nguồn với lý do `version_source` và `reason_ref` là ID lượt khôi phục.

## Kê khai và cách kiểm

- [17 §7.2](../../../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#72-định-dạng-gói-theo-lô) quy định SHA-256 của byte từng tệp, kể cả ký tự xuống dòng cuối lô. Khóa nội dung băm riêng cây JSON UTF-8 ổn định, với khóa sắp xếp, không khoảng trắng phân tách và giữ nguyên dạng Unicode. Cách viết số theo 17 §5.3. Thuộc tính `weight` của Doc 1 dùng `1e-7` để kiểm khóa ngay trên gói mẫu.
- `module_codecs` ánh xạ `wiki` → `records/modules/wiki`. Mỗi tệp mô-đun có trường `codec` trong `files` trỏ lại khóa của bảng. [goi-codec-la](goi-codec-la/manifest.json) dùng cùng cách kê khai với `xyz`. Phần đã biết gồm Thư viện, Truyện rỗng, các phạm vi, ngữ cảnh gốc và hai loại Chương. Phần này nạp được vào SQLite khi bỏ qua lô lạ. Bộ kiểm báo `xyz` chưa hỗ trợ khi xem dữ liệu mô-đun, đồng thời kiểm cấu trúc và hash của lô.
- [goi-hai-lo](goi-hai-lo/manifest.json) có hai lô của cùng thư mục, lần lượt 4 và 3 bản ghi. Ca mẫu đặt `lo_ban_ghi` bằng 4 qua `--lo-ban-ghi 4`. Giá trị mặc định vẫn đọc từ danh mục.
- Tám thư mục trong [hong](hong/) chứa gói độc lập. Các ca thiếu, thừa hoặc trỏ khóa lạ cập nhật lại hash của lô đã sửa để phép kiểm chạm tới khóa nội dung. Khóa lạ dùng tiền tố phiên bản 2 thay cho 1.

Chạy mặc định kiểm ba gói tốt và đối chiếu lỗi mong đợi của tám gói hỏng. Lượt mặc định cũng đối chiếu các ca hồi quy về cấu hình SQLite, mốc khôi phục, số JSON và yêu cầu phiên bản bộ đọc. Truyền đường dẫn một thư mục để kiểm riêng định dạng của gói đó. Gói hỏng được kiểm riêng trả mã thoát khác 0 và nêu tệp lỗi.

~~~
python3 docs/phat-trien/hop-dong/kiem_bo_tep.py
python3 docs/phat-trien/hop-dong/kiem_bo_tep.py \
  docs/phat-trien/hop-dong/mau-bo-tep/goi-hai-lo --lo-ban-ghi 4
~~~
