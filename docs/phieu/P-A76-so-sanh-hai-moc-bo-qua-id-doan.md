# P-A76 · So sánh hai mốc: bỏ đoạn chỉ khác ID, trả cả đoạn không đổi

- **Tạo lúc** 2026-12-28 08:40 (UTC+07:00)
- **Ảnh hưởng đến** `ver_compare`; màn so sánh của [P-B82](P-B82-cot-phien-ban-va-so-sanh.md); phiếu nối cột Phiên bản (dự kiến).
- **Bản sửa của** Không có. [P-A08](P-A08-don-lich-su-va-so-sanh.md). Báo cáo định kì 28/12 03:30 mục 1: việc này được dặn ở Bàn giao [P-B82](P-B82-cot-phien-ban-va-so-sanh.md) và ở 15 §4 nhưng chưa phiếu nào nhận. Chủ dự án đồng ý 28/12 08:38.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A08](P-A08-don-lich-su-va-so-sanh.md), [P-B82](P-B82-cot-phien-ban-va-so-sanh.md) đã gộp); **Mở khóa** phiếu nối cột Phiên bản (dự kiến, cùng P-B56)

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A76`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/compare.rs` | dòng 34–60 | 34–60 | 126 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/compare.rs` | dòng 62–95 | 62–95 | 90 |
| 3 | `crates/lilikan-core/src/foundation/n4_versions/compare.rs` | dòng 119–184 | 119–184 | 217 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/tests/compare.rs` | dòng 95–185 | 95–185 | 202 |
| 5 | `app/src/lib/features/versions/compare.ts` | dòng 91–166 | 91–166 | 308 |
| 6 | `app/src/lib/features/versions/compare.ts` | dòng 188–260 | 188–260 | 365 |
| 7 | `app/src/lib/features/versions/versions.test.js` | dòng 117–200 | 117–200 | 355 |
| 8 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 278–280 | 278–280 | 219 |

## Mục tiêu

Chương 12 có một mốc cũ mà vài đoạn chưa có ID. Tác giả mở ra, app cấp ID cho các đoạn đó, rồi tác giả sửa đúng một câu ở đoạn 3. So hai mốc: chỉ đoạn 3 nằm ở «sửa», các đoạn khác nằm ở «không đổi» kèm vị trí ở hai bên.

Hiện `ver_compare` xếp mọi đoạn vừa được cấp ID vào `changed`, và không nói gì về đoạn không đổi. Giao diện phải tự lọc và tự ghép lại theo cách lõi khớp (`changeKind`, `matchedPairs`), nên hai nơi dễ lệch nhau.

## Bất biến

