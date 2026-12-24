# P-B57 · Đổi tên tại chỗ: Truyện, Quyển, Chương và bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Studio; [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md), [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md); `lenh_nen_v0.toml` (năm lệnh của P-A49).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-01, UX-13 của PR #532 (rà soát app 21/12 20:44, #521). Cách làm theo lời chủ dự án: ở trang Truyện, trang Quyển và Chương đang viết, bấm hoặc rê chuột vào tên thì hiện biểu tượng đổi tên. Sửa 22/12 (TL) theo mô phỏng #584, chủ dự án đồng ý 20:03: bấm vào tên lớn là sửa, kho chỉ đọc ở cả ba màn, dòng Quyển chỉ ở kiểu Cột, năm lệnh.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #584 đã duyệt 22/12 · **Trạng thái** xong · **Nhận** Hope23232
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

- [x] Ca đỏ theo Nghiệm thu
- [x] Năm lệnh ở adapter và bản mẫu
- [x] Thành phần tên sửa tại chỗ và catalog
- [x] Nối ba màn. Bản thảo: kiểm trên bản mẫu và ca adapter của `ed_doc_rename`; đối chiếu trên kho thật ở P-B59 (chưa có đường tạo bản thảo)
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu cho Truyện, Quyển, Chương và bản thảo (bản thảo trên bản mẫu); tải lại trang vẫn đúng tên.
- [x] Rê chuột và Tab đều hiện bút; bấm tên lớn hoặc bấm bút đều vào sửa; dòng trong danh sách vẫn mở mục khi bấm.
- [x] Gõ dấu cách trong ô, bấm bút ở dòng Quyển: Quyển không gập, không mở.
- [x] Enter khi chữ không đổi và Esc: không gọi lệnh nào.
- [x] Kho chỉ đọc: trang Truyện, trang Quyển và Studio đều không có bút, bấm vào tên không có gì xảy ra.
- [x] Quyển chưa đặt tên: tiêu đề trang Quyển hiện chữ «chưa đặt tên».
- [x] Chỉ dùng bàn phím: Tab tới tên, F2, gõ, Enter; Esc trả tên cũ.
- [x] Gõ Telex «Cầu Bến Gió» trong ô, Enter lúc đang tổ hợp không chốt sớm.
- [x] Lệnh lỗi lần đầu (`db.busy`): chữ còn trong ô, thử lại gửi cùng `op_id`.
- [x] Đổi tên khi vùng viết còn chữ chưa lưu: chữ vẫn được lưu, con trỏ giữ chỗ.
- [x] Năm chủ đề và Tương phản cao của Windows: nút và vòng focus đều thấy rõ.
- [x] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh. (PR #600, duyệt Đạt vòng 1, CI 5/5 sau một lần chạy lại Windows, gộp `bf00a3c` 23/12)
- [ ] **Người kiểm:** xem trên Windows. (chờ người kiểm)

## Không làm

Đổi tên trên thẻ ở Thư viện và trên bìa Quyển ở kiểu Lưới; mô tả, thể loại; ảnh bìa ([P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md)); đổi tên tab (Studio chưa có tab); menu ⋯ đầy đủ của A20, A21.

## Bàn giao

- **Đã đọc:** 9/9 mục phiếu, đủ mục của bước. Đọc thêm: báo cáo mô phỏng #584; `update.rs`, `rename.rs` của lõi (chữ ký năm ca dùng); `StudioPage.svelte`, `sample-commands.ts` (chỗ nối).
- **Đã xong:** năm lệnh ở adapter và bản mẫu; thành phần `EditableTitle` kèm catalog; đổi tên ở trang Truyện, trang Quyển, dòng Quyển (kiểu Cột), dòng Chương và đầu Studio. Kho chỉ đọc không có bút. Bản thảo mẫu «Ghi chép về Bến Gió» có tên ở bản mẫu.
- **Ca đỏ trên mã cũ:** 3/3 ca Rust (`tests/rename.rs`), 23/25 ca Playwright đầu (`rename.spec.js`). Hai ca kho chỉ đọc ở trang Truyện, trang Quyển là hồi quy, vốn xanh. Hai ca thêm sau (đổi kiểu xem sau khi lưu lỗi; ô sửa trống ở Studio) đỏ trên bản đầu của phiếu này.
- **Kiểm:** Playwright 481 ca (27 ca mới), Node 184, `pnpm run check`, `lint`, `format:check`, `build`, `cargo fmt`, `clippy`, `cargo test` (1.827 ca), `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_*.py` đạt. Do máy thử: 8 ca `scrollbar` cần chỉ đúng Chromium có sẵn, 3 ca `rebuild_faults` đỏ khi chạy bằng root; cả 11 xanh khi chạy lại đúng điều kiện. CI xem trên PR.
- **Chỗ lệch bản sao** (B2, B3, L2, canvas `1797934975-45c6`):
  - Thêm bút cạnh tên, lấy hình bút của nút «Viết tiếp» (B2), theo phiếu.
  - Đầu Studio là tên Chương hoặc bản thảo, thay chữ «Đang viết», theo phiếu.
  - Cỡ chữ và khoảng cách theo token hiện hành.
- **Ngoài Phạm vi sửa:** một dòng ở nợ hình; ảnh ở `app/screenshots/P-B57/`. Bốn tệp thử có sẵn đổi kỳ vọng tiêu đề Studio hoặc chuỗi thay thế trong bản mẫu, không bỏ ca nào.
- **Còn mở:**
  - Bản thảo đối chiếu trên kho thật ở P-B59.
  - Telex mới thử bằng sự kiện ghép chữ giả lập; bộ gõ thật và Tương phản cao thật chờ người kiểm trên Windows.
  - P-B63 (#570) và P-B75 cũng sửa `StudioPage.svelte`: PR gộp sau trộn lại đầu trang.
- **Tiêu hao:** % hạn mức không đọc được từ phiên; 2 phiên (phiên đầu chỉ nhận phiếu); phiên này phải tóm tắt ngữ cảnh một lần.

**Câu hỏi cho TL:** đã chốt 23/12 09:08.
1. Rời ô bằng cách chuyển trang hoặc đổi sang Lưới, rồi lệnh lưu lỗi: tên cũ còn nguyên nhưng không còn chỗ báo lỗi. Có cần thông báo ngắn không? Hiện không báo. **Chốt:** giữ tên cũ, báo ngắn bằng `Toast` chung ở phiếu sau.
2. Studio đang mở một bản cũ từ Tìm kiếm vẫn cho đổi tên, vì phiếu chỉ loại kho chỉ đọc. Giữ vậy không? **Chốt:** giữ như đã làm.
