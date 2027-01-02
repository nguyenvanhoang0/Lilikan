# P-U17 · Khung đang mở bản khác: «Sửa ở đây» không lặng lẽ đưa chữ sang bài kia, dải báo nằm trong đúng khung

- **Tạo lúc** 2027-01-02 19:34 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 19:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1912-soan-thao-tab.md), HD-581 đến HD-584; HD-577 dời từ [P-F91](P-F91-khung-viet-gon-va-thanh-tim-mot-hang.md) ca 12. TL sửa 2/1 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1930.md), mục 1, 2.

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Gấp** (chữ vào sai Chương rồi tự lưu, HD-581)
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**5 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U17`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/DocPane.svelte` | dòng 480–530 | 480–530 | 279 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 435–480 | 435–480 | 279 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 1436–1482 | 1436–1482 | 232 |
| 4 | `app/src/app/StudioPage.svelte` | dòng 1575–1605 | 1575–1605 | 131 |
| 5 | `app/src/lib/features/studio-tabs/saved-layout.ts` | dòng 110–170 | 110–170 | 256 |

## Mục tiêu

«Mười một» đang sửa ở khung Chính, «Cầu Bến Gió» mở v1 ở khung bên trong khi tác giả đang viết v2. Bấm «Sửa ở đây» ở «Cầu Bến Gió» rồi gõ: nay nút biến mất, không câu nào, con trỏ về «Mười một», và chữ gõ vào «Mười một» rồi tự lưu. Sau phiếu này, khung vừa bấm nói «Bạn đang viết v2. Khung này mở v1, chỉ để đọc.», con trỏ ở **chính dải báo**, bấm Tab một lần thì tới «Mở v2»; không chữ nào vào bài khác.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng nút và bằng Ctrl+Shift+E; 1.100 và 1.440 px; gõ tiếp « LẠC» và Enter | như Mục tiêu: không bài nào đổi, không bản nào tự mở. Focus vào dải (`tabindex="-1"`, trình đọc màn hình đọc cả câu), không vào nút, vì phím cách và Enter là phím bấm nút |
| 1b | Lưu khung đang sửa bị lỗi trong lượt đó | quyền sửa ở lại khung cũ, con trỏ ở khung cũ, lỗi báo ở đó, như nay |
| 2 | «Đưa vào khung Chính» một bài đang ở thế ca 1 | hộp hỏi nói trước là khung này mở v1 để đọc và có «Mở v2 để sửa»; xong thì không hứa quyền sửa mà không có |
| 3 | Hai cột, bấm qua lại giữa khung v1 và khung kia (HD-582) | dải nằm **trong** khung nó nói tới, dưới đầu khung, hiện suốt lúc khung mở bản khác, không theo focus; hai khung không nhảy. Một cú bấm «Sửa ở đây», «Đưa vào khung Chính» là chạy |
| 4 | Một khung, mở v1 khi đang viết v2 (HD-577) | `formatLock` có lý do thứ tư từ `isBehind()`: «Đậm (Ctrl+B) · Đang viết ở v2»; mở xong thì focus ở dải, như ca 1 |
| 5 | Mở khung bản cũ, đóng app, mở lại (HD-583) | còn đủ «So sánh với bản đang viết», «Viết bản mới từ đây…»: `readFrame` nay bỏ `opener` nên `RevisionFrame` không vẽ hai lệnh. Bố cục lưu từ bản app trước thiếu `opener` thì vẫn có hai lệnh |
| 6 | Không khung nào giữ quyền sửa (HD-584) | thanh trạng thái ẩn mục «✎ Quyền sửa: …» |
| 7 | Đang ghép Telex lúc bấm «Sửa ở đây»; kho chỉ đọc; Tập trung | từ đang gõ về đúng bài cũ; như nay; dải vẫn trong khung |

## Phạm vi sửa

`app/src/app/` (`StudioPage.svelte`, `DocPane.svelte`, `StudioStatus.svelte`), `app/src/lib/features/studio-tabs/` (`DocFrame`, `saved-layout.ts`), `app/src/lib/features/versions/` (`RevisionFrame`, nơi đọc danh sách phiên bản), `app/src/lib/editor/` (chỉ chú giải của nút khóa), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Khung ở thế này **không** nhận quyền sửa, như [P-F46](P-F46-cot-phien-ban-luot-hai.md) ca 12c; phiếu chỉ sửa chỗ con trỏ và chỗ báo.
- Khung nào đang hiện cũng đọc danh sách phiên bản: bản trên màn khác bản đang viết là `behind`, không đợi xin quyền; kết quả của `claim()` vẫn thắng khi khác. Bị từ chối thì không trả focus về khung cũ.
- Hai nút ở dải lấy bài của khung chứa dải, không lấy `near`.
- Dải trong khung chưa có ở canvas: ghi Chỗ lệch. [P-F91](P-F91-khung-viet-gon-va-thanh-tim-mot-hang.md), [P-F94](P-F94-don-sau-dot-1680.md) sửa cùng màn: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-12; 1.100, 1.440 và 1.900 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** cho sửa thẳng ở bản chính khi đang viết bản khác.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật chọn bản đang viết.

## Bàn giao

Điền trước khi mở PR.