1. **Cấp ID không phải là sửa.** Hai đoạn đã khớp mà chỉ khác `attrs.id` của **chính đoạn** thì là không đổi. `attrs` vắng, rỗng hay chỉ có `id` là như nhau.
2. **Khác thật thì vẫn là sửa.** Đổi định dạng, đổi cấp tiêu đề hay mọi thuộc tính khác vẫn vào `changed`. ID nằm ở nút con không được bỏ qua.
3. **Đủ và không trùng.** Mỗi vị trí ở mốc sau nằm ở đúng một trong: `added`, `unchanged`, hoặc `moved`/`changed` (một cặp có thể ở cả hai nhóm này). Mỗi vị trí ở mốc trước cũng vậy, với `removed` thay cho `added`.
4. **Không đổi cách khớp** và không đổi nghĩa của `added`, `removed`, `moved`. Mục trong `changed` vẫn mang nguyên nội dung hai bên, kể cả ID.
5. **Hai mốc cùng nội dung** vẫn trả đủ `unchanged`, không trả rỗng như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | `changed` một mục; `unchanged` đủ các đoạn còn lại |
| 2 | Đoạn cũ không có `attrs`; có `attrs` rỗng; có `id` là null; bản sau có ID, chữ như cũ | `unchanged` |
| 3 | Đoạn vừa được cấp ID vừa sửa chữ | `changed`, như ca A08-B4 hiện có |
| 4 | Chỉ in đậm một chữ; chỉ đổi cấp tiêu đề | `changed` |
| 5 | Hai đoạn đổi chỗ, không sửa chữ | `moved`, không có trong `unchanged`; các đoạn đứng yên thì có |
| 6 | Đoạn vừa đổi chỗ vừa sửa | ở cả `moved` và `changed` |
| 7 | Thêm đoạn đầu bài | `added` một mục; đoạn sau nó `unchanged` với hai vị trí lệch nhau 1 |
| 8 | Hai mốc khác ID nhưng cùng nội dung; so một mốc với chính nó | bốn nhóm cũ rỗng, `unchanged` đủ |
| 9 | Cả hai bên đều không có ID | khớp theo vị trí, đoạn giống nhau vào `unchanged` |
| 10 | Đoạn trong trích dẫn, trong danh sách; dấu phân cảnh xen giữa | vị trí đếm như nay |
| 11 | Bộ ngẫu nhiên hạt cố định, 500 cặp nội dung: thêm, bớt, đổi chỗ, sửa, cấp ID, trùng ID | Bất biến 3 đúng ở mọi cặp |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/compare.rs` và bộ thử; ca của phần khác đang so cả kết quả thì chỉ thêm trường mới. Kiểu TS sinh lại. `app/src/lib/features/versions/compare.ts` và `versions.test.js`: ngoài làn A, vì kiểu sinh đổi thì hàm so của bản mẫu không biên dịch được; ghi lý do ở PR. Không lệnh mới, không đổi danh mục, không migration.

## Hợp đồng

- `VerCompareRes` thêm `unchanged: Vec<ParagraphPair>`, `ParagraphPair { before_position, after_position }`, xếp theo vị trí ở mốc sau. Không mang nội dung, để kết quả của Chương dài không phình.
- Phép so bỏ ID viết ở một hàm trong `compare.rs`, không chép cả cây nội dung cho từng đoạn không đổi.
- `compareContents` của bản mẫu theo cùng luật. `matchedPairs` bỏ phần tự ghép, lấy từ `unchanged`, `moved`, `changed`. `changeKind` chỉ còn phân biệt «sửa chữ» và «định dạng». Màn mẫu nhìn như cũ.
- Lệnh Tauri do P-B56 nối; phiếu nào gộp sau thì sinh lại kiểu TS.

## Miền hỗ trợ

- Trong miền: MHT-02; Chương 3.000 đoạn.
- Ngoài miền: so theo từng chữ trong đoạn (giao diện làm); so hai Doc khác nhau.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Lõi, kiểu TS
- [x] Bản mẫu, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười một ca của Bảng ca đạt; ca 1, 2, 5, 7–9, 11 đỏ trước khi sửa.
- [x] Bộ thử của P-A08, P-B82 đạt; ca cũ chỉ thêm trường `unchanged`.
- [x] Số đo so sánh hai mốc 3.000 đoạn trước và sau khi sửa ghi ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `pnpm` (lint, check), Node và `versions.spec.js` đạt; CI xanh.

## Không làm

Nối cột Phiên bản và trang so sánh thật; năm lệnh `ver_*` (P-B56); đổi cách khớp đoạn.

## Bàn giao

- **Đã đọc 12/12 mục bước + 8/8 mục phiếu**, ma-rust và ma-ts mỗi bước 1/1. Đọc thêm phần việc và nghiệm thu P-A76 để đối chiếu yêu cầu, SO_HUU và bốn danh mục để kiểm phạm vi và lệnh, schema nội dung để kiểm attrs, phieu-viec §Bàn giao, duyet-pr §2–6 và bảng L2 cùng mẫu PR để tự duyệt. Xem thêm phần khớp, so JSON, cuộn và bộ thử trong compare.rs, tests/compare.rs, compare.ts, versions.test.js vì sửa trực tiếp, hàm save_content trong tests.rs để tạo hai mốc đo. Đọc thêm ca M01 tests.rs:749 vì so cả kết quả. Đã đối chiếu mô phỏng #965 theo §1. TL xác nhận #966 giữ phiếu, #965 chưa duyệt.
- **Đã xong** ở fc193d5f. Lõi và bản mẫu chỉ bỏ qua ID của chính đoạn đã khớp. Nhóm unchanged trả đủ vị trí theo thứ tự mốc sau, kể cả cùng blob. Bản mẫu dùng cặp vị trí trả về để cuộn. Giữ hai tham số nội dung tùy chọn cho màn mẫu hiện tại. Không đổi hình hay thao tác.
- **Kiểm** 11/11 ca. Trên mã cũ, ca 1, 2, 5, 7–11 đỏ (481/500 cặp thiếu vị trí), ca 3, 4, 6 hồi quy xanh. Bốn ca Node mới đỏ trước. Đo ver_compare trên Linux bản debug, hai mốc 3.000 đoạn cùng Doc, cấp ID toàn bộ và sửa đoạn 3. Trung vị 11 lượt sau một lượt làm nóng, không tính tạo dữ liệu và xuất JSON, 125,52 → 100,67 ms. Số đoạn sửa 3.000 → 1, JSON 887.367 → 139.060 byte.
- **Kiểm dự án** quick_check 8/10 (Rust quá 900 giây, Node quá ngưỡng). Chạy trực tiếp đạt fmt, Clippy, Python, pnpm, Node 414/414, Playwright 29/29 trên Chromium hệ thống. cargo test đỏ duy nhất M01, đã thêm kỳ vọng unchanged và chạy lại ca đó cùng các bộ còn lại đều đạt. CI xem PR.
- **Còn mở** P-B56 nối lệnh, phiếu sau nối màn thật.
- **Tiêu hao** 1 phiên có lượt tiếp tục. Công cụ không hiển thị % hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Khi nối màn thật có thể bỏ hai tham số nội dung của buildPlaces không? Phiếu giữ tương thích vì tệp Svelte ngoài phạm vi. Schema chỉ nhận attrs dạng đối tượng, không bổ sung xử lý dữ liệu sai schema.
