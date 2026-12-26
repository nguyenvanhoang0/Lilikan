# P-E08 · Số Chương báo trước đúng trên kho thật; báo khi Quyển trống còn lại

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** hộp Tạo chương từ bản thảo ([P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)), hộp Dời Chương của [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md).
- **Bản sửa của** Không có. Lượt duyệt #870: `draft-moves.ts` đếm Chương có loại `chapter`, còn lõi ghi loại `main`; và câu 2 về Quyển trống ở lại sau khi Hủy. TL đã đối chiếu: loại dựng sẵn của lõi là `main`, cầu mẫu ghi `chapter` nên mọi ca Playwright vẫn xanh. chủ dự án đồng ý 25/12 21:22. Sửa 26/12 (TL) theo mô phỏng #910, chủ dự án đồng ý 08:30: chỗ đặt hằng, thông báo khi đóng hộp, cách kiểm Quyển còn trống.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #910 đã duyệt 26/12 · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-E02](P-E02-tao-quyen-va-doi-chuong-that.md) đã gộp #870); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E08`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/draft-moves.ts` | dòng 72–112 | 72–112 | 227 |
| 2 | `app/src/lib/bridge/sample-commands.ts` | dòng 229–244 | 229–244 | 39 |
| 3 | `app/src/lib/bridge/sample-commands.ts` | dòng 810–857 | 810–857 | 156 |
| 4 | `app/src/lib/bridge/sample-commands.ts` | dòng 1057–1074 | 1057–1074 | 58 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 157–165 | 157–165 | 28 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 491–518 | 491–518 | 200 |
| 7 | `app/src/lib/shell/toast.ts` | dòng 1–35 | 1–35 | 219 |
| 8 | `app/tests/draft-move.spec.js` | dòng 600–645 | 600–645 | 225 |
| 9 | `app/tests/export-markdown.spec.js` | dòng 55–75 | 55–75 | 54 |
| 10 | `app/src/lib/features/structure/live-moves.ts` | dòng 1–203 | 1–203 | 882 |
| 11 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 140–241 | 140–241 | 319 |

## Mục tiêu

Trong app thật, Truyện có mười hai Chương. Tác giả chọn «Tạo chương từ bản thảo», đặt sau Chương 5: hộp báo đây sẽ là Chương 6 và bảy Chương sau tăng một số, đúng như kết quả sau khi tạo. Hiện nay app thật không nhận ra Chương nào nên luôn báo Chương 1.

Ở hộp Dời Chương, tác giả chọn «+ Quyển mới…», máy bận nên hết hạn chờ, rồi bấm Hủy: app báo «Quyển vừa tạo vẫn còn trong Truyện, chưa có Chương nào.», kèm chỗ mở Quyển đó.

## Phạm vi sửa

`app/src/lib/features/library/draft-moves.ts`, `app/src/lib/features/structure/` (`live-moves.ts`, hộp Dời, `vi.json`), cầu mẫu `app/src/lib/bridge/sample-commands.ts`, `app/tests/` và bộ thử Node. Không đổi Rust, không lệnh mới.

**Thiết kế:** `docs/thiet-ke/bang/` A21 mục 1. Khung tạm; chỉ thêm một câu báo bằng thông báo chung.

## Hợp đồng

- **Loại Chương thường** là loại dựng sẵn `main` của lõi. Dùng một hằng `MAIN_CHAPTER_KIND` đặt ở `app/src/lib/bridge/` (để `bridge/` không import ngược `features/`), không thêm vào `danh_muc_ma.toml`; không dùng `KIND.chapter` (đó là loại **đối tượng**). Rà mọi chỗ khác so `kind_id` với `KIND.chapter` trong `app/`, sửa cùng, liệt kê ở Bàn giao.
- **Cầu mẫu** trả `main` như lõi, ở mọi chỗ tạo và đánh số Chương. Dữ liệu thử ghi cứng `kind_id: "chapter"` trong `app/tests/` đổi theo.
- **Quyển còn lại:** hộp đóng khi Quyển do hộp này tạo vẫn còn và chưa có Chương thì hiện thông báo. **Không** tự xóa, vì lượt dời hết hạn chờ có thể đã ghi. Chương đã vào Quyển đó thì không báo. Lúc đóng hộp phải **đọc lại** từ kho, không dựa vào danh sách cũ trên màn; đọc lại cũng lỗi thì không báo, vì không chắc Quyển còn trống. Quyển đã có từ trước (`reused`) thì không báo.
- Thông báo có nút mở Quyển, dùng địa chỉ sẵn có `#/story/<id>/volume/<id>` ở `router.ts`; không cần thêm prop cho trang.
- Lỗi khác hết hạn chờ mà Quyển còn lại (`volume_left`) cũng dùng câu này khi đóng hộp; câu đã có trong hộp giữ nguyên.

