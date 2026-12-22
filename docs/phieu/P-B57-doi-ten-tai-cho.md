# P-B57 · Đổi tên tại chỗ: Truyện, Quyển, Chương và bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Studio; [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md), [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md); `lenh_nen_v0.toml` (bốn lệnh của P-A49).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-01, UX-13 của PR #532 (rà soát app 21/12 20:44, #521). Cách làm theo lời chủ dự án: ở trang Truyện, trang Quyển và Chương đang viết, bấm hoặc rê chuột vào tên thì hiện biểu tượng đổi tên.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A49](P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md) đã gộp 22/12 #554); **Mở khóa** [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md), [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B57`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 160–330 | 160–330 | 333 |
| 2 | `app/src/lib/features/library/VolumePage.svelte` | toàn tệp | 1–137 | 381 |
| 3 | `app/src/lib/features/library/ChapterList.svelte` | toàn tệp | 1–75 | 201 |
| 4 | `src-tauri/src/library.rs` | dòng 1–85 | 1–85 | 198 |
| 5 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | 3 · Khung Phụ, cửa sổ lớn, tên tab và menu rút gọn | 66–112 | 381 |

## Mục tiêu

Ở trang Truyện vừa tạo, tác giả rê chuột vào «Truyện chưa đặt tên»: biểu tượng bút hiện cạnh tên. Bấm bút, gõ «Mùa gió chướng», Enter: tên đổi tại chỗ, về Thư viện thẻ Truyện cũng mang tên mới. Đang viết Chương, làm tương tự với tên Chương trên đầu trang mà vùng viết không mất chữ, không đổi vị trí con trỏ.

## Phạm vi sửa

`src-tauri/src/library.rs`, `editor.rs`, `main.rs` (đăng ký bốn lệnh, không SQL, không nghiệp vụ), `app/src/lib/ui/` (một thành phần tên sửa tại chỗ kèm catalog), `app/src/lib/features/library/`, `app/src/app/StudioPage.svelte`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình. P-B51 (#548) đang sửa `StudioPage.svelte`: bên gộp sau lấy `main`.

## Hợp đồng

- **Lệnh:** `lib_story_update`, `lib_volume_update`, `lib_chapter_update`, `ed_doc_rename`, `lib_doc_place_get`; Req, Res và lỗi đi nguyên từ P-A49.
- **Chỗ có đổi tên:** tên lớn đầu trang Truyện và trang Quyển; tên Chương hoặc bản thảo trên đầu Studio (thay chữ «Đang viết»); dòng Quyển và dòng Chương trong danh sách ở trang Truyện và trang Quyển.
- **Hiện biểu tượng:** rê chuột vào tên, bấm vào tên, hoặc đưa focus bằng Tab thì hiện nút bút có tên đọc «Đổi tên {tên}». Lúc khác nút ẩn nhưng vẫn giữ chỗ, để chữ không nhảy. Trong danh sách, bấm vào tên vẫn mở mục như hiện nay; chỉ rê chuột hoặc focus mới hiện bút ở cuối dòng.
- **Vào sửa:** bấm nút bút, bấm đúp tên lớn, hoặc F2 khi focus ở tên hay dòng. Ô sửa thay đúng chỗ của tên, cùng cỡ chữ, chọn sẵn toàn bộ chữ.
- **Chốt và hủy:** Enter hoặc rời ô thì lưu; Esc hủy. Không đổi gì thì không gọi lệnh. Đang gõ tổ hợp tiếng Việt thì Enter thuộc bộ gõ, không chốt. Dán nhiều dòng thì thay xuống dòng bằng dấu cách.
- **Lỗi:** giữ ô sửa và chữ đã gõ, báo lỗi ngay dưới ô; `db.busy` cho thử lại với cùng `op_id`. Focus về tên sau khi xong.
- **Tên trống:** nhận; hiện lại chữ «chưa đặt tên» của mục đó.
- **Trong Studio:** đổi tên không chạm nội dung, không tạo revision, không làm mất quyền sửa; Ctrl+Z trong vùng viết không hoàn tác tên. Kho chỉ đọc thì không có nút bút.
- Tên hiện ở nơi khác (đường dẫn về Truyện, tiêu đề cửa sổ nếu có) cập nhật trong cùng lượt.

## Miền hỗ trợ

MHT-03, MHT-06, MHT-12.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Lệnh ở adapter
- [ ] Thành phần tên sửa tại chỗ và catalog
- [ ] Nối ba màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu cho Truyện, Quyển, Chương và bản thảo; tải lại trang vẫn đúng tên.
- [ ] Rê chuột, bấm vào tên và Tab đều hiện nút; dòng trong danh sách vẫn mở mục khi bấm.
- [ ] Chỉ dùng bàn phím: Tab tới tên, F2, gõ, Enter; Esc trả tên cũ.
- [ ] Gõ Telex «Cầu Bến Gió» trong ô, Enter lúc đang tổ hợp không chốt sớm.
- [ ] Lệnh lỗi lần đầu (`db.busy`): chữ còn trong ô, thử lại gửi cùng `op_id`.
- [ ] Đổi tên khi vùng viết còn chữ chưa lưu: chữ vẫn được lưu, con trỏ giữ chỗ.
- [ ] Năm chủ đề và Tương phản cao của Windows: nút và vòng focus đều thấy rõ.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Đổi tên trên thẻ ở Thư viện; mô tả, thể loại; ảnh bìa ([P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md)); đổi tên tab (Studio chưa có tab); menu ⋯ đầy đủ của A20, A21.

## Bàn giao
