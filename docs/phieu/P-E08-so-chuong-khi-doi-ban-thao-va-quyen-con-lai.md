# P-E08 · Số Chương báo trước đúng trên kho thật; báo khi Quyển trống còn lại

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** hộp Tạo chương từ bản thảo ([P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)), hộp Dời Chương của [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md).
- **Bản sửa của** Không có. Lượt duyệt #870: `draft-moves.ts` đếm Chương có loại `chapter`, còn lõi ghi loại `main`; và câu 2 về Quyển trống ở lại sau khi Hủy. TL đã đối chiếu: loại dựng sẵn của lõi là `main`, cầu mẫu ghi `chapter` nên mọi ca Playwright vẫn xanh. chủ dự án đồng ý 25/12 21:22. Sửa 26/12 (TL) theo mô phỏng #910, chủ dự án đồng ý 08:30: chỗ đặt hằng, thông báo khi đóng hộp, cách kiểm Quyển còn trống.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #910 đã duyệt 26/12 · **Trạng thái** xong · **Nhận** linhLan22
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
  - Hà duyệt vòng 2 Đạt trên `907532a2`, CI xanh; gộp #935 ngày 26/12 theo lệnh chủ dự án 22:41. TL ghép thử cùng #939: Node 371/371, 126 ca Playwright đạt.
- [ ] **Người kiểm:** trên Windows, tạo Chương từ bản thảo vào giữa một Truyện có sẵn nhiều Chương, số báo trước đúng. (chờ người kiểm)

## Không làm

Vẽ danh sách rút gọn cho 3.000 Chương trong một chỗ chứa (chủ dự án chấp nhận 25/12).

## Bàn giao

- **Đã đọc 6/6 mục bước + 11/11 mục phiếu** khi sửa góp ý. Lúc nhận đã đọc 12/12, 11/11 và ma-ts 1/1. Ngoài mục lục đã đối chiếu A21 §1, phiên bản và mẫu nợ hình, SO_HUU, danh mục, tham số, lỗi, lệnh. Tra volume.rs:91–106 để kiểm ID tạo, MoveSteps, ChapterPanel, undo-toast, Toast, shell/toast, router, story-reader, library-adapter và kiểu ID để kiểm thứ tự đóng, đọc kho, Hoàn tác và điều hướng. Xem móc IPC và bộ thử để tái hiện.
- **Đã xong** draft-moves.ts và sample-commands.ts dùng MAIN_CHAPTER_KIND khi đếm, khởi tạo, tạo, dùng lại và đổi bản thảo. Không còn so kind_id với KIND.chapter. Khi mất phản hồi tạo Quyển, dùng op_id đối chiếu kho lúc đóng. Chỉ báo Quyển mới còn trống, không gửi lại hay xóa. Khi đổi đích thành công, cùng thông báo có Hoàn tác và Mở Quyển.
- **Chỗ lệch bản sao** A21 mục 1 `1798123671-83e7` giữ hai bước và token. Thêm câu và nút Mở Quyển vào Toast theo hợp đồng. [Ảnh](../../app/tests/screenshots/P-E08) · [Nợ hình](../phat-trien/no-hinh/P-E08.md).
- **Kiểm** Trong app, `node_modules/.bin/playwright test -c /tmp/pw.cjs live-structure.spec.js -g 'E08 B'` (Chromium hệ thống) đỏ B1 thiếu thông báo và hai ca B2 thiếu Hoàn tác. Sau sửa 6/6 xanh kể cả hết hạn trước ghi, đọc lỗi, Quyển dùng lại. Lượt live-structure đạt 41/41, sau đó nhóm 6 ca có thêm ca dùng lại. Đạt fmt, 5 bộ Python, 3 lệnh pnpm và Node 371/371.
- **Còn mở** Clippy và cargo test thiếu glib-2.0.pc. Ca focus export-markdown.spec.js:416 cũng lỗi trên main c4cb8212. CI xem #935. Windows chờ người kiểm.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
