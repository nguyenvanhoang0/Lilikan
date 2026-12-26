# P-B58 · Ảnh bìa: bấm để xem đầy đủ và đổi ảnh

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Thư viện (thẻ Truyện, bìa nhỏ của Quyển); A21 §4 «Kho ảnh và dùng ảnh làm bìa» (bản thiết kế còn ghi bấm bìa mở thẳng hộp đổi; phiếu này là chuẩn cho tới khi canvas cập nhật).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25: bấm ảnh bìa để xem ảnh đầy đủ và có nút đổi ảnh, lấy trong thư viện ảnh hoặc trong máy. A21 vẽ bấm bìa là mở thẳng hộp đổi; phiếu này theo lời chốt mới, giữ hộp F26 cho bước đổi. Sửa 22/12 (TL) theo mô phỏng #590, chốt trên PR đó 20:25: hình dạng lệnh ảnh ở adapter, gửi lại không mở lại hộp chọn, khung xem riêng, câu lỗi quá trần, focus sau Lưu và Bỏ. Sửa 23/12 (TL) theo báo cáo định kì 16:30, chủ dự án đồng ý 22:07: tải ảnh theo lượt. Sửa 24/12 (TL) theo mô phỏng #705, chủ dự án đồng ý 08:26: bỏ xuất TS của kiểu nhập ảnh ở lõi, lưới sau khi nhập ảnh và khi lượt tải lỗi, chỉ đọc ảnh trong tầm nhìn, dòng mục lục sau #672.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #705 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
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

