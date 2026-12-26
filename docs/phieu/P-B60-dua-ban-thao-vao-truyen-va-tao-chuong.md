# P-B60 · Đưa bản thảo vào Truyện và Tạo Chương từ bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, trang Truyện, trang Quyển, Studio.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02, UX-12 của PR #532 (rà soát app 21/12 20:44, #521). Sửa 23/12 (TL) theo mô phỏng #698, chủ dự án đồng ý 22:07: adapter trả quyền sửa trước khi dời, vị trí Chương theo lõi, ca qua lệnh thật. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: Chương mới ở Quyển còn trống; dòng của `editor.rs` sau #672. Sửa 24/12 (TL) theo mô phỏng #733, chủ dự án đồng ý 14:18: xóa bản giữ quyền và đổi đích sao lưu sau khi dời, giữ nguyên tên bản thảo, đọc lại danh sách, nơi quay lại, đổi đích cũ khi nhận tuyến.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #733 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md) đã gộp 24/12 #672; [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) đã gộp 23/12 #604); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B60`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Đưa «Cảnh đoàn tụ (nháp)» vào Truyện | 124–129 | 21 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Tạo Chương từ «Cảnh đoàn tụ (nháp)» | 130–139 | 99 |
| 3 | `docs/thiet-ke/van-ban/Trang-thai.md` | 5 · Đưa bản thảo vào Truyện: Dời, Sao chép hoặc Liên kết trích dẫn | 41–52 | 121 |
| 4 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 1–120 | 1–120 | 357 |
| 5 | `src-tauri/src/editor.rs` | dòng 73–136 | 73–136 | 264 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 30–82 | 30–82 | 253 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 157–288 | 157–288 | 472 |
| 8 | `app/src/lib/ui/overlay/Dropdown.svelte` | dòng 1–60 | 1–60 | 265 |
| 9 | `app/src/lib/shell/toast.ts` | dòng 1–45 | 1–45 | 240 |
| 10 | `docs/thiet-ke/bang/A21-Cau-truc-Truyen.dc.html` | dòng 560–602 | 560–602 | 838 |
| 11 | `src-tauri/src/backup/automatic.rs` | dòng 224–252 | 224–252 | 101 |
| 12 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 100–140 | 100–140 | 164 |
| 13 | `app/src/lib/features/library/DraftList.svelte` | dòng 25–86 | 25–86 | 217 |
| 14 | `app/src/app/App.svelte` | dòng 354–401 | 354–401 | 210 |

## Mục tiêu

Ở Thư viện, dòng «Cảnh đoàn tụ (nháp)» có nút «Đưa vào Truyện…». Chọn «Mùa gió chướng», Quyển 2, xem trước, bấm «Dời vào Quyển 2»: dòng rời Thư viện và có ở khối Bản thảo của Quyển 2. Ở đó bấm «Tạo Chương từ bản thảo…», xem «Cảnh đoàn tụ (nháp) → Chương 13», xác nhận: có Chương 13, mở ra đúng bài, đủ lịch sử.

## Phạm vi sửa

