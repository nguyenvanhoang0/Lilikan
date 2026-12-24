# P-B58 · Ảnh bìa: bấm để xem đầy đủ và đổi ảnh

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Thư viện (thẻ Truyện, bìa nhỏ của Quyển); A21 §4 «Kho ảnh và dùng ảnh làm bìa» (bản thiết kế còn ghi bấm bìa mở thẳng hộp đổi; phiếu này là chuẩn cho tới khi canvas cập nhật).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25: bấm ảnh bìa để xem ảnh đầy đủ và có nút đổi ảnh, lấy trong thư viện ảnh hoặc trong máy. A21 vẽ bấm bìa là mở thẳng hộp đổi; phiếu này theo lời chốt mới, giữ hộp F26 cho bước đổi. Sửa 22/12 (TL) theo mô phỏng #590, chốt trên PR đó 20:25: hình dạng lệnh ảnh ở adapter, gửi lại không mở lại hộp chọn, khung xem riêng, câu lỗi quá trần, focus sau Lưu và Bỏ. Sửa 23/12 (TL) theo báo cáo định kì 16:30, chủ dự án đồng ý 22:07: tải ảnh theo lượt.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #590 đã duyệt 22/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A50](P-A50-kho-anh-nhap-liet-ke-doc.md) đã gộp 23/12 #555; [P-A49](P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md) đã gộp 22/12 #554; [P-B57](P-B57-doi-ten-tai-cho.md) đã gộp 23/12 #600, đã đăng ký `lib_story_update`, `lib_volume_update`); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B58`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 218–440 | 218–440 | 471 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Ảnh bìa · Quyển 2 | 60–67 | 83 |
| 3 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 140–160 | 140–160 | 143 |
| 4 | `app/src/lib/ui/overlay/Dialog.svelte` | toàn tệp | 1–250 | 698 |
| 5 | `src-tauri/src/state.rs` | dòng 77–142 | 77–142 | 230 |
| 6 | `src-tauri/src/import_export.rs` | dòng 196–224 | 196–224 | 81 |
| 7 | `src-tauri/src/import_export.rs` | dòng 329–339 | 329–339 | 50 |
| 8 | `app/src/lib/features/library/VolumePage.svelte` | dòng 36–135 | 36–135 | 247 |
| 9 | `app/src/lib/features/library/StoryPage.svelte` | dòng 684–790 | 684–790 | 287 |

## Mục tiêu

Trang Truyện đã có bìa: bấm bìa thì ảnh mở lớn, thấy trọn ảnh, có nút «Đổi ảnh…». Bấm nút, chọn «Từ thư viện ảnh» rồi chọn một ảnh đã có, hoặc «Từ máy» rồi chọn tệp, xem trước, Lưu: bìa đổi ở trang Truyện và ở thẻ Truyện trong Thư viện. Trang Quyển làm như vậy với bìa của Quyển.

## Phạm vi sửa

