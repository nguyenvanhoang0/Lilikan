# P-B57 · Đổi tên tại chỗ: Truyện, Quyển, Chương và bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Studio; [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md), [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md); `lenh_nen_v0.toml` (năm lệnh của P-A49).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-01, UX-13 của PR #532 (rà soát app 21/12 20:44, #521). Cách làm theo lời chủ dự án: ở trang Truyện, trang Quyển và Chương đang viết, bấm hoặc rê chuột vào tên thì hiện biểu tượng đổi tên. Sửa 22/12 (TL) theo mô phỏng #584, chủ dự án đồng ý 20:03: bấm vào tên lớn là sửa, kho chỉ đọc ở cả ba màn, dòng Quyển chỉ ở kiểu Cột, năm lệnh.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #584 đã duyệt 22/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-A49](P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md) đã gộp 22/12 #554); **Mở khóa** [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md), [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md)

## Mục lục đọc

**9 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B57`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md` | Hợp đồng | 35–46 | 313 |
| 2 | `app/src/lib/features/library/StoryPage.svelte` | dòng 160–330 | 160–330 | 333 |
| 3 | `app/src/lib/features/library/VolumePage.svelte` | toàn tệp | 1–137 | 381 |
| 4 | `app/src/lib/features/library/ChapterList.svelte` | toàn tệp | 1–75 | 201 |
| 5 | `src-tauri/src/library.rs` | dòng 1–85 | 1–85 | 198 |
| 6 | `app/src/lib/bridge/commands.ts` | dòng 32–73 | 32–73 | 106 |
| 7 | `app/src/app/App.svelte` | dòng 500–510 | 500–510 | 33 |
| 8 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 106–112 | 106–112 | 20 |
| 9 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 160–164 | 160–164 | 132 |

## Mục tiêu

Ở trang Truyện vừa tạo, tác giả rê chuột vào «Truyện chưa đặt tên»: biểu tượng bút hiện cạnh tên. Bấm vào tên hoặc bút, gõ «Mùa gió chướng», Enter: tên đổi tại chỗ, về Thư viện thẻ Truyện cũng mang tên mới. Đang viết Chương, làm tương tự với tên Chương trên đầu trang mà vùng viết không mất chữ, không đổi vị trí con trỏ.

## Phạm vi sửa