`src-tauri/src/` (ba lệnh `lib_image_*`, hộp chọn tệp ảnh của hệ điều hành, đăng ký lệnh), `crates/lilikan-core/src/foundation/n2_library/images.rs` **chỉ để** bỏ phần xuất TS của `LibImageImportReq`, `LibImageImportRes` (adapter khai kiểu IPC cùng tên, không có đường dẫn; tiền lệ `VaultOpenReq` ở `n1_vault/opening.rs`; ngoài làn B, ghi lý do trong PR), `app/src/lib/features/library/`, `app/src/lib/ui/` (khung xem ảnh kèm catalog), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`, `docs/phat-trien/no-hinh/P-B58.md` (Quyết định TL 24/12 trên #763, thay cho dòng ở sổ nợ hình cũ). Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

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

- [x] Ca đỏ theo Nghiệm thu
- [x] Lệnh ảnh ở adapter và hộp chọn tệp (cần P-A50)
- [x] Khung xem và hộp đổi
- [x] Hiện bìa ở bốn chỗ
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu cho Truyện và Quyển, cả hai nguồn ảnh; đóng mở app vẫn còn bìa.
- [x] Ảnh ngang 4000 × 1000 và ảnh dọc 1000 × 4000: khung xem thấy trọn ảnh ở cửa sổ 1000 × 600 và 360 × 600 (đo hộp bao ảnh nằm trong khung nhìn, đúng tỉ lệ, không thanh cuộn).
- [x] Bấm thẻ Truyện ở Thư viện và bìa nhỏ của Quyển vẫn mở trang, không mở khung xem.
- [x] 30 ảnh trong thư viện ảnh: lưới hiện 24, cuộn xuống cuối thì đủ 30, không có ảnh trùng; đổi chữ lọc thì tải lại từ đầu.
- [x] 30 ảnh, đã tải 24, nhập thêm một ảnh từ máy rồi cuộn: đủ 31, không trùng, ảnh mới đứng đầu.
- [x] Hai tín hiệu cuộn liền nhau chỉ gửi một lượt tải. Lượt hai lỗi: 24 ảnh còn nguyên, bấm «Thử lại» thì đủ. Kết quả lọc cũ về sau kết quả mới: lưới giữ kết quả mới.
- [x] Lưới có 24 ảnh lớn: đo bộ nhớ lúc mở và sau khi cuộn hết, ghi vào Bàn giao.
- [x] Hủy ở từng bước: không gọi lệnh đổi bìa.
- [x] Tệp chữ đổi đuôi, tệp quá 20 MiB, ảnh quá cạnh: đúng câu lỗi, bìa cũ giữ nguyên.
- [x] Lỗi IPC ở lượt nhập đầu, gửi lại cùng `op_id`: hộp chọn chỉ mở một lần, kho có một mục; gửi lại lượt đã hủy vẫn trả `cancelled`.
- [x] Đọc ảnh lỗi (`io.unreadable`): bìa mặc định, trang vẫn dùng được. PNG, JPG, WebP, GIF qua `Blob` không kiểu đều hiện trong Chromium.
- [x] Bỏ ảnh bìa: về bìa mặc định, ảnh vẫn ở thư viện ảnh.
- [x] Chỉ dùng bàn phím đi hết luồng; đóng lớp nào focus về đúng nút đã mở lớp đó.
- [x] Thư viện 48 thẻ có bìa: chỉ đọc ảnh trong tầm nhìn; rời trang không giữ URL đối tượng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #763, duyệt vòng 2: mã và hình Đạt, CI xanh ở `3b4c3d2`, gộp `b26cffc` 24/12)
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Kéo thả, dán ảnh, chỉnh điểm giữ khi cắt (chưa có cột lưu); trang Thư viện › Ảnh; xóa ảnh; ảnh từ gói tài nguyên.

## Bàn giao

- **Trạng thái:** đủ phạm vi, chờ duyệt. Còn trống ô CI và ô Người kiểm.
- **Đã đọc:** 16/16. Đọc thêm: `state.rs`, `main.rs`, `sample-commands.ts` (chỗ nối lệnh), `images.rs` (hàm nhập và gửi lại).
- **Kiểm:** `tests/image.rs` 5 ca, `cover.spec.js` 28 ca (21 ca lúc xin duyệt, 7 ca thêm ở vòng 1). Bốn ca Rust gọi qua IPC đỏ khi lệnh chưa đăng ký. Ca giao diện viết sau mã, rồi chạy lại trên `main`: 20 ca đỏ, phần lớn dừng ngay ở bước đầu vì chưa có ô bìa; ca bốn định dạng ảnh là hồi quy, xanh trên mã cũ.
- **Điểm nối:**
  - Adapter: `with_image_picker`, `pick_image` (`state.rs`); lựa chọn nhớ theo `op_id` trong `Session`, còn kết quả do lõi nhớ.
  - `StoredImage` đọc và thu hồi ảnh (có `lazy`); `serialReader` xếp hàng đọc; `ImagePages` tải lưới theo lượt; `CoverField` là ô bìa dùng ở hai trang.
  - `ui/overlay/modal.ts` giữ focus chung cho `Dialog` và `ImageViewer`, tách từ `Dialog`, không đổi hành vi.
  - Bản mẫu: `?images=<số>`, `?image-picker=cancel`.
- **Ngoài làn B:** `images.rs` của lõi, đúng phần phiếu cho phép (bỏ xuất TS hai kiểu).
- **Bộ nhớ, lưới 24 ảnh 6000 × 6000** (tổng RSS tiến trình vẽ và GPU, Chromium trên Linux, một lần đo): 477 MiB trước khi mở, 936 MiB khi mở, cao nhất 1.028 MiB sau khi cuộn hết. Mỗi lúc chỉ giữ 8 ảnh. 3 giây sau khi đóng hộp vẫn 1.028 MiB dù mọi URL đã thu hồi; chưa đo lâu hơn và chưa đo trên WebView2. Ảnh mẫu là BMP hai màu nên chưa gồm chi phí giải mã PNG, JPG thật.
- **Sửa sau xin duyệt (24/12):** nợ hình chuyển sang tệp riêng theo Quyết định TL; ảnh mẫu của `cover.spec.js` chép vào `app/tests/fixtures/p-b58/` vì bộ thử của app không được đọc `crates/` (CI đỏ ở `test_app_does_not_read_rust_sources`). Mã sản phẩm không đổi.
- **Sửa vòng 1 (24/12):**
  - B1: mục trên; `test_ci_scope.py` 9/9.
  - Lưu hoặc Bỏ bìa đang chạy thì hộp và khung xem không đóng bằng Esc, ×, «Đóng» hay bấm ra ngoài, nên lỗi về sau vẫn hiện. `Dialog` và `ImageViewer` có thêm `busy`; mặc định tắt, 27 chỗ dùng khác không đổi. Bất biến: lớp đang ghi còn mở tới khi có kết quả. Hai ca «in flight» đỏ trên mã cũ, xanh sau khi sửa. Chặn cả từ phím vì Esc lần hai Chromium đóng `<dialog>` dù `cancel` đã bị chặn.
  - Hộp đổi theo A21: tên «Ảnh bìa · Quyển 2», đường dẫn, xem trước bên trái, bìa mặc định mang tên; đã có bìa thì xem trước bìa đang dùng. Ba ca đỏ trên mã cũ.
  - Thêm ca biểu tượng phóng to khi rê và khi focus (hồi quy, xanh trên mã cũ), và ô ảnh đang chọn ở Tương phản cao.
  - Ảnh chụp ở `app/screenshots/P-B58/`.
- **Chỗ lệch bản sao** (A21 «Ảnh bìa · Quyển 2», A3 F26, B3, canvas `1798042426-8033`):

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Bấm bìa đã có ảnh | Mở thẳng hộp đổi | Mở khung xem | Lời chốt 22/12 của chủ dự án |
| Khung xem, biểu tượng phóng to | Không có hình | Nền tối, tạm vẽ, màu nền chưa có token | Hợp đồng; bản sao chưa vẽ |
| Nguồn ảnh | Hai nút «Chọn tệp…», «Chọn từ Kho ảnh…»; kéo, dán | Nút đoạn «Thư viện ảnh», «Từ máy», lưới và ô lọc nằm trong hộp | Hợp đồng; kéo và dán ở Không làm |
| Cỡ hộp | Hộp hẹp, xem trước 96 × 128 px | 640 px, xem trước 128 px rộng, tỉ lệ 2:3 | Có lưới ảnh; Hợp đồng ghi 2:3 |
| Đường dẫn | Trên tiêu đề | Dưới tiêu đề | Khung của `Dialog` chung |
| Bìa mặc định | Nền chuyển màu, chữ có chân | Nền phẳng như bìa mặc định ở trang | Giữ một kiểu bìa mặc định trong app |
| Dưới ảnh xem trước | Không có dòng tên | Tên ảnh hoặc «Chưa chọn ảnh» | Biết ảnh nào sắp lưu |
| Bìa Quyển kiểu Lưới | Chữ đè lên bìa | Có ảnh thì bỏ chữ | Hợp đồng |

- **Còn mở:** phần hình ở [nợ hình](../phat-trien/no-hinh/P-B58.md); hộp chọn tệp thật của Windows chưa chạy thử.
- **Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Câu hỏi cho chủ dự án:** Phiếu yêu cầu giới hạn số lượt đọc ảnh cùng lúc nhưng danh mục tham số chưa có số này. Đang đọc lần lượt từng ảnh, là mức hẹp nhất. Có cần thêm tham số để đọc nhiều ảnh cùng lúc không?

**TL trả lời (24/12):** giữ đọc lần lượt, chưa thêm tham số. Khi đo trên Windows thấy lưới 24 ảnh chậm thì mới mở phiếu.