`src-tauri/src/library.rs`, `editor.rs` (trả quyền sửa), `backup/automatic.rs` (đổi đích đã viết), `main.rs` (đăng ký `lib_draft_move`, `lib_draft_to_chapter`), `src-tauri/src/tests/`, `app/src/lib/features/library/`, `app/src/app/StudioPage.svelte` (hai lệnh trong menu ⋯), `app/src/app/App.svelte` (đường mở lại Doc), `app/src/lib/shell/toast.ts` và `Toast.svelte` (nút «Mở»), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Hộp hai bước** theo A21 §3: bước 1 chọn nơi nhận, bước 2 xem trước; chỉ bước 2 mới ghi. Dựng cùng cấu trúc với `MoveSteps.svelte` của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) (đã gộp 24/12, #717; không import chéo thư mục, RG-06). Chọn Truyện bằng `Picker` có ô lọc; Quyển và Vị trí dùng `Dropdown`, vì `Picker` tự xếp theo chữ cái («Chương 10» trước «Chương 2»); nơi nhận gồm «Bản thảo của Truyện» và từng Quyển. Kho chưa có Truyện thì bước 1 có nút «Truyện mới», tạo xong chọn sẵn; Truyện được ghi ngay và còn lại nếu sau đó tác giả Hủy.
- **V0 chỉ có Dời.** Không hiện Sao chép và Liên kết trích dẫn, vì lõi chưa có; không để nút chết. Bước 2 ghi rõ: «Giữ nguyên ID, lịch sử và liên kết. Không còn ở Thư viện. Chưa thành Chương.»
- **Tạo Chương từ bản thảo…** có ở dòng bản thảo của Truyện, Quyển và menu ⋯ của Studio khi tài liệu là bản thảo. Bước 1 chọn Quyển hoặc ngoài Quyển và vị trí: «Cuối …» (mặc định) hoặc «Sau Chương X». Lõi chưa có mốc «trước Chương X», nên không vẽ lựa chọn «Đầu Quyển»; muốn lên đầu thì dời Chương sau đó. «Chương ngoài Quyển» đặt sau Chương ngoài Quyển cuối cùng, đúng như lõi (khác P-B79 đặt cuối Truyện): Truyện có Chương 3 ngoài Quyển rồi Quyển 2 gồm Chương 4–31 thì Chương mới là số 4; xem trước tính đúng số này. **Quyển đích, hoặc ngoài Quyển, chưa có Chương nào** thì lõi đặt sau Chương cuối của cả Truyện (`placement_key`, `n2_library/drafts.rs`), kể cả khi Quyển đó đứng giữa Truyện; xem trước nêu đúng số ấy. Bước 2 nêu số Chương mới và số Chương khác đổi số. Lõi chép **nguyên tên** bản thảo, không bỏ đuôi «(nháp)» (bản sao có bỏ, ghi Chỗ lệch); bản thảo chưa đặt tên thì hiện «Chưa đặt tên → Chương 13», không lấy chữ đầu bài làm tên. Từ bản thảo độc lập thì hộp dời vào Truyện trước, xong hỏi tiếp «Tạo Chương luôn», không ghép hai lệnh ngầm.
- **Trả quyền sửa ở adapter:** app chỉ trả quyền của khung chính khi mở Doc khác, nên viết xong, về Thư viện rồi dời ngay sẽ nhận `conflict.edit_rights`. `lib_draft_move` ở adapter tự trả quyền khi khung chính đang giữ **đúng** Doc cần dời, rồi mới gọi lõi; lệnh lỗi thì nhận lại quyền ở đích cũ, như `acquire` trong `editor.rs`. Dời đạt thì **xóa bản giữ quyền** ở adapter (nếu không lần mở Doc kế gọi trả quyền bằng mã đã hết) và **đổi đích cũ trong danh sách «đã viết» của sao lưu tự động** sang ngữ cảnh mới; thiếu bước này thì khi rời Studio, Doc bị xếp nhầm là «mục Thư viện», sao lưu lỗi `notfound.object` còn Truyện không được sao lưu. Phạm vi đã xếp hàng trước khi dời có thể lỗi một lần, ghi hạn chế. Không thêm tên lệnh, không đổi lõi. Giao diện bảo đảm đã qua cổng kết phiên trước khi gọi.
- **Bản thảo đã thuộc Truyện:** không hiện «Dời vào Truyện…», vì lõi chỉ nhận nguồn ở Thư viện. «Dời sang Quyển khác…» và Hoàn tác của bản sao chưa có lệnh, ghi Chỗ lệch.
- **Đang viết chính bản thảo đó:** chốt tên đang sửa (`finishTitleEdits`), đi qua cổng kết phiên, trả quyền sửa, gọi lệnh, rồi mở lại cùng Doc ở ngữ cảnh mới, đúng vị trí con trỏ. Lệnh lỗi thì mở lại ở chỗ cũ, chữ còn đủ. Dời xong thì nút quay lại về Truyện hoặc Quyển vừa nhận, không về Thư viện.
- **Dữ liệu đổi giữa hai bước** (Quyển vừa bị xóa, bản thảo đã thành Chương): đọc lại đích ngay trước khi ghi, khác lúc xem trước thì hiện dải «Vị trí kể đã đổi» và «Xem trước lại», không ghi dở. Lệnh không nhận mốc kỳ vọng nên lõi không báo giúp. Lỗi có `reason_key = "in_use"` thì đổi mã mô-đun ở `field` thành tên hiển thị, nói bản thảo còn gắn với phần nào.
- Danh sách bản thảo ở Thư viện chỉ đọc một lần (`readDrafts`): dời xong đọc lại từ lượt đầu và bỏ các dòng đã «Hiện thêm», nếu không thì trùng khóa.
- Xong thì focus về dòng kề bên, thông báo có nút «Mở» tới nơi mới. Lỗi giữ hộp mở; thử lại gửi cùng `op_id`, đổi lựa chọn thì `op_id` mới. Mọi nơi còn giữ đích cũ ở Thư viện (nút Viết, lịch sử lùi, gợi ý tìm) chuyển sang ngữ cảnh mới của Doc: vỏ nhớ «Doc → ngữ cảnh mới» trong phiên và đổi đích **khi nhận tuyến**, không sửa từng mục lịch sử. Tải lại trang thì mục cũ không mở được, chấp nhận.

## Miền hỗ trợ

MHT-03, MHT-06.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Lệnh ở adapter
- [x] Hộp hai bước và các lối vào
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu từ Thư viện và từ Studio.
- [x] **Bốn ca Rust qua lệnh thật của adapter** (bộ Playwright chạy trên bản mẫu nên không bắt được): (1) mở bản thảo, lưu, dời ngay, mở lại ở ngữ cảnh mới và lưu được; (2) đang mở Doc khác thì quyền của Doc đó còn nguyên; (3) dời lỗi thì vẫn lưu tiếp được ở chỗ cũ; (4) lưu ở Thư viện, dời, rời Studio: sao lưu tự động ghi phạm vi Truyện, không báo lỗi. Ca (1) đỏ khi chưa có bước trả quyền, ca (4) đỏ khi chưa đổi đích.
- [x] Kho có 12 bản thảo, đã bấm «Hiện thêm», dời một dòng ở lượt đầu: danh sách đúng, không lỗi trùng khóa.
- [x] Dời xong, bấm nút Viết và lùi lịch sử: vào đúng bài ở ngữ cảnh mới.
- [x] Hủy ở bước 1, bước 2 khi chưa bấm «Truyện mới»: không lệnh nào được gọi.
- [x] Dời khi còn chữ chưa lưu: chữ có mặt ở nơi mới; lưu lỗi thì không dời.
- [x] Quyển đích bị xóa sau bước 1: có «Xem trước lại», không ghi.
- [x] Chỉ dùng bàn phím đi hết hai luồng.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #767, duyệt vòng 2 Đạt ở `a6385ee`; bản lấy `main` `d345a3a` chỉ giữ cả hai bên, TL đối chiếu 25/12; CI xanh, gộp `50791c5` 25/12)
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Sao chép, Liên kết trích dẫn, kéo thả, gộp nhiều bản thảo, hoàn tác lượt dời.

## Bàn giao

- **Trạng thái:** vòng 2 Đạt cả mã lẫn hình (24/12, commit `a6385ee`); đã lấy `main` có #797 theo yêu cầu của lượt duyệt, đã gộp 25/12. PR #767.
- **Đã đọc:** 14/14. Đọc thêm: `App.svelte`, `StudioPage.svelte`, `LibraryPage.svelte`, `StoryPage.svelte`, `VolumePage.svelte`, `MoveSteps.svelte`, `MoveDialog.svelte`, `read_chapters` (`n2_library/chapter.rs`, cách lõi đánh số).
- **Chỗ chính:** `DraftSteps.svelte` (khung hai bước), `DraftMoveDialog.svelte`, `DraftChapterDialog.svelte`, `draft-moves.ts` (số Chương, `op_id`, câu lỗi). `App.svelte` giữ hộp, cổng kết phiên và bản đồ «Doc → ngữ cảnh mới» (`settle`, áp khi nhận tuyến). Rust: `with_released_rights` (`editor.rs`), `AutomaticBackup::note_moved`.
- **Kiểm:** bộ kiểm đầy đủ đạt trên Linux: `fmt`, `clippy`, `cargo test` cả lõi, các `kiem_*.py` và `check_*.py`, `check`, `lint`, `build`, Node, Playwright 997 ca (8 ca `scrollbar.spec.js` chạy riêng từ bản tạm chỉ đường dẫn Chromium). Ba ca `rebuild_faults` của lõi về chỉ mục chỉ đọc hỏng khi chạy bằng root, đạt khi chạy bằng người dùng thường; lõi không đổi. `app/tests/draft-move.spec.js` 27 ca. Đỏ khi gỡ phần sửa: B60-2 (không dựng lại danh sách), B60-3 (không đổi đích cũ); Rust ca 1, ca 4.
- **Cách hiểu đã chọn:** «Tạo Chương luôn» chỉ hỏi khi bấm «Tạo Chương…» trên bản thảo độc lập trong Studio. Dời từ Studio thì bài đã mở sẵn ở chỗ mới, nên thông báo không có nút «Mở». Kho có đúng một Truyện thì chọn sẵn.
- **Chỗ lệch bản sao:** không có «Cách đưa» (V0 chỉ Dời), «Dời sang Quyển khác…», Hoàn tác; hộp dời thêm bước xem trước; Tạo Chương tách ô Quyển và ô Vị trí, vì Vị trí liệt kê từng Chương; giữ nguyên «(nháp)»; bỏ câu «Tên tab đổi theo Chương» vì chưa có tab; tiêu đề đứng trên dòng bước và đường dẫn (A21: bước, đường dẫn, tiêu đề), vì đầu hộp là của `Dialog` dùng chung.
- **Sửa vòng 1:** mất kết quả lệnh rồi bấm Hủy thì danh sách bản thảo ở Thư viện đọc lại; hộp Tạo Chương có cùng lỗi nên trang Truyện, trang Quyển cũng đọc lại. Theo A21: bước 1 của Tạo Chương ghi «1 · Nơi nhận»; dòng «Vị trí» nêu Quyển và Chương đứng trước; ô «Truyện» rộng bằng ô «Nơi nhận». Nợ hình chuyển sang `docs/phat-trien/no-hinh/P-B60.md` theo Quyết định TL 24/12. Ca B60-10, B60-11 và năm ca B60-9 đỏ trên mã vòng 1. Ảnh chụp ở `app/screenshots/P-B60/`.
- **Lấy `main` sau vòng 2:** xung đột ở `commands.ts`, `library-adapter.ts`, `src-tauri/src/library.rs` đều là hai bên cùng thêm dòng cạnh nhau (lệnh ảnh bìa, `fill_wiki_defaults`); giữ cả hai, không đổi hành vi của phiếu.
- **Hạn chế:** phạm vi đã xếp hàng sao lưu trước khi dời có thể lỗi một lần. Số xem trước chỉ đếm Chương loại mặc định; loại khác cùng đánh số vào mạch chính chưa có chỗ tạo ở V0. Dời từ Studio đã ghi xong mà mất kết quả, rồi bấm Hủy thay vì «Thử lại»: Studio báo không tìm thấy, mở lại bài từ Truyện. Cũng ca đó ở Thư viện: danh sách đúng, nhưng nút Viết và lịch sử lùi còn trỏ chỗ cũ tới khi mở bài từ Truyện.
- **Môi trường:** `setup_env.sh` dừng ở bước tải Chromium; chạy Playwright bằng cấu hình tạm ngoài git trỏ `/opt/pw-browsers/chromium`.
- **Còn mở:** Người kiểm trên Windows; phần hình ở nợ hình.
- **Tiêu hao:** 2 phiên, phiên này khoảng 260k ngữ cảnh (ước tính, vượt mốc 150k), không đo được % hạn mức.

**Câu hỏi cho chủ dự án:** Không có.
