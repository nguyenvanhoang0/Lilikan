# P-B59 · Tạo nháp và danh sách bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, trang Truyện, trang Quyển, Studio; [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02, UX-12 của PR #532 (rà soát app 21/12 20:44, #521). Sửa 22/12 (TL) theo mô phỏng #591, chốt trên PR đó 20:25: ngôn ngữ do lõi điền (P-A59), cỡ trang bản thảo, hàng tab Thư viện, kho trống, chỗ đặt danh sách, kho chỉ đọc; bỏ P-B57 khỏi Cần có trước.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #591 đã duyệt 22/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-A59](P-A59-ngon-ngu-va-quyen-cua-ban-thao.md) đã gộp 23/12 #622; [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md) đã gộp 22/12 #582); **Mở khóa** [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)

## Mục lục đọc

**7 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B59`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 1–225 | 1–225 | 797 |
| 2 | `docs/thiet-ke/bang/B1-Thu-vien.dc.html` | dòng 157–191 | 157–191 | 379 |
| 3 | `docs/thiet-ke/van-ban/Trang-thai.md` | 1 · Kho trống (Thư viện) | 7–13 | 57 |
| 4 | `src-tauri/src/editor.rs` | toàn tệp | 1–203 | 753 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 102–123 | 102–123 | 99 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 14–70 | 14–70 | 204 |
| 7 | `app/src/app/router.ts` | dòng 16–29 | 16–29 | 114 |

## Mục tiêu

Kho mới, chưa có Truyện: tác giả bấm «Tạo nháp» hoặc Ctrl+N là vào ngay vùng viết, gõ được luôn, không qua biểu mẫu. Viết «Chiều nay nước lên…», về Thư viện: mục «Bản thảo · 1» có dòng mang chữ đầu của bài, bấm vào mở lại đúng chỗ đang viết.

## Phạm vi sửa

`src-tauri/src/editor.rs`, `library.rs`, `main.rs` (đăng ký `ed_doc_create`, `lib_draft_list`), `app/src/lib/features/library/`, `app/src/app/` (phím Ctrl+N, Studio), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Nút «+ Tạo nháp»** ở Thư viện, cả khi kho trống; đứng trước «Truyện mới». Ở trang Truyện và trang Quyển là «+ Bản thảo», tạo ngay trong Truyện hoặc Quyển đó. Ctrl+N ở mọi màn, kể cả trang Truyện và trang Quyển, tạo bản thảo độc lập ở Thư viện; đang ở Studio thì đi qua cổng kết phiên (17 §5.2) **trước**, đạt rồi mới tạo, để lưu lỗi không để lại bản trống thừa.
- **Lệnh:** `ed_doc_create` với `doc_kind: "prose"`, `title` trống, `language_tag` trống (lõi tự lấy ngôn ngữ của chỗ chứa, P-A59; giao diện không gửi `"vi"`), `volume_id` khi ở trang Quyển; ngữ cảnh Thư viện lấy từ `library_context_id` của `lib_shelf_list`; ở trang Truyện và trang Quyển, `context_id` là ngữ cảnh chính của Truyện, như `lib_draft_list` của trang đó. Trống (kho chỉ đọc chưa có phạm vi) thì khóa nút kèm lý do. Đã có bản thảo trống thì lõi mở lại bản đó (`reused`), giao diện mở thẳng, không báo lỗi. Mở Studio bằng `doc_id` của kết quả, không bằng `op_id`: hai ID chỉ trùng ở lượt tạo mới.
- **Kho chỉ đọc:** nút và Ctrl+N bị khóa theo trạng thái chỉ đọc của kho, kể cả khi `library_context_id` có giá trị, kèm câu giải thích đọc được bằng trình đọc màn hình. Kho chuyển sang chỉ đọc giữa chừng thì lõi từ chối, hiện lỗi theo danh mục.
- **Danh sách bản thảo:** ở Thư viện là hàng tab dưới nhóm Truyện như bảng B1, chỉ dựng tab «Bản thảo» (ba tab còn lại do phiếu của mô-đun đó thêm, ghi vào Chỗ lệch bản sao); ở trang Truyện là khối «Bản thảo» sau danh sách Quyển và Chương, ở trang Quyển là sau danh sách Chương (bản sao chưa vẽ, ghi vào nợ hình). Mỗi dòng: tên, trống thì chữ đầu của bài in mờ, trống nốt thì «Bản thảo chưa đặt tên»; kèm lần sửa cuối; ở Thư viện thêm dòng phụ «Chưa thuộc Truyện». Mỗi lượt tải `[thu_vien] ban_thao_moi_lan` dòng (10), gửi rõ `limit` cho `lib_draft_list`; còn nữa thì có «Hiện thêm», mỗi lần tải thêm bấy nhiêu.
- **Kho trống:** tiêu đề hai dòng «Chưa có gì trong Thư viện.» và «Viết câu đầu tiên đi.», nút «Tạo nháp» là nút chính. «Nhập dự án» chỉ dựng khi app đã có đường nhập thật; chưa có thì ghi vào Chỗ lệch bản sao. Có bản thảo mà chưa có Truyện thì không còn hiện màn «Chưa có gì trong Thư viện».
- **Đầu Studio** với bản thảo chưa đặt tên: hiện mờ chữ sẽ dùng làm tên; đổi tên tại chỗ bằng thành phần của [P-B57](P-B57-doi-ten-tai-cho.md) (đã gộp #600). Đường quay lại về đúng nơi mở: Thư viện, Truyện hoặc Quyển.
- Viết tiếp lúc khởi động mở lại được bản thảo độc lập như mở Chương.

## Miền hỗ trợ

MHT-03 (gồm `vault.read_only`), MHT-06, MHT-12.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Lệnh ở adapter
- [x] Nút, phím và ba danh sách
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu trên kho mới; đếm thao tác từ lúc mở app tới chữ đầu tiên: một lần bấm.
- [x] Bấm Tạo nháp hai lần khi bản đầu còn trống: mở lại cùng Doc, danh sách có một mục.
- [x] Bản thảo tạo ở Quyển 2 chỉ có ở khối Bản thảo của Quyển 2.
- [x] Ctrl+N khi đang viết và còn chữ chưa lưu: lưu xong mới chuyển; lưu lỗi thì ở lại, giữ chữ.
- [x] Đóng app khi đang viết bản thảo độc lập, mở lại: vào đúng bản thảo, đúng đoạn.
- [x] Bộ ghi phiên nhận phiên viết trên bản thảo độc lập của Thư viện mà không lỗi (bản thảo trong Quyển thuộc P-A59).
- [x] Kho chỉ đọc đã có Thư viện: nút và Ctrl+N bị khóa, có câu giải thích, không gọi lệnh.
- [x] 25 bản thảo: hiện 10, «Hiện thêm» ra 20 rồi 25.
- [x] Từ trang Truyện, trang Quyển mở bản thảo: nút quay lại về đúng trang đó.
- [x] Ca B03-3 cũ của màn kho trống sửa theo tiêu đề mới.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows; Ctrl+N không mở cửa sổ mới của WebView2.

## Không làm

Đưa vào Truyện và Tạo Chương ([P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)); lọc và sắp xếp bản thảo; Lưu trữ, xóa bản thảo; dàn ý, tư liệu.

## Bàn giao

- **Đã đọc:** 7/7 mục phiếu, đủ mục của bước. Đọc thêm: mô phỏng #591; `App.svelte`, `StudioPage.svelte`, `StoryPage.svelte`, `VolumePage.svelte`, `writing-session.ts`, `sample-commands.ts` (chỗ nối); `create_doc_in_transaction` của N3 (gửi lại, mở lại bản trống).
- **Đã xong:** hai lệnh `ed_doc_create`, `lib_draft_list` ở adapter và bản mẫu; nút tạo ở ba trang; Ctrl+N ở mọi màn; ba danh sách; màn kho trống; đầu Studio in mờ chữ đầu của bài; nút quay lại về Truyện hoặc Quyển đã mở, còn sau khi tải lại trang.
- **Ca đỏ trên mã cũ:** 18/18 ca `app/tests/drafts.spec.js`. Ba ca Rust ở `src-tauri/src/tests/drafts.rs` gọi lệnh chưa đăng ký trên mã cũ; không chạy riêng trên mã cũ.
- **Kiểm:** Playwright 615 ca (18 ca mới): 604 đạt ở lượt đủ; 3 ca cũ sửa kỳ vọng và 8 ca `scrollbar` (chỉ đúng Chromium có sẵn) đạt khi chạy lại. `cargo test`: 3 ca `rebuild_faults` đỏ vì chạy bằng root, đạt 8/8 bằng người dùng thường; các ca khác đạt. `fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_*.py`, `pnpm run check`, `lint`, `format:check`, `build`, `node --test` 158 ca đạt. CI xem trên PR.
- **Chỗ lệch bản sao** (B1, Trang-thai, canvas `1797939879-0320`):
  - Dải tab chỉ có «Bản thảo»; Wiki, Ý tưởng, Timeline chờ phiếu của mô-đun. Số đếm nằm trong nhãn («Bản thảo · 2»), tab chưa có biểu tượng.
  - Dòng bản thảo chưa có ✎, nhãn «Nháp» (chốt ở #591) và nút «Đưa vào Truyện» (P-B60).
  - «Ctrl+N» đứng cạnh nút, không nằm trong nút, vì `Button` chung chỉ nhận chữ.
  - «Nhập dự án» chưa dựng: app chưa có đường nhập. Kho trống có thêm «Truyện mới» sau «Tạo nháp», theo Hợp đồng.
  - Khối «Bản thảo» ở trang Truyện, trang Quyển không có hình trong bản sao.
- **Ngoài Phạm vi sửa:** `app/src/lib/shell/LibraryGroups.svelte` nhận tab Bản thảo, để cùng một dải với các tab sau; một dòng nợ hình; ảnh ở `app/screenshots/P-B59/`. Sáu ca cũ đổi theo hành vi mới: `library.spec.js` B03-2 (bỏ điều kiểm «chưa có danh sách bản thảo»), B03-3; `rename.spec.js` tên bản thảo xóa trống; `feature-views.spec.js` hai ca dải tab; `story-volumes.spec.js` thứ tự Tab.
- **Còn mở:**
  - Người kiểm: Ctrl+N trên WebView2, Telex và VNI thật lúc bấm Ctrl+N (mới thử bằng sự kiện ghép chữ giả lập).
  - Kệ hiện sau khi đọc xong lượt bản thảo đầu (thêm một lệnh đọc), để kho trống không nháy và vị trí cuộn trả đúng.
  - #609 (P-B75) cũng sửa `StudioPage.svelte`: PR gộp sau lấy `main`.
- **Tiêu hao:** % hạn mức không đọc được từ phiên; 1 phiên.

**Câu hỏi cho TL:**
1. Nút quay lại về đúng nơi mở chỉ áp cho bản thảo. Chương mở từ trang Truyện vẫn về Thư viện như cũ, vì phiếu chỉ nói bản thảo. Có đổi cả Chương không?
2. Mở lại app vào thẳng bản thảo của một Truyện thì không còn «nơi mở», nên nút quay lại về Thư viện. Giữ vậy không?
3. Lần sửa cuối ghi «Hôm nay», «Hôm qua», «3 ngày trước»; từ 7 ngày trở đi ghi ngày. Phiếu chưa nói cách ghi. Được không?