`src-tauri/src/` (ba lệnh `lib_image_*`, hộp chọn tệp ảnh của hệ điều hành, đăng ký lệnh), `app/src/lib/features/library/`, `app/src/lib/ui/` (khung xem ảnh kèm catalog), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Bấm bìa đầu trang** Truyện hoặc Quyển: đã có ảnh thì mở khung xem; chưa có ảnh thì ô bìa ghi «Thêm ảnh bìa…» và bấm mở thẳng hộp đổi. Rê chuột hoặc focus bìa có ảnh thì hiện biểu tượng phóng to. Bìa trên thẻ ở Thư viện và bìa nhỏ của Quyển ở trang Truyện giữ việc mở trang như hiện nay.
- **Khung xem:** ảnh giữ đúng tỉ lệ, vừa khung cửa sổ, không cắt; nền tối. Nút «Đổi ảnh…», «Bỏ ảnh bìa», «Đóng»; Esc hoặc bấm ra ngoài thì đóng, focus về bìa. Là thành phần riêng ở `app/src/lib/ui/overlay/`, dùng lại cách giữ focus và bàn phím của `Dialog`, không dùng lại nền giấy của `Dialog`. Khung xem và biểu tượng phóng to tạm vẽ ghi vào nợ hình.
- **Sau Lưu và Bỏ:** Lưu ở hộp đổi thì hộp đóng, khung xem ở lại với ảnh mới, focus về «Đổi ảnh…». «Bỏ ảnh bìa» không hỏi lại (ảnh vẫn ở kho), đóng khung xem, focus về ô bìa nay ghi «Thêm ảnh bìa…». Lưu lỗi thì khung xem và bìa cũ giữ nguyên.
- **Hộp đổi (F26):** hai nguồn bằng nút đoạn «Thư viện ảnh» và «Từ máy». Thư viện ảnh: lưới ảnh từ `lib_image_list`, ô lọc theo tên; mỗi lượt tải `[thu_vien] anh_moi_luot` ảnh (24, lõi tự dùng khi vắng `limit`), cuộn gần cuối thì tải tiếp cho tới khi đủ `total`. Từ máy: mở hộp chọn của Windows, lọc PNG, JPG, WebP, GIF.
- **Chỉ đổi sau khi Lưu.** Chọn xong hiện xem trước theo khung bìa 2:3, cắt giữa. Hủy thì bìa giữ nguyên; ảnh vừa nhập từ máy vẫn ở thư viện ảnh.
- **Lệnh nhập:** `lib_image_import` Req `{ op_id, display_name? }`; adapter mở hộp chọn và tự điền phạm vi Thư viện; giao diện không thấy đường dẫn. Res `{ status: "imported", image, reused }` hoặc `{ status: "cancelled" }`. **Gửi lại cùng `op_id`** (MHT-06) không mở lại hộp chọn: adapter nhớ lựa chọn và kết quả theo `op_id` trong phiên kho, hai lượt cùng lúc dùng chung một hộp, đổi kho thì quên. Ví dụ: chọn `cau.jpg`, lỗi IPC, gửi lại → vẫn nhập `cau.jpg`, một mục.
- **Lệnh đọc:** `lib_image_list` gửi `story_id` của trang (trang Quyển dùng Truyện cha) để thấy cả ảnh riêng của Truyện và ảnh Thư viện. `lib_image_read` trả byte thô qua `tauri::ipc::Response`, không mang MIME. Giao diện dựng `Blob` với MIME từ `lib_image_list` khi đã có, chỉ có ID thì để `Blob` không kiểu; dựng URL đối tượng, thu hồi khi thay ảnh hoặc rời màn. Đổi hoặc bỏ bìa gọi `lib_story_update`, `lib_volume_update` với `cover`.
- **Hiện bìa:** trang Truyện, trang Quyển (hiện chưa có ô bìa, dựng theo `.sh-hero` của bảng B3), thẻ ở Thư viện và bìa nhỏ của Quyển ở cả hai kiểu xem Cột và Lưới. Kiểu Lưới có ảnh thì bỏ chữ đè lên bìa; tên Quyển vẫn ở dưới thẻ và trong nhãn trợ năng, ghi vào nợ hình. Ở Thư viện chỉ đọc ảnh của thẻ đang trong tầm nhìn. Đọc ảnh lỗi thì hiện bìa mặc định, không chặn trang.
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
- [ ] Hủy ở từng bước: không gọi lệnh đổi bìa.
- [ ] Tệp chữ đổi đuôi, tệp quá 20 MiB, ảnh quá cạnh: đúng câu lỗi, bìa cũ giữ nguyên.
- [ ] Lỗi IPC ở lượt nhập đầu, gửi lại cùng `op_id`: hộp chọn chỉ mở một lần, kho có một mục; gửi lại lượt đã hủy vẫn trả `cancelled`.
- [ ] Đọc ảnh lỗi (`io.unreadable`): bìa mặc định, trang vẫn dùng được. PNG, JPG, WebP, GIF qua `Blob` không kiểu đều hiện trong Chromium.
- [ ] Bỏ ảnh bìa: về bìa mặc định, ảnh vẫn ở thư viện ảnh.
- [ ] Chỉ dùng bàn phím đi hết luồng; đóng lớp nào focus về đúng nút đã mở lớp đó.
- [ ] Thư viện 48 thẻ có bìa: chỉ đọc ảnh trong tầm nhìn; rời trang không giữ URL đối tượng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Kéo thả, dán ảnh, chỉnh điểm giữ khi cắt (chưa có cột lưu); trang Thư viện › Ảnh; xóa ảnh; ảnh từ gói tài nguyên.

## Bàn giao
