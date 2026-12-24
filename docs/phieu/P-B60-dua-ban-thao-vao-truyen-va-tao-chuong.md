# P-B60 · Đưa bản thảo vào Truyện và Tạo Chương từ bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, trang Truyện, trang Quyển, Studio.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02, UX-12 của PR #532 (rà soát app 21/12 20:44, #521). Sửa 23/12 (TL) theo mô phỏng #698, chủ dự án đồng ý 22:07: adapter trả quyền sửa trước khi dời, vị trí Chương theo lõi, ca qua lệnh thật. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: Chương mới ở Quyển còn trống; dòng của `editor.rs` sau #672. Sửa 24/12 (TL) theo mô phỏng #733, chủ dự án đồng ý 14:18: xóa bản giữ quyền và đổi đích sao lưu sau khi dời, giữ nguyên tên bản thảo, đọc lại danh sách, nơi quay lại, đổi đích cũ khi nhận tuyến.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #733 đã duyệt 24/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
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

- [ ] Ca đỏ theo Nghiệm thu
- [x] Lệnh ở adapter
- [ ] Hộp hai bước và các lối vào
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu từ Thư viện và từ Studio.
- [x] **Bốn ca Rust qua lệnh thật của adapter** (bộ Playwright chạy trên bản mẫu nên không bắt được): (1) mở bản thảo, lưu, dời ngay, mở lại ở ngữ cảnh mới và lưu được; (2) đang mở Doc khác thì quyền của Doc đó còn nguyên; (3) dời lỗi thì vẫn lưu tiếp được ở chỗ cũ; (4) lưu ở Thư viện, dời, rời Studio: sao lưu tự động ghi phạm vi Truyện, không báo lỗi. Ca (1) đỏ khi chưa có bước trả quyền, ca (4) đỏ khi chưa đổi đích.
- [ ] Kho có 12 bản thảo, đã bấm «Hiện thêm», dời một dòng ở lượt đầu: danh sách đúng, không lỗi trùng khóa.
- [ ] Dời xong, bấm nút Viết và lùi lịch sử: vào đúng bài ở ngữ cảnh mới.
- [ ] Hủy ở bước 1, bước 2 khi chưa bấm «Truyện mới»: không lệnh nào được gọi.
- [ ] Dời khi còn chữ chưa lưu: chữ có mặt ở nơi mới; lưu lỗi thì không dời.
- [ ] Quyển đích bị xóa sau bước 1: có «Xem trước lại», không ghi.
- [ ] Chỉ dùng bàn phím đi hết hai luồng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Sao chép, Liên kết trích dẫn, kéo thả, gộp nhiều bản thảo, hoàn tác lượt dời.

## Bàn giao

- **Trạng thái:** dừng giữa chừng 24/12, **xong phần Rust, chưa có giao diện**. Vượt mốc 150k token (đo được 216k) lúc đọc màn hiện có.
- **Đã đọc:** 14/14. Đọc thêm: `App.svelte`, `StudioPage.svelte`, `LibraryPage.svelte`, `VolumePage.svelte`, `DraftSection.svelte`, `MoveSteps.svelte`, `MoveDialog.svelte` để tìm điểm nối.
- **Đã làm:** `lib_draft_move`, `lib_draft_to_chapter` đã đăng ký; `with_released_rights` (`editor.rs`) trả quyền, lỗi thì nhận lại; `AutomaticBackup::note_moved` đổi đích đã viết.
- **Kiểm:** `cargo fmt`, `clippy`, `cargo test -p lilikan` 268 đạt, `kiem_tra.py`, `kiem_hop_dong.py`, `check_boundaries.py` đạt. Ca 1 đỏ khi chưa trả quyền; ca 4 đỏ khi đã trả quyền mà chưa đổi đích; ca 2, 3 là hồi quy, xanh cả khi chưa sửa. Chưa chạy bộ thử của lõi (không đổi lõi), bộ `app/`.
- **Môi trường:** `setup_env.sh` dừng ở bước tải Chromium (mạng chặn `cdn.playwright.dev`); dùng `executablePath: "/opt/pw-browsers/chromium"` trong cấu hình tạm ngoài git.
- **Điểm nối cho phiên sau (đề xuất, chưa thử):**
  - Cầu: thêm hai lệnh vào `WritingCommands`, `TAURI_COMMANDS` (`bridge/commands.ts`), `libraryAdapter`; bản mẫu cạnh `libDraftList` (`sample-commands.ts:832`), dùng `requireDraftHome`, `draftsIn`, `docPlace` có sẵn.
  - `App.svelte`: dời khi đang viết theo mẫu `newDraft` (354): `finishTitleEdits` → `endActiveSession` → đọc lại đích → lệnh; lỗi thì `reopenDoc`. Bản đồ «Doc → ngữ cảnh mới» áp ở `followHash`, `trailTo` (đường đã lưu) và `lastStudio`; `docOpener` lấy `trail[0]` nên phải đặt lại đường về Truyện, Quyển nhận.
  - Con trỏ: lõi đã dời `local_resume_points` theo Doc (`relocation.rs`), mở lại bằng `edDocOpen` là đủ.
  - Studio: thêm mục vào `docMenuItems`, `handleDocMenu` khi `place.kind === "draft"`; «Dời vào Truyện…» chỉ khi `story_id` trống. Tạo Chương không đổi ngữ cảnh, đọc lại `loadPlace` và `loadChapterMeta`.
  - Danh sách: `DraftList` nhận dòng thao tác; `LibraryPage.readDrafts` bỏ qua khi `drafts !== null`, dời xong đặt lại `null` và dựng lại `DraftList` bằng khóa để bỏ `more`. Tạo Chương xong thì trang Truyện, Quyển đọc lại cả Chương.
  - Hộp: chép cấu trúc `MoveSteps.svelte` vào `features/library/` (không import chéo), thêm chỗ hiện lỗi. Số Chương mới tính trên danh sách cả Truyện theo quy tắc `placement_key`.
  - `toast.ts` đã có `onview`, `viewLabel`: nút «Mở» có thể không cần sửa `Toast.svelte`.
- **Còn mở:** giao diện và các ca Nghiệm thu còn lại. Hạn chế: phạm vi đã xếp hàng sao lưu trước khi dời có thể lỗi một lần. #763 (P-B58) cũng sửa adapter và Thư viện: bên gộp sau lấy `main`.
- **Tiêu hao:** 1 phiên, ngữ cảnh cao nhất khoảng 225k (ước tính), không đo được % hạn mức.

**Câu hỏi cho chủ dự án:** Không có.
