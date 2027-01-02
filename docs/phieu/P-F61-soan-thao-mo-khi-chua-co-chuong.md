# P-F61 · Mở Hành trình viết, Thuật ngữ từ trang Truyện: vào Soạn thảo dù chưa mở Chương nào

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, trang Truyện.
- **Bản sửa của** Không có. Tách 30/12 từ [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) theo mô phỏng [#1371](https://github.com/nguyenvanhoang0/Lilikan/pull/1371): địa chỉ Soạn thảo nay luôn đòi một Doc. TL sửa 30/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md). TL sửa 31/12 theo [đối chiếu mục đích 8:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0813-muc-tieu-hanh-trinh.md). TL sửa 1/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md). TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) đã gộp #1413); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F61`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/router.ts` | dòng 1–111 | 1–111 | 770 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 297–351 | 297–351 | 203 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 590–635 | 590–635 | 186 |
| 4 | `app/src/app/App.svelte` | dòng 850–866 | 850–866 | 107 |
| 5 | `app/src/app/App.svelte` | dòng 940–985 | 940–985 | 225 |

## Mục tiêu

Từ trang Truyện bấm «Hành trình viết»: vào Soạn thảo, đúng tab đó, dải tab có «+» để về viết. Truyện chưa có Chương nào cũng mở được. Nay từ trang Truyện hai màn này là trang riêng, và Soạn thảo không mở được nếu chưa chọn Chương.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở từ trang Truyện khi Soạn thảo đang có Chương của Truyện đó | tab mở cạnh Chương |
| 2 | Mở từ trang Truyện khi chưa mở Chương nào; Truyện trống | tab mở một mình, dải tab thật có «+»; không báo lỗi mở bài |
| 3 | Đang viết Truyện A, mở từ trang Truyện B | tab của Truyện B; khung viết của A giữ nguyên |
| 4 | Địa chỉ cũ `#/p/journey?story=…`, `#/p/translation-terms?story=…` | tab thật, không phải dải tab giả |
| 5 | Địa chỉ cũ thiếu Truyện, Truyện không còn: Thuật ngữ; Hành trình viết | về Thư viện, có câu báo; mở với phạm vi «Tất cả» |
| 6 | Bấm một Chương từ «+» khi tab đang đứng một mình | Chương mở, tab còn |
| 7 | Tải lại; Lùi, Tiến | về đúng tab; không khép phiên viết hai lần |
| 8 | Thuật ngữ tắt ở Truyện; Hành trình viết tắt ở Thư viện, hay chỉ tắt riêng ở Truyện | liên kết Thuật ngữ ẩn; liên kết Hành trình viết ẩn khi tắt ở Thư viện, tắt riêng ở Truyện thì vẫn hiện. Cả hai đọc `feature`, `featureScope` ở `register.ts`. Địa chỉ cũ hiện câu «đang tắt» |
| 9 | Hôm qua để ba tab; mở app rồi bấm «Hành trình viết» từ trang Truyện (sau P-E68) | nạp bố cục đã lưu rồi thêm tab vào, ba tab còn đủ. Chưa có bố cục, hoặc `ed.restore_tabs` tắt: tab mở một mình và **không ghi đè** bố cục cũ tới khi có một khung bản thảo được mở |
| 10 | Chỉ có nháp rời, chưa có Truyện (MD-247): nay «+» và Bảng lệnh giấu «Hành trình viết» | có ở «+», ở Bảng lệnh («hanh trinh», «muc tieu»), và một liên kết ở trang Thư viện cạnh Wiki, Ý tưởng, Lưu trữ, chỉ khi công cụ bật. Phạm vi mặc định «Tất cả»; danh sách phạm vi chỉ có «Tất cả» và «Bản thảo độc lập». «Mục tiêu viết…» ẩn tới khi [P-G93](P-G93-danh-sach-muc-tieu-viet.md) có «Mọi Truyện» (P-F51 đã gộp mà chưa có phạm vi đó) |

## Phạm vi sửa

`app/src/app/router.ts`, `App.svelte`, `StudioPage.svelte`; `app/src/lib/shell/`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/library/StoryPage.svelte`, `LibraryPage.svelte` (chỉ các liên kết), `app/src/lib/features/journey/` (chạy khi không có Truyện), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Địa chỉ mới dạng `#/studio?view=journey&story=…`; `target` của Soạn thảo thành không bắt buộc. Mọi chỗ đọc `target` phải soát, kể tên ở Bàn giao.
- Không gian chưa có Doc không mở phiên viết, không giữ quyền sửa Chương nào.
- [P-E68](P-E68-soan-thao-nho-bo-cuc.md) nhớ bố cục: phiếu nào gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Timeline ở trang Truyện ([P-F18](P-F18-trang-truyen-co-tab.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 2, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Đổi nội dung hai màn.

## Bàn giao

Điền trước khi mở PR.
