# P-E20 · Nối trang Lưu trữ với kho thật, hiện đúng số từng Chương

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện › Lưu trữ; danh sách Lưu trữ của lõi.
- **Bản sửa của** Bản 28/12. TL chốt 29/12 theo mô phỏng [#1024](https://github.com/nguyenvanhoang0/Lilikan/pull/1024). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Hàng «Xóa, Lưu trữ, khôi phục» của 15 §4; chủ dự án chốt 28/12 19:41 cách hiện số Chương.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1024 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md), [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md), [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp); **Mở khóa** «Lưu trữ» từ trang Truyện (dự kiến, chờ thêm P-E11)

## Mục lục đọc

**12 mục · khoảng 5.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E20`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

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
| 9 | `app/src/lib/features/archive/ArchivePage.svelte` | dòng 130–330 | 130–330 | 698 |
| 10 | `app/src/lib/features/archive/RestoreDialog.svelte` | dòng 1–60 | 1–60 | 185 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 115–195 | 115–195 | 298 |
| 12 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 1–140 | 1–140 | 540 |

## Mục tiêu

Truyện có Quyển 2 gồm Chương 4, 5, 6. Tác giả xóa Quyển 2 và chọn đưa cả Quyển vào Lưu trữ. Mở Thư viện › Lưu trữ thấy Quyển 2 và ba Chương ghi đúng 4, 5, 6 (nay cả ba cùng ghi 4). Bấm «Khôi phục Quyển 2»: Quyển và ba Chương về chỗ cũ. Khôi phục riêng một Chương thì có Hoàn tác.

## Phạm vi sửa

`app/src/lib/features/archive/`, `app/tests/archive.spec.js`, cầu lệnh `app/src/lib/bridge/` (chỉ thêm lệnh đã có và bản mẫu của nó); lõi: phần tính số ở `n2_library/archive_list.rs` và bộ thử của nó (phiếu cho phép); ca sẵn có `names_11_13` đang đòi Chương thứ hai của Quyển mang số 1, sửa kỳ vọng thành 2. Không thêm lệnh Tauri, không migration, không sửa trang Truyện.

## Hợp đồng

- **Đăng ký:** `archive` (`library`) chuyển sang `register.ts`; màn mẫu đổi ID thành `archive-sample`, `archive.spec.js` đổi theo; `archive-actions` ở lại `register.sample.ts`. Bộ thử hình trên dữ liệu mẫu vẫn chạy được.
- **Đọc** bằng `vault_archive_list`, 24 mục mỗi trang, `after` là con trỏ lõi trả; lọc Truyện và loại gửi cho lõi. Lệnh chưa có tìm theo tên: ô tìm chỉ lọc khi đã tải đủ các trang của bộ lọc đang chọn, đang tải thì nói rõ; không báo «không có» khi còn trang chưa đọc. Thanh trang chỉ có Trước, Sau và «trang 2 / 3»; tổng cộng từ `counts` của các loại đang chọn. «Không thuộc Truyện» gửi `library_id`. Đổi bộ lọc thì bỏ kết quả của lượt đọc cũ.
- **Loại hiện:** Quyển, Chương, bản thảo và loại lõi trả thêm (hồ sơ, ý tưởng, cảnh). Bỏ khỏi bộ lọc: Timeline, thẻ Wiki, và `story`, `doc_version`, `asset` vì lõi không trả. Công cụ đang tắt (theo Truyện đang lọc; mọi Truyện thì theo mức Thư viện) thì không gửi loại đó trong `item_kinds`, không lọc sau khi nhận. Loại lạ hiện tên và ngày, không có nút Khôi phục.
- **Khôi phục:** Quyển, Chương, bản thảo qua `vault_restore`; hồ sơ `wiki_profile_restore`; ý tưởng `idea_restore`; cảnh `tl_scene_restore`. «Khôi phục Quyển 2 trước» gọi hai lượt; lượt sau lỗi thì báo Quyển đã về, Chương còn ở Lưu trữ. Lệnh của màn mang sẵn `op_id` của từng bước, Thử lại dùng lại đúng lệnh đó; `onrun` trả đủ xong, bận, `conflict.state`, `vault.read_only`, lỗi khác. Quyển gốc dựng từ `root_id` và `volume` của hàng, **không** tìm trong trang đang hiện. Cảnh lấy `context_id` từ `lib_story_get`. Hộp hỏi nơi đặt bỏ số mục đi kèm và «sau Quyển N», ghi Chỗ lệch.
- **Hoàn tác** khôi phục: Chương, bản thảo dùng đường hoàn tác của `vault_archive`; ý tưởng, hồ sơ, cảnh dùng lệnh lưu trữ của chúng. **Quyển: không hiện Hoàn tác** cho tới khi có [P-A81](P-A81-hoan-tac-khoi-phuc-quyen.md); không dùng `lib_volume_delete`, vì Quyển đã rỗng thì lệnh đó xóa hẳn Quyển.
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

- [x] Ca lõi đỏ cho số Chương, sửa truy vấn
- [x] Nguồn thật cho trang, phân trang và lọc
- [x] Khôi phục, Hoàn tác, các tình huống lỗi
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu qua lệnh thật của lõi: 4, 5, 6; Quyển có Chương loại đánh số riêng xen giữa; hai Chương lưu trữ ở hai lượt; Chương ngoài lượt đổi chỗ sau đó.
- [x] 60 mục: ba trang, không sót, không trùng; đang lọc mà mục cuối trang được khôi phục thì focus sang mục kế.
- [x] Khôi phục từng loại qua đúng lệnh; Chương mà Quyển cũ còn ở Lưu trữ thì hỏi nơi đặt.
- [x] Lọc «Chương», khôi phục Chương đi cùng một Quyển không có trong trang: hộp hỏi vẫn mở đúng Quyển.
- [x] Tắt Wiki, 24 mục mới nhất đều là hồ sơ: trang 1 vẫn đủ mục loại khác.
- [x] Mất kết nối giữa lượt rồi Thử lại: một lần ghi. Rời màn khi lệnh đang chạy: báo đúng một lần.
- [x] App thật có mục Lưu trữ trong Thư viện, không có nút Xóa vĩnh viễn, không có dữ liệu mẫu.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1081 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Lưu trữ Chương hoặc bản thảo từ trang Truyện (chờ menu của [P-E11](P-E11-gom-chuong-va-nhan-chuong.md)); xóa vĩnh viễn; tìm theo tên ở lõi.

## Bàn giao

- **Đã đọc:** 12/12. Đọc thêm: báo cáo mô phỏng #1024; `review-queue/live-list.ts`, `LiveQueue.svelte` (khuôn đọc theo con trỏ); `sample-commands.ts` (cầu mẫu).
- **Đã xong:** Lõi đếm số theo lượt, vẫn một câu SQL: 4, 5, 6. Thư viện › Lưu trữ đọc kho thật theo con trỏ, lọc ở lõi, khôi phục đủ sáu loại, Hoàn tác trừ Quyển. `op_id` nằm sẵn trong lệnh, nên Thử lại hay bấm lại đúng hàng đó đều là một lượt ghi. Màn mẫu là `archive-sample`.
- **Kiểm:** `archive_numbers.rs` 6 ca: 5 đỏ trên mã cũ (4, 4, 4), 1 hồi quy (hai lượt riêng). `archive-live.spec.js` 33 ca; `archive.spec.js` 49 ca chỉ đổi ID. Kết quả bộ đầy đủ ở thân PR.
- **Ngoài Phạm vi sửa:** một kỳ vọng ở `src-tauri/src/tests.rs` (`archive_ipc_names`), cùng lý do với `names_11_13`: Chương thứ hai của lượt từ 1 thành 2; hai danh sách tab Thư viện ở `app/tests/feature-views.spec.js` thêm «Lưu trữ». Tách `ArchiveTable`, `ArchiveTools` khỏi `ArchivePage` để hai màn dùng chung.
- **Chỗ lệch bản sao** (A20 `1798123671-83e7`):
  - Không có nút Xóa vĩnh viễn và câu nhắc nó: lõi chưa có lệnh.
  - Thanh trang chỉ có Trước, Sau, «trang 2 / 3»: lõi đọc theo con trỏ.
  - Hộp hỏi nơi đặt bỏ số mục đi kèm, «sau Quyển N» và số Chương: Quyển về trước thì số có thể đổi.
  - Vị trí cũ của hồ sơ, ý tưởng, cảnh chỉ ghi Truyện hoặc «Thư viện».
- **Đã chọn cách hẹp:** «Khôi phục Quyển trước» không có Hoàn tác, vì lượt đó gồm cả Quyển. Dòng «Đang tắt: …» chỉ hiện khi thật có mục bị giấu. Tìm theo tên đọc 200 mục mỗi lượt (trần của lệnh), trang thường 24.
- **Vòng 1:** sửa thứ tự tab ở `feature-views.spec.js` (2 ca đỏ trên `ee3ac220`). Cảnh trên Timeline độc lập khôi phục bằng ngữ cảnh Thư viện, ca đỏ trước. Lấy `main`: bỏ khai báo trùng `tlSceneArchive`, `tlSceneRestore`.
- **Còn mở:** [P-A81](P-A81-hoan-tac-khoi-phuc-quyen.md) gộp thì bật Hoàn tác cho Quyển. Người kiểm trên Windows. Phần hình ở [nợ hình](../phat-trien/no-hinh/P-E20.md).
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** Danh sách của lõi không trả loại Chương, nên Ngoại truyện số 1 hiện «Chương 1» như Chương thường (giống danh sách Chương của trang Truyện). Có thêm tên loại vào `VaultArchiveItem` không?

**Đóng phiếu (TL, 29/12):** PR #1081 đã gộp vào `main` qua PR ghép #1177. TL trả lời: chưa thêm loại Chương, làm cùng lúc với danh sách Chương ở trang Truyện khi có phiếu loại Chương.