`src-tauri/src/library.rs`, `editor.rs`, `main.rs` (đăng ký năm lệnh: bốn lệnh ghi và `lib_doc_place_get`; không SQL, không nghiệp vụ), `src-tauri/src/tests.rs`, `app/src/lib/ui/` (một thành phần tên sửa tại chỗ kèm catalog), `app/src/lib/features/library/`, `app/src/app/StudioPage.svelte`, `app/src/app/App.svelte` (chỉ truyền cờ kho chỉ đọc), `app/src/lib/bridge/` (gồm bản mẫu `sample-commands.ts`), `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình. Bảng của bản sao: B2, B3 cho tên lớn, L2 cho đầu Studio. Bản sao chưa có bút cạnh tên: lấy hình bút của nút «Viết tiếp» (B2) và ghi vào «Chỗ lệch bản sao».

## Hợp đồng

- **Lệnh:** `lib_story_update`, `lib_volume_update`, `lib_chapter_update`, `ed_doc_rename`, `lib_doc_place_get`; Req, Res và lỗi đi nguyên từ P-A49.
- **Chỗ có đổi tên:** tên lớn đầu trang Truyện và trang Quyển; tên Chương hoặc bản thảo trên đầu Studio (thay chữ «Đang viết»); dòng Quyển (chỉ kiểu Cột) và dòng Chương trong danh sách ở trang Truyện và trang Quyển. Tên Quyển hiện dạng «Quyển 2 · {tên}» thì ô sửa chỉ chứa phần tên.
- **Hiện biểu tượng:** rê chuột vào tên hoặc đưa focus bằng Tab thì hiện nút bút có tên đọc «Đổi tên {tên}». Lúc khác nút ẩn nhưng vẫn giữ chỗ, để chữ không nhảy. Trong danh sách, bấm vào tên vẫn mở mục như hiện nay; chỉ rê chuột hoặc focus mới hiện bút ở cuối dòng. Ở dòng Quyển, bút và ô sửa nằm **ngoài** `<summary>`, để gõ dấu cách hay bấm bút không gập Quyển.
- **Vào sửa:** tên lớn là một nút (như B2, B3): bấm vào tên hoặc bấm bút đều vào sửa. Trong danh sách thì bấm bút. F2 khi focus ở tên hay dòng. Ô sửa thay đúng chỗ của tên, cùng cỡ chữ, chọn sẵn toàn bộ chữ.
- **Chốt và hủy:** Enter hoặc rời ô thì lưu; Esc hủy. Không đổi gì thì không gọi lệnh. Đang gõ tổ hợp tiếng Việt thì Enter thuộc bộ gõ, không chốt. Esc không gửi lệnh, kể cả khi ô bị gỡ làm phát `blur`. Dán nhiều dòng thì thay mỗi chỗ xuống dòng và tab bằng dấu cách, vì lõi từ chối ký tự điều khiển. Không đặt `maxlength`; lõi kiểm 200 ký tự.
- **Lỗi:** giữ ô sửa và chữ đã gõ, báo lỗi ngay dưới ô; `db.busy` cho thử lại với cùng `op_id`. Focus về tên sau khi xong.
- **Tên trống:** nhận; hiện lại chữ «chưa đặt tên» của mục đó. Trang Quyển hiện đang để tiêu đề rỗng khi Quyển chưa có tên (`VolumePage.svelte:87`): sửa luôn.
- **Trong Studio:** đổi tên không chạm nội dung, không tạo revision, không làm mất quyền sửa; Ctrl+Z trong vùng viết không hoàn tác tên. Không mở lại Doc để làm mới tên.
- **Kho chỉ đọc:** ở cả ba màn không có bút, tên là chữ thường chứ không phải nút. Cờ lấy từ `vault_status.read_only` của kết quả mở kho ở `App.svelte`, truyền xuống ba màn; không gọi thêm lệnh.
- Tên hiện ở nơi khác (đường dẫn về Truyện, ô tìm trong Chương, tên lúc xuất) cập nhật trong cùng lượt. Tiêu đề cửa sổ hiện không chứa tên Truyện hay Chương: không đổi.

## Miền hỗ trợ

MHT-03, MHT-06, MHT-12.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Năm lệnh ở adapter và bản mẫu
- [ ] Thành phần tên sửa tại chỗ và catalog
- [ ] Nối ba màn. Bản thảo: kiểm trên bản mẫu và ca adapter của `ed_doc_rename`; đối chiếu trên kho thật ở P-B59 (chưa có đường tạo bản thảo)
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu cho Truyện, Quyển, Chương và bản thảo (bản thảo trên bản mẫu); tải lại trang vẫn đúng tên.
- [ ] Rê chuột và Tab đều hiện bút; bấm tên lớn hoặc bấm bút đều vào sửa; dòng trong danh sách vẫn mở mục khi bấm.
- [ ] Gõ dấu cách trong ô, bấm bút ở dòng Quyển: Quyển không gập, không mở.
- [ ] Enter khi chữ không đổi và Esc: không gọi lệnh nào.
- [ ] Kho chỉ đọc: trang Truyện, trang Quyển và Studio đều không có bút, bấm vào tên không có gì xảy ra.
- [ ] Quyển chưa đặt tên: tiêu đề trang Quyển hiện chữ «chưa đặt tên».
- [ ] Chỉ dùng bàn phím: Tab tới tên, F2, gõ, Enter; Esc trả tên cũ.
- [ ] Gõ Telex «Cầu Bến Gió» trong ô, Enter lúc đang tổ hợp không chốt sớm.
- [ ] Lệnh lỗi lần đầu (`db.busy`): chữ còn trong ô, thử lại gửi cùng `op_id`.
- [ ] Đổi tên khi vùng viết còn chữ chưa lưu: chữ vẫn được lưu, con trỏ giữ chỗ.
- [ ] Năm chủ đề và Tương phản cao của Windows: nút và vòng focus đều thấy rõ.
- [ ] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Đổi tên trên thẻ ở Thư viện và trên bìa Quyển ở kiểu Lưới; mô tả, thể loại; ảnh bìa ([P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md)); đổi tên tab (Studio chưa có tab); menu ⋯ đầy đủ của A20, A21.

## Bàn giao
