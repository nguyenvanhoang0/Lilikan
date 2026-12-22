# P-B58 · Ảnh bìa: bấm để xem đầy đủ và đổi ảnh

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Thư viện (thẻ Truyện, bìa nhỏ của Quyển); A21 §4 «Kho ảnh và dùng ảnh làm bìa» (bản thiết kế còn ghi bấm bìa mở thẳng hộp đổi; phiếu này là chuẩn cho tới khi canvas cập nhật).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25: bấm ảnh bìa để xem ảnh đầy đủ và có nút đổi ảnh, lấy trong thư viện ảnh hoặc trong máy. A21 vẽ bấm bìa là mở thẳng hộp đổi; phiếu này theo lời chốt mới, giữ hộp F26 cho bước đổi.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A49](P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md), [P-A50](P-A50-kho-anh-nhap-liet-ke-doc.md), [P-B57](P-B57-doi-ten-tai-cho.md) (cùng trang Truyện, trang Quyển); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B58`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 160–330 | 160–330 | 333 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Ảnh bìa · Quyển 2 | 60–67 | 83 |
| 3 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 4 · Kho ảnh và dùng ảnh làm bìa | 140–147 | 54 |
| 4 | `app/src/lib/ui/overlay/Dialog.svelte` | toàn tệp | 1–245 | 679 |
| 5 | `src-tauri/src/state.rs` | dòng 58–125 | 58–125 | 242 |

## Mục tiêu

Trang Truyện đã có bìa: bấm bìa thì ảnh mở lớn, thấy trọn ảnh, có nút «Đổi ảnh…». Bấm nút, chọn «Từ thư viện ảnh» rồi chọn một ảnh đã có, hoặc «Từ máy» rồi chọn tệp, xem trước, Lưu: bìa đổi ở trang Truyện và ở thẻ Truyện trong Thư viện. Trang Quyển làm như vậy với bìa của Quyển.

## Phạm vi sửa

`src-tauri/src/` (ba lệnh `lib_image_*`, hộp chọn tệp ảnh của hệ điều hành, đăng ký lệnh), `app/src/lib/features/library/`, `app/src/lib/ui/` (khung xem ảnh kèm catalog), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Bấm bìa đầu trang** Truyện hoặc Quyển: đã có ảnh thì mở khung xem; chưa có ảnh thì ô bìa ghi «Thêm ảnh bìa…» và bấm mở thẳng hộp đổi. Rê chuột hoặc focus bìa có ảnh thì hiện biểu tượng phóng to. Bìa trên thẻ ở Thư viện và bìa nhỏ của Quyển ở trang Truyện giữ việc mở trang như hiện nay.
- **Khung xem:** ảnh giữ đúng tỉ lệ, vừa khung cửa sổ, không cắt; nền tối. Nút «Đổi ảnh…», «Bỏ ảnh bìa», «Đóng»; Esc hoặc bấm ra ngoài thì đóng, focus về bìa.
- **Hộp đổi (F26):** hai nguồn bằng nút đoạn «Thư viện ảnh» và «Từ máy». Thư viện ảnh: lưới ảnh từ `lib_image_list`, ô lọc theo tên, tải thêm khi cuộn. Từ máy: mở hộp chọn của Windows, lọc PNG, JPG, WebP, GIF.
- **Chỉ đổi sau khi Lưu.** Chọn xong hiện xem trước theo khung bìa 2:3, cắt giữa. Hủy thì bìa giữ nguyên; ảnh vừa nhập từ máy vẫn ở thư viện ảnh.
- **Lệnh:** `lib_image_import` ở adapter mở hộp chọn khi Req không có đường dẫn, hủy thì trả `cancelled`; giao diện không tự dựng đường dẫn. `lib_image_read` trả byte thô qua `tauri::ipc::Response`, giao diện dựng URL đối tượng và thu hồi khi rời màn. Đổi hoặc bỏ bìa gọi `lib_story_update`, `lib_volume_update` với `cover`.
- **Hiện bìa:** trang Truyện, trang Quyển, thẻ ở Thư viện và bìa nhỏ của Quyển. Ở Thư viện chỉ đọc ảnh của thẻ đang trong tầm nhìn. Đọc ảnh lỗi thì hiện bìa mặc định, không chặn trang.
- **Câu lỗi:** tệp không phải ảnh «Không đọc được tệp này. Hãy chọn tệp ảnh được hỗ trợ.»; quá trần «Tệp vượt giới hạn dung lượng.» Cả hai có nút «Chọn tệp khác…» (chữ theo A21).

## Miền hỗ trợ

MHT-03, MHT-06, MHT-07.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Lệnh ảnh ở adapter và hộp chọn tệp
- [ ] Khung xem và hộp đổi
- [ ] Hiện bìa ở bốn chỗ
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu cho Truyện và Quyển, cả hai nguồn ảnh; đóng mở app vẫn còn bìa.
- [ ] Ảnh ngang 4000 × 1000 và ảnh dọc 1000 × 4000: khung xem thấy trọn ảnh ở cửa sổ 1000 × 600 và 360 × 600.
- [ ] Bấm thẻ Truyện ở Thư viện và bìa nhỏ của Quyển vẫn mở trang, không mở khung xem.
- [ ] Hủy ở từng bước: không gọi lệnh đổi bìa.
- [ ] Tệp chữ đổi đuôi, tệp quá trần: đúng câu lỗi, bìa cũ giữ nguyên.
- [ ] Bỏ ảnh bìa: về bìa mặc định, ảnh vẫn ở thư viện ảnh.
- [ ] Chỉ dùng bàn phím đi hết luồng; đóng lớp nào focus về đúng nút đã mở lớp đó.
- [ ] Thư viện 48 thẻ có bìa: chỉ đọc ảnh trong tầm nhìn; rời trang không giữ URL đối tượng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Kéo thả, dán ảnh, chỉnh điểm giữ khi cắt (chưa có cột lưu); trang Thư viện › Ảnh; xóa ảnh; ảnh từ gói tài nguyên.

## Bàn giao
