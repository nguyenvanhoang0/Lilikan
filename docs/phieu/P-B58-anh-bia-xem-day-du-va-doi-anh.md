# P-B58 · Ảnh bìa: bấm để xem đầy đủ và đổi ảnh

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Thư viện (thẻ Truyện, bìa nhỏ của Quyển); A21 §4 «Kho ảnh và dùng ảnh làm bìa» (bản thiết kế còn ghi bấm bìa mở thẳng hộp đổi; phiếu này là chuẩn cho tới khi canvas cập nhật).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25: bấm ảnh bìa để xem ảnh đầy đủ và có nút đổi ảnh, lấy trong thư viện ảnh hoặc trong máy. A21 vẽ bấm bìa là mở thẳng hộp đổi; phiếu này theo lời chốt mới, giữ hộp F26 cho bước đổi. Sửa 22/12 (TL) theo mô phỏng #590, chốt trên PR đó 20:25: hình dạng lệnh ảnh ở adapter, gửi lại không mở lại hộp chọn, khung xem riêng, câu lỗi quá trần, focus sau Lưu và Bỏ. Sửa 23/12 (TL) theo báo cáo định kì 16:30, chủ dự án đồng ý 22:07: tải ảnh theo lượt. Sửa 24/12 (TL) theo mô phỏng #705, chủ dự án đồng ý 08:26: bỏ xuất TS của kiểu nhập ảnh ở lõi, lưới sau khi nhập ảnh và khi lượt tải lỗi, chỉ đọc ảnh trong tầm nhìn, dòng mục lục sau #672.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #705 đã duyệt 24/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-A50](P-A50-kho-anh-nhap-liet-ke-doc.md) đã gộp 23/12 #555; [P-A49](P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md) đã gộp 22/12 #554; [P-B57](P-B57-doi-ten-tai-cho.md) đã gộp 23/12 #600, đã đăng ký `lib_story_update`, `lib_volume_update`); **Mở khóa** —

## Mục lục đọc

