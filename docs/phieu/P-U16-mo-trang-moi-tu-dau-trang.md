# P-U16 · Mở sang trang khác thì hiện từ đầu trang, không từ giữa danh sách

- **Tạo lúc** 2027-01-02 17:34 (UTC+07:00)
- **Ảnh hưởng đến** Điều hướng, mọi trang có cuộn.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1710-quyen.md), HD-575. TL sửa 2/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1830.md), mục 4, 6, 7.

- **Làn** C · **Bước** Đợt 5 (trước beta) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U16`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/page-scroll.ts` | dòng 1–89 | 1–89 | 355 |
| 2 | `app/tests/page-scroll.spec.js` | dòng 1–120 | 1–120 | 577 |

## Mục tiêu

Trang Truyện đang cuộn tới «Quyển 2», bấm vào tên: trang Quyển 2 hiện từ «← Mùa gió chướng» và tên Quyển. Nay nó hiện từ Chương 11, nút «Chương mới» và lối về đều khuất; Quyển 2 thường nằm dưới màn đầu nên gần như lần nào cũng gặp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và bằng Enter; 1.100 và 1.440 px | cuộn ở 0, tên trang trong khung nhìn |
| 2 | Lùi, Tiến, tải lại trang | đúng chỗ cũ, như nay |
| 3 | Trong cùng một trang: đổi tab ở trang Truyện, nhóm ở Cài đặt, bộ lọc, sắp xếp, ô tìm | không nhảy |
| 4 | Các trang khác cũng hiện từ bộ nhớ: Thư viện, Tìm kiếm, Wiki, hồ sơ, Ý tưởng, Lưu trữ, Cài đặt | như ca 1; mỗi trang một ca |
| 5 | Mở một trang **tới đúng mục** (từ thông báo, Tìm kiếm, «Xem trong Lưu trữ») | mục đó vẫn trong khung nhìn, không bị kéo về đầu |
| 5b | Bấm «←» về Kệ, danh sách Wiki, Timeline: các màn này nay tự về đúng hàng cũ | vẫn đúng hàng cũ. Đặt về 0 **trước** khi trang mới tự cuộn |
| 6 | Đang đặt lại mà tác giả đã cuộn | theo tác giả, như nay |

## Phạm vi sửa

`app/src/app/page-scroll.ts`, chỗ gọi ở `app/src/app/App.svelte`, `app/tests/page-scroll.spec.js`.

## Hợp đồng

- `follow()` nay ghi luôn vị trí đang có của trang cũ cho mục lịch sử mới. Viết **một khóa riêng cho việc cuộn**, không dùng `pageKey` (khóa đó gồm cả `?tab=…` và còn điều khiển focus): trang Truyện lấy mã Truyện, bỏ `tab`; Cài đặt bỏ nhóm; màn theo thư mục lấy `id` cùng mã của mục đang mở. Khóa đổi thì về 0; không đổi thì giữ. Trước P-E79 trang rút ngắn lúc «Đang tải…» nên vị trí tự về 0.
- Ca 4 của `page-scroll.spec.js` đang chập chờn ở dòng 93, 281: không thêm chờ theo giờ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; chuột, bàn phím.
- **Ngoài miền:** nhớ chỗ cuộn khi bấm «←» ở trang Truyện, trang Quyển ([P-E82](P-E82-sap-lai-trang-truyen.md) ca 16, [P-E91](P-E91-sap-lai-trang-quyen.md) hàng 10).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách nhớ vị trí ở Soạn thảo.

## Bàn giao

- **Đã đọc** 2/2 và Quyết định TL 2/1 19:35. Đọc thêm `router.ts`, chỗ dựng vùng cuộn ở `App.svelte` (phiếu sửa chính mã đó), các màn tự cuộn tới một hàng (Kệ, Wiki, Timeline, Lưu trữ, Bộ công cụ).
- **Đã xong** `page-scroll.ts` có `scrolledPageOf()` (khóa cuộn riêng) và `startAtTop()`; `App.svelte` gọi khi khóa đổi, **trước** khi trang mới dựng, nên trang tự cuộn tới đúng hàng không bị kéo về đầu, và Lùi, Tiến vẫn đặt lại chỗ cũ sau đó.
- **Quyết định TL** (1) khóa riêng: trang Truyện bỏ `tab`, Cài đặt bỏ nhóm, màn theo thư mục lấy `id` cùng tham số `id`, `story`. (2) ca 5b: Kệ và danh sách Wiki có ca mới; Timeline do ca sẵn có ở `timeline-written-scenes.spec.js` giữ.
- **Kiểm** 18 ca mới ở `page-scroll.spec.js`. Trên mã cũ 11 ca đỏ: bốn ca 1; Thư viện, Wiki, Ý tưởng, Lưu trữ, Cài đặt ở ca 4; mở mục khác trong cùng màn; Kệ ở ca 5b (đỏ ở bước mở trang Truyện, bước quay về là hồi quy). Bảy ca hồi quy: Tìm kiếm (trang không tràn), hồ sơ Wiki (tự về đầu), ca 2, 3, 5, 6, danh sách Wiki ở ca 5b. Ca 2, 3, 6 đỏ khi cố ý làm sai. Kết quả lặp 10 lần ở thân PR.
- **Ca 5** đo Lưu trữ và Bộ công cụ mở với `focus=`. Kết quả Tìm kiếm mở ở Soạn thảo, vùng trang không cuộn.
- **Phần hình** không đổi, nên không có nợ hình.
- **Tiêu hao** một phiên; không đọc được % hạn mức.

**Câu hỏi cho TL** không có.
