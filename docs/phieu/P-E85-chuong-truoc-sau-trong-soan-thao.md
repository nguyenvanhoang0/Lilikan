# P-E85 · Đi lại trong Soạn thảo: sang Chương kế ngay ở cuối bài, mục lục của Chương

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Gộp P-F72 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), nửa đầu MD-09; 16 §Duyệt nhanh trong Soạn thảo. TL sửa 30/12 theo [đối chiếu mục đích 11:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1112-cai-dat.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md). TL sửa 31/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2130.md). TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 1/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1530.md).

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1139) ([P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) đã gộp #1296); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E85`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 724–756 | 724–756 | 219 |
| 2 | `app/src/lib/features/library/story-reader.svelte.ts` | dòng 100–126 | 100–126 | 88 |
| 3 | `docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md` | dòng 147–154 | 147–154 | 201 |
| 4 | `app/src/lib/features/command-palette/StudioPalette.svelte` | dòng 1–163 | 1–163 | 512 |
| 5 | `app/src/lib/features/command-palette/commands.ts` | dòng 55–110 | 55–110 | 224 |
| 6 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 1–131 | 1–131 | 521 |
| 7 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 40–52 | 40–52 | 406 |

## Mục tiêu

Viết xong Chương 3, cuộn tới cuối bài có «Chương mới»: bấm là sang Chương 4 trống, gõ được ngay. Người đọc rà từ Chương 1 bấm «Chương sau» ở cuối mỗi Chương. Nay phải ra trang Truyện, kéo xuống, bấm rồi vào lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Cuối Chương 3 là Chương cuối | «Chương mới»: tạo Chương 4 cùng Quyển với Chương 3, mở ở khung Chính, con trỏ sẵn |
| 2 | Chương 3 không phải Chương cuối | «Chương sau · Chương 4», và «Chương trước» |
| 3 | Chương 3 cuối Quyển 1, còn Quyển 2 | «Chương sau» là Chương đầu Quyển 2 |
| 3b | Quyển 2 đã lập mà còn trống; không còn Chương nào phía sau | bỏ qua Quyển trống; hàng ghi «Chương mới · Quyển 1», đúng luật của [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) Phần 2 |
| 3c | Chương kế là ngoại truyện; Quyển toàn ngoại truyện | «Chương sau · Ngoại truyện 1»; «Ngoại truyện mới» |
| 4 | Còn chữ chưa lưu; lưu lỗi | lưu xong mới sang; lỗi thì ở lại, chữ còn |
| 5 | Bấm «Chương mới» hai lần nhanh, mất phản hồi rồi thử lại | một Chương |
| 6 | Chỉ sang Chương khác để đọc | điểm Viết tiếp không đổi |
| 7 | Bản thảo ngoài mạch; kho chỉ đọc | không có hàng này; có Trước, Sau, không có «Chương mới» |
| 8 | Chương kế vừa bị dời hay Lưu trữ ở nơi khác | đọc lại thứ tự lúc bấm, sang đúng Chương đang có |
| 9 | Đang viết Chương 12 ở khung Chính, đọc Chương 3 ở khung phụ, bấm «Chương sau» hay Alt+PageDown | khung phụ sang Chương 4; Chương 12 không đổi |
| 9b | Khung đang là bản tiếng Anh của Chương 12 | «Chương sau» mở bản tiếng Anh của Chương 13; chưa có thì mờ, «Chương 13 chưa có bản Tiếng Anh» |
| 10 | Chương 3 ở khung Chính, Chương 4 đang mở ở khung phụ; bấm «Chương sau» ở khung Chính | chuyển tới khung phụ; không khung nào đổi vai trò |
| 11 | Khung phụ đang giữ quyền sửa Chương 3, bấm «Chương sau» | lưu, khép phiên cũ, sang Chương 4 và gõ được ngay |
| 12 | Khung đang xem một bản cũ | không có hàng này |

## Phạm vi sửa

`app/src/app/StudioPage.svelte`, `DocPane.svelte` (chân giấy), `app/src/lib/features/command-palette/` (hai lệnh Chương trước, Chương sau, Chương mới), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Thêm `app/src/lib/features/settings-general/shortcuts.ts`. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Hàng này nằm **dưới** chữ cuối bài, trong vùng cuộn, không chiếm chỗ khi đang viết giữa bài; không đè thanh trạng thái.
- Tạo Chương dùng đúng đường của trang Truyện, giữ `op_id` khi thử lại.
- **Mở ở đâu:** Chương trước, Chương sau mở ngay trong khung đang đứng, giữ vai trò của khung, gồm cả quyền sửa; chỉ «Chương mới» mở ở khung Chính.
- Phím đặt sẵn **Alt+PageUp**, **Alt+PageDown** cho Chương trước, Chương sau, bắt ở `StudioPage.svelte` theo khung đang có con trỏ; khai hai lệnh trong `COMMANDS` ở `shortcuts.ts` và chỗ bắt phím đọc tổ hợp từ đó, không ghi cứng: [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md) đưa hai phím này vào danh sách ở Cài đặt (tự gán phím chưa có phiếu, để sau beta).
- Thiết kế chưa vẽ hàng này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Trước, Sau theo bộ lọc của danh sách nguồn; Wiki và Ý tưởng.

## Phần 2 · Mục lục của Chương: nhảy tới tiêu đề, tới từng cảnh ngăn bằng dấu phân cảnh (từ P-F72 cũ)

### Mục tiêu

Một Chương 5.000 tiếng, sáu cảnh ngăn bằng dấu phân cảnh. Đang viết cảnh sáu, bấm Ctrl+Shift+O, thấy sáu dòng, chọn dòng hai: tới đúng đoạn mở của cảnh hai. Nay phải cuộn dò hơn chục màn, hoặc nhớ đúng một cụm chữ để tìm.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng phím và bằng Bảng lệnh («mục lục», «muc luc») | như Mục tiêu |
| 2 | Chương có Tiêu đề 1, Tiêu đề 2 và dấu phân cảnh | theo thứ tự trong bài, tiêu đề 2 thụt vào; phần giữa hai dấu cảnh lấy mấy chữ đầu |
| 2b | Tiêu đề đứng ngay sau dấu phân cảnh | một dòng, lấy tên tiêu đề |
| 3 | Phần trống giữa hai dấu cảnh | «(trống)»; chọn thì tới và chọn chính dấu phân cảnh đó, không chèn đoạn mới; dấu gõ tay (ca 8b) thì đặt con trỏ ở cuối dòng, không bôi chọn |
| 4 | Mở danh sách | dòng đang chọn sẵn là phần chứa con trỏ |
| 5 | Gõ chữ | lọc như Mở nhanh, có dấu và không dấu |
| 6 | Enter; Esc | con trỏ ở đầu phần đó, cuộn vào khung nhìn; về đúng chỗ cũ |
| 7 | Khung chỉ đọc, bản cũ, bản dịch | cuộn tới, không nhận quyền sửa |
| 8 | Chương không có tiêu đề, dấu cảnh nào | «Chương này chưa có tiêu đề hay dấu phân cảnh.» |
| 8b | Tác giả ngăn cảnh bằng dòng chỉ có `***`, `* * *`, `---`, `___` hay `#`, gõ tay hoặc dán từ Word (MD-296) | tính là ranh giới cảnh như dấu phân cảnh, cùng luật với bộ đọc tệp Word (P-G34); không đổi chữ của tác giả |
| 9 | Cảnh trong Timeline đã đặt tên cho phần đó | hiện tên cảnh ở phần mà cảnh **bắt đầu**, phần có nhiều cảnh thì cảnh đầu kèm «+1»; Timeline tắt thì như ca 2 |
| 10 | Chương 20.000 tiếng, 200 phần; đang ghép Telex | mở dưới 100 ms; phím không cướp chữ đang ghép |

### Phạm vi sửa

`app/src/lib/features/command-palette/`, `app/src/lib/editor/` (một hàm đọc tiêu đề, dấu cảnh), `app/src/app/StudioPage.svelte` (nối), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Dùng lại khung của Mở nhanh, không dựng hộp thứ hai. Danh mục đã có `more.outline`: nối việc cho nó.
- Đọc từ bản văn đang mở của **khung đang có con trỏ**, không từ kho; tên cảnh lấy từ danh sách mà cột Cảnh đã đọc, chưa đọc thì bỏ qua.
- Chưa cần bảng riêng trên cột công cụ (T2 vẽ): ghi Chỗ lệch.
- Ca 8b: luật dòng ngăn cảnh nay ở `n1_vault/manuscript/label.rs`; giao diện viết lại đúng luật đó, kèm bảng ca chung mà bộ thử của `label.rs` cũng đọc, như `word_count_cases.json` (được sửa bộ thử Rust đó). Gõ `:canh:` để chèn dấu phân cảnh để sau bản beta.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi thứ tự phần bằng mục lục; mục lục của cả Truyện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đi được chỉ bằng bàn phím.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Phần 2: Mọi ca của Bảng ca.
- [ ] Phần 2: **Người kiểm:** thử với UniKey trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đọc liền nhiều Chương trong một trang cuộn.

## Bàn giao

Điền trước khi mở PR.