## Miền hỗ trợ

- Trong miền: 3.000 Chương, 100 Quyển; MHT-06.
- Ngoài miền: Chương loại tự đặt (đánh số riêng, chưa có chỗ tạo).

## Tiến độ

- [x] Ca đỏ: cầu mẫu trả `main`
- [x] Số Chương, Quyển còn lại
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Đổi cầu mẫu sang `main` trước: ca đếm số của hộp Tạo chương đỏ, sửa xong thì xanh.
- [x] Truyện còn trống, đặt ở giữa, ở cuối, trong Quyển trống (chưa có chỗ chèn trước Chương 1): số báo trước bằng số sau khi tạo.
- [x] Hết hạn chờ rồi Hủy: có câu báo; hết hạn chờ nhưng lõi đã dời xong: không báo.
- [x] Hủy khi chưa tạo Quyển nào: không báo. Đọc lại lỗi: không báo.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** trên Windows, tạo Chương từ bản thảo vào giữa một Truyện có sẵn nhiều Chương, số báo trước đúng. (chờ người kiểm)

## Không làm

Vẽ danh sách rút gọn cho 3.000 Chương trong một chỗ chứa (chủ dự án chấp nhận 25/12).

## Bàn giao

- **Đã đọc 12/12 mục bước + 11/11 mục phiếu**, ma-ts 1/1. Đọc thêm A21 §1, phiên bản trong README thiết kế, mẫu nợ hình và PR để đối chiếu quyết định. Tra SO_HUU, danh mục, tham số, lỗi và lệnh để kiểm phạm vi. Xem router.ts, story-reader.svelte.ts, library-adapter.ts và luồng đóng ChapterPanel, MoveDialog, MoveSteps để kiểm điều hướng, đọc lại và thứ tự đóng. Xem các đoạn thử và móc IPC để dựng ca.
- **Đã xong** Cùng dùng MAIN_CHAPTER_KIND trong draft-moves.ts và sample-commands.ts (khởi tạo, tạo, dùng lại, chuyển bản thảo). Không còn so kind_id với KIND.chapter. Đóng hộp đọc lại Quyển do lượt này tạo, chỉ báo khi còn trống, mở đúng Quyển. Không xóa khi Hủy.
- **Chỗ lệch bản sao** A21 mục 1 `1798123671-83e7` giữ cây hai bước, vị trí, kiểu chữ và token. Sau khi đóng thêm câu và nút Mở Quyển bằng Toast theo hợp đồng. Không có kích thước mới. [Ảnh](../../app/tests/screenshots/P-E08) · [Nợ hình](../phat-trien/no-hinh/P-E08.md).
- **Kiểm** Đỏ thật khi dùng main và Hủy sau hết hạn hoặc dọn lỗi. Truyện trống, đọc lỗi, chưa tạo và đã dời là hồi quy xanh. Đạt 11/11 trọng tâm, quick_check 6/6, fmt, 5 lệnh Python, 3 lệnh pnpm, Node 371/371. Playwright Chromium 156 đạt 80/81 trong ba tệp liên quan.
- **Còn mở** export-markdown.spec.js:416 mất focus cả trên main c4cb8212. CDN Chromium trả 403. Clippy và cargo test thiếu glib-2.0.pc, máy không có sudo. CI xem #935. Windows chờ người kiểm.
- **Tiêu hao** 1 phiên. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo.
- **Câu hỏi cho chủ dự án** Không có.
