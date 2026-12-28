# P-E20 · Nối trang Lưu trữ với kho thật, hiện đúng số từng Chương

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện › Lưu trữ; danh sách Lưu trữ của lõi.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Hàng «Xóa, Lưu trữ, khôi phục» của 15 §4; chủ dự án chốt 28/12 19:41 cách hiện số Chương.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md), [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md), [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp); **Mở khóa** «Lưu trữ» từ trang Truyện (dự kiến, chờ thêm P-E11)

## Mục lục đọc

**9 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E20`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/archive/ArchivePage.svelte` | dòng 1–130 | 1–130 | 573 |
| 2 | `app/src/lib/features/archive/ArchiveSample.svelte` | dòng 1–43 | 1–43 | 181 |
| 3 | `app/src/lib/features/archive/archive.ts` | dòng 1–150 | 1–150 | 661 |
| 4 | `app/src/lib/features/archive/undo-toast.ts` | dòng 1–15 | 1–15 | 97 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 15–115 | 15–115 | 500 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 195–262 | 195–262 | 219 |
| 7 | `docs/phieu/P-A74-lenh-luu-tru-va-khoi-phuc.md` | dòng 33–90 | 33–90 | 1.192 |
| 8 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 42–86 | 42–86 | 364 |
| 9 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |

## Mục tiêu

Truyện có Quyển 2 gồm Chương 4, 5, 6. Tác giả xóa Quyển 2 và chọn đưa cả Quyển vào Lưu trữ. Mở Thư viện › Lưu trữ thấy Quyển 2 và ba Chương ghi đúng 4, 5, 6 (nay cả ba cùng ghi 4). Bấm «Khôi phục Quyển 2»: Quyển và ba Chương về chỗ cũ, có Hoàn tác.

## Phạm vi sửa

`app/src/lib/features/archive/`, `app/tests/archive.spec.js`, cầu lệnh `app/src/lib/bridge/` (chỉ thêm lệnh đã có và bản mẫu của nó); lõi: phần tính số ở `n2_library/archive_list.rs` và bộ thử của nó (phiếu cho phép). Không thêm lệnh Tauri, không migration, không sửa trang Truyện.

## Hợp đồng

- **Đăng ký:** `archive` (`library`) chuyển sang `register.ts`; `archive-actions` ở lại `register.sample.ts`. Bộ thử hình trên dữ liệu mẫu vẫn chạy được.
- **Đọc** bằng `vault_archive_list`, 24 mục mỗi trang, `after` là con trỏ lõi trả; lọc Truyện và loại gửi cho lõi. Lệnh chưa có tìm theo tên: ô tìm chỉ lọc khi đã tải đủ các trang của bộ lọc đang chọn, đang tải thì nói rõ; không báo «không có» khi còn trang chưa đọc.
- **Loại hiện:** Quyển, Chương, bản thảo và loại lõi trả thêm (hồ sơ, ý tưởng, cảnh). Timeline và thẻ Wiki chưa có trong danh mục loại: bỏ khỏi bộ lọc. Loại lạ hiện tên và ngày, không có nút Khôi phục.
- **Khôi phục:** Quyển, Chương, bản thảo qua `vault_restore`; hồ sơ `wiki_profile_restore`; ý tưởng `idea_restore`; cảnh `tl_scene_restore`. «Khôi phục Quyển 2 trước» gọi hai lượt; lượt sau lỗi thì báo Quyển đã về, Chương còn ở Lưu trữ. Mỗi lượt một `op_id`, Thử lại dùng lại `op_id` đó.
- **Hoàn tác** khôi phục: Chương, bản thảo dùng đường hoàn tác của `vault_archive`; ý tưởng, hồ sơ, cảnh dùng lệnh lưu trữ của chúng. Quyển thì lưu trữ lại bằng `lib_volume_delete`; lõi không đủ dữ liệu để trả đúng như cũ thì không hiện nút Hoàn tác, ghi vào Bàn giao.
- **Số mục đi kèm** (`attached`) lõi chỉ có ở Chương; loại khác không ghi số.
- **Xóa vĩnh viễn:** lõi chưa có lệnh, chờ chủ dự án chốt. Trang thật không vẽ nút này; bản mẫu giữ nguyên.
- **Số Chương (lõi):** số của một mục Lưu trữ là số nó mang nếu các mục **cùng lượt** được khôi phục: đếm các vị trí đang dùng đứng trước, cộng các mục cùng lượt đứng trước (cùng cách đánh số). Lưu trữ riêng hai Chương ở hai lượt thì không đếm lẫn nhau. Áp cho cả `main_seq` và `own_seq`. Số câu SQL không đổi theo số hàng.
- **Tình huống** thật: chưa có mục nào, đang tải, không khớp, kho chỉ đọc (`vault.read_only`, nút ghi mờ), lỗi đọc có Thử lại, `conflict.state` thì đọc lại danh sách.

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) → `app/src/lib/shell/registry.ts`, `toast.ts`, `view-state.ts`. Khuôn màn đã nối: `app/src/lib/features/ideas/register.ts`, `transfer/register.ts`. Lệnh sinh sẵn ở `app/src/lib/bridge/gen/commands.ts`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.000 mục ở Lưu trữ; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI.
- Ngoài miền: xóa vĩnh viễn; lưu trữ từ trang Truyện; Timeline, thẻ Wiki, loại quan hệ ở Lưu trữ.

## Tiến độ

- [ ] Ca lõi đỏ cho số Chương, sửa truy vấn
- [ ] Nguồn thật cho trang, phân trang và lọc
- [ ] Khôi phục, Hoàn tác, các tình huống lỗi
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu qua lệnh thật của lõi: 4, 5, 6; Quyển có Chương loại đánh số riêng xen giữa; hai Chương lưu trữ ở hai lượt; Chương ngoài lượt đổi chỗ sau đó.
- [ ] 60 mục: ba trang, không sót, không trùng; đang lọc mà mục cuối trang được khôi phục thì focus sang mục kế.
- [ ] Khôi phục từng loại qua đúng lệnh; Chương mà Quyển cũ còn ở Lưu trữ thì hỏi nơi đặt.
- [ ] Mất kết nối giữa lượt rồi Thử lại: một lần ghi. Rời màn khi lệnh đang chạy: báo đúng một lần.
- [ ] App thật có mục Lưu trữ trong Thư viện, không có nút Xóa vĩnh viễn, không có dữ liệu mẫu.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Lưu trữ Chương hoặc bản thảo từ trang Truyện (chờ menu của [P-E11](P-E11-gom-chuong-va-nhan-chuong.md)); xóa vĩnh viễn; tìm theo tên ở lõi.

## Bàn giao

Điền trước khi mở PR.