**16 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B58`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 231–460 | 231–460 | 484 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Ảnh bìa · Quyển 2 | 60–67 | 83 |
| 3 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 140–160 | 140–160 | 143 |
| 4 | `app/src/lib/ui/overlay/Dialog.svelte` | toàn tệp | 1–250 | 698 |
| 5 | `src-tauri/src/state.rs` | dòng 77–142 | 77–142 | 230 |
| 6 | `src-tauri/src/import_export.rs` | dòng 196–224 | 196–224 | 81 |
| 7 | `src-tauri/src/import_export.rs` | dòng 329–339 | 329–339 | 50 |
| 8 | `app/src/lib/features/library/VolumePage.svelte` | dòng 54–161 | 54–161 | 269 |
| 9 | `app/src/lib/features/library/StoryPage.svelte` | dòng 712–818 | 712–818 | 287 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/images.rs` | dòng 22–66 | 22–66 | 168 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/images.rs` | dòng 157–198 | 157–198 | 158 |
| 12 | `tools/gen_ts.py` | dòng 108–134 | 108–134 | 113 |
| 13 | `app/src/lib/features/library/library-adapter.ts` | dòng 88–160 | 88–160 | 234 |
| 14 | `app/src/lib/bridge/sample-commands.ts` | dòng 192–208 | 192–208 | 36 |
| 15 | `app/src/lib/bridge/sample-commands.ts` | dòng 802–820 | 802–820 | 59 |
| 16 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 250–280 | 250–280 | 51 |

## Mục tiêu

Trang Truyện đã có bìa: bấm bìa thì ảnh mở lớn, thấy trọn ảnh, có nút «Đổi ảnh…». Bấm nút, chọn «Từ thư viện ảnh» rồi chọn một ảnh đã có, hoặc «Từ máy» rồi chọn tệp, xem trước, Lưu: bìa đổi ở trang Truyện và ở thẻ Truyện trong Thư viện. Trang Quyển làm như vậy với bìa của Quyển.

## Phạm vi sửa

`src-tauri/src/` (ba lệnh `lib_image_*`, hộp chọn tệp ảnh của hệ điều hành, đăng ký lệnh), `crates/lilikan-core/src/foundation/n2_library/images.rs` **chỉ để** bỏ phần xuất TS của `LibImageImportReq`, `LibImageImportRes` (adapter khai kiểu IPC cùng tên, không có đường dẫn; tiền lệ `VaultOpenReq` ở `n1_vault/opening.rs`; ngoài làn B, ghi lý do trong PR), `app/src/lib/features/library/`, `app/src/lib/ui/` (khung xem ảnh kèm catalog), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Bấm bìa đầu trang** Truyện hoặc Quyển: đã có ảnh thì mở khung xem; chưa có ảnh thì ô bìa ghi «Thêm ảnh bìa…» và bấm mở thẳng hộp đổi. Rê chuột hoặc focus bìa có ảnh thì hiện biểu tượng phóng to. Bìa trên thẻ ở Thư viện và bìa nhỏ của Quyển ở trang Truyện giữ việc mở trang như hiện nay.
- **Khung xem:** ảnh giữ đúng tỉ lệ, vừa khung cửa sổ, không cắt; nền tối. Nút «Đổi ảnh…», «Bỏ ảnh bìa», «Đóng»; Esc hoặc bấm ra ngoài thì đóng, focus về bìa. Là thành phần riêng ở `app/src/lib/ui/overlay/`, dùng lại cách giữ focus và bàn phím của `Dialog`, không dùng lại nền giấy của `Dialog`. Khung xem và biểu tượng phóng to tạm vẽ ghi vào nợ hình.
- **Sau Lưu và Bỏ:** Lưu ở hộp đổi thì hộp đóng, khung xem ở lại với ảnh mới, focus về «Đổi ảnh…». «Bỏ ảnh bìa» không hỏi lại (ảnh vẫn ở kho), đóng khung xem, focus về ô bìa nay ghi «Thêm ảnh bìa…». Lưu lỗi thì khung xem và bìa cũ giữ nguyên.
- **Hộp đổi (F26):** hai nguồn bằng nút đoạn «Thư viện ảnh» và «Từ máy». Thư viện ảnh: lưới ảnh từ `lib_image_list`, ô lọc theo tên; mỗi lượt tải `[thu_vien] anh_moi_luot` ảnh (24, lõi tự dùng khi vắng `limit`), cuộn gần cuối, hoặc 24 ảnh chưa lấp đầy khung, thì tải tiếp cho tới khi đủ `total`. Bỏ ảnh trùng theo `asset_id`, dừng theo **số bản ghi đã nhận**, không theo số ảnh đang hiện. Ô lọc phân biệt dấu như P-A50: gõ «cau» không ra «cầu». Nhập xong một ảnh từ máy thì lưới tải lại từ đầu, vì ảnh mới đứng đầu và đẩy lệch các lượt sau. Lượt tải tiếp bị lỗi thì giữ các ảnh đã có, hiện lỗi và «Thử lại» ở cuối lưới. Kết quả của chữ lọc cũ về muộn thì bỏ.
- **Đọc ảnh trong lưới:** chỉ đọc ảnh đang trong tầm nhìn, giới hạn số lượt đọc cùng lúc, thu hồi URL đối tượng khi ảnh ra khỏi tầm nhìn. Từ máy: mở hộp chọn của Windows, lọc PNG, JPG, WebP, GIF.
- **Chỉ đổi sau khi Lưu.** Chọn xong hiện xem trước theo khung bìa 2:3, cắt giữa. Hủy thì bìa giữ nguyên; ảnh vừa nhập từ máy vẫn ở thư viện ảnh.
- **Lệnh nhập:** `lib_image_import` Req `{ op_id, display_name? }`; adapter mở hộp chọn và tự điền phạm vi Thư viện; giao diện không thấy đường dẫn. Res `{ status: "imported", image, reused }` hoặc `{ status: "cancelled" }`. **Gửi lại cùng `op_id`** (MHT-06) không mở lại hộp chọn: adapter nhớ lựa chọn và kết quả theo `op_id` trong phiên kho, hai lượt cùng lúc dùng chung một hộp, đổi kho thì quên. Ví dụ: chọn `cau.jpg`, lỗi IPC, gửi lại → vẫn nhập `cau.jpg`, một mục.
- **Lệnh đọc:** `lib_image_list` gửi `story_id` của trang (trang Quyển dùng Truyện cha) để thấy cả ảnh riêng của Truyện và ảnh Thư viện. `lib_image_read` trả byte thô qua `tauri::ipc::Response`, không mang MIME. Giao diện dựng `Blob` với MIME từ `lib_image_list` khi đã có, chỉ có ID thì để `Blob` không kiểu; dựng URL đối tượng, thu hồi khi thay ảnh hoặc rời màn. Đổi hoặc bỏ bìa gọi `lib_story_update`, `lib_volume_update` với `cover`.
- **Hiện bìa:** trang Truyện, trang Quyển (hiện chưa có ô bìa, dựng theo `.sh-hero` của bảng B3), thẻ ở Thư viện và bìa nhỏ của Quyển ở cả hai kiểu xem Cột và Lưới. Kiểu Lưới có ảnh thì bỏ chữ đè lên bìa; tên Quyển vẫn ở dưới thẻ và trong nhãn trợ năng, ghi vào nợ hình. Ở Thư viện chỉ đọc ảnh của thẻ đang trong tầm nhìn. Đọc ảnh lỗi, hoặc đọc được mà không giải mã được, thì hiện bìa mặc định, không chặn trang.
- **Câu lỗi:** tệp không phải ảnh «Không đọc được tệp này. Hãy chọn tệp ảnh được hỗ trợ.»; quá trần dung lượng hoặc quá trần cạnh đều là «Ảnh vượt giới hạn cho phép.» (cùng mã `input.too_large`). Cả hai có nút «Chọn tệp khác…» theo A21; hai câu lỗi là chữ mới của phiếu.

## Miền hỗ trợ

MHT-03, MHT-06, MHT-07.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Lệnh ảnh ở adapter và hộp chọn tệp (cần P-A50)
- [ ] Khung xem và hộp đổi
- [ ] Hiện bìa ở bốn chỗ
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu cho Truyện và Quyển, cả hai nguồn ảnh; đóng mở app vẫn còn bìa.
- [ ] Ảnh ngang 4000 × 1000 và ảnh dọc 1000 × 4000: khung xem thấy trọn ảnh ở cửa sổ 1000 × 600 và 360 × 600 (đo hộp bao ảnh nằm trong khung nhìn, đúng tỉ lệ, không thanh cuộn).
- [ ] Bấm thẻ Truyện ở Thư viện và bìa nhỏ của Quyển vẫn mở trang, không mở khung xem.
- [ ] 30 ảnh trong thư viện ảnh: lưới hiện 24, cuộn xuống cuối thì đủ 30, không có ảnh trùng; đổi chữ lọc thì tải lại từ đầu.
- [ ] 30 ảnh, đã tải 24, nhập thêm một ảnh từ máy rồi cuộn: đủ 31, không trùng, ảnh mới đứng đầu.
- [ ] Hai tín hiệu cuộn liền nhau chỉ gửi một lượt tải. Lượt hai lỗi: 24 ảnh còn nguyên, bấm «Thử lại» thì đủ. Kết quả lọc cũ về sau kết quả mới: lưới giữ kết quả mới.
- [ ] Lưới có 24 ảnh lớn: đo bộ nhớ lúc mở và sau khi cuộn hết, ghi vào Bàn giao.
- [ ] Hủy ở từng bước: không gọi lệnh đổi bìa.
- [ ] Tệp chữ đổi đuôi, tệp quá 20 MiB, ảnh quá cạnh: đúng câu lỗi, bìa cũ giữ nguyên.
- [ ] Lỗi IPC ở lượt nhập đầu, gửi lại cùng `op_id`: hộp chọn chỉ mở một lần, kho có một mục; gửi lại lượt đã hủy vẫn trả `cancelled`.
- [ ] Đọc ảnh lỗi (`io.unreadable`): bìa mặc định, trang vẫn dùng được. PNG, JPG, WebP, GIF qua `Blob` không kiểu đều hiện trong Chromium.
- [ ] Bỏ ảnh bìa: về bìa mặc định, ảnh vẫn ở thư viện ảnh.
- [ ] Chỉ dùng bàn phím đi hết luồng; đóng lớp nào focus về đúng nút đã mở lớp đó.
- [ ] Thư viện 48 thẻ có bìa: chỉ đọc ảnh trong tầm nhìn; rời trang không giữ URL đối tượng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Kéo thả, dán ảnh, chỉnh điểm giữ khi cắt (chưa có cột lưu); trang Thư viện › Ảnh; xóa ảnh; ảnh từ gói tài nguyên.

## Bàn giao

- **Trạng thái:** dừng giữa chừng 24/12, **chưa có mã**. Phiên đầu vượt mốc 150k token (đo được 243k) ngay ở phần đọc, vì mở cả tệp thay vì chỉ các mục của mục lục.
- **Đã đọc:** 16/16. Đọc thêm: `sample-commands.ts`, `state.rs`, `main.rs`, `src-tauri/src/tests.rs`, `App.svelte` (tìm điểm nối; phiên sau không cần mở lại cả tệp).
- **Kiểm:** `cargo test -p lilikan --no-run` biên dịch được; `library.spec.js` 31/31 trên mã gốc. `setup_env.sh` dừng ở bước tải Chromium (máy đám mây chặn `cdn.playwright.dev`): tạo `app/dist` bằng tay và chạy Playwright bằng cấu hình tạm ngoài git có `launchOptions.executablePath: "/opt/pw-browsers/chromium"`.
- **Điểm nối cho phiên sau (đề xuất, chưa thử):**
  - Lõi: bỏ `TS` ở `LibImageImportReq/Res` (`images.rs:34-49`). `LibImageReadRes` không có kiểu TS nên wrapper trả `unknown`; `library-adapter.ts` tự kiểm `ArrayBuffer`.
  - Adapter: `with_image_picker` cạnh `with_zip_picker` (`state.rs`), nối ở `main.rs` `setup_desktop`. Nhớ theo `op_id` đặt trong `Session` để đổi kho là quên; lấy phiên **trước** khi mở hộp; mỗi `op_id` một khóa để hai lượt chung một hộp. Phạm vi lấy từ `Session::library_id()`. Lệnh chạy `(async)`.
  - Gửi lại cùng `op_id` dùng lại tệp cũ, nên «Chọn tệp khác…» phải dùng `op_id` mới.
  - Bản mẫu: `libStoryUpdate`, `libVolumeUpdate` đang bỏ qua `cover`; cần thêm ba lệnh ảnh. Truyện mẫu đầu có `cover_asset_id` mà không có ảnh: trả `io.unreadable`, bìa giữ lớp `.cover.placeholder` (`library.spec.js` B03-3 đang kiểm).
  - `loi.input.too_large`, `loi.io.unreadable` có câu khác phiếu: truyền `message` cho `ErrorState`, không sửa câu chung.
  - `Dialog` nhớ phần tử đã mở, nên hộp đổi mở từ khung xem tự trả focus về «Đổi ảnh…». Ô bìa phải là cùng một nút trước và sau khi bỏ ảnh để giữ focus.
- **Còn mở:** toàn bộ Tiến độ và Nghiệm thu. Thứ tự: ca đỏ và lệnh Rust, bản mẫu và adapter TS, khung xem, hộp đổi, hiện bìa bốn chỗ.
- **Tiêu hao:** 1 phiên, ngữ cảnh cao nhất khoảng 260k (ước tính), không đo được % hạn mức.

**Câu hỏi cho chủ dự án:** Không có.
