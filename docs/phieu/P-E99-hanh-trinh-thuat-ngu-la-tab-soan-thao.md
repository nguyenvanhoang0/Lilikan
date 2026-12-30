# P-E99 · Hành trình viết và Thuật ngữ bản dịch là tab trong Soạn thảo

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Hành trình viết, Thuật ngữ bản dịch.
- **Bản sửa của** Không có. TL viết 29/12 theo A1.2 #119 (chủ dự án chốt 29/12, chép vào repo ở [#849](https://github.com/nguyenvanhoang0/Lilikan/pull/849)). TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 8.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E12](P-E12-thuat-ngu-ban-dich.md), [P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1201); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E99`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/shell/registry.ts` | dòng 1–45 | 1–45 | 243 |
| 2 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 616–634 | 616–634 | 49 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 1043–1052 | 1043–1052 | 37 |
| 4 | `app/src/lib/features/journey/JourneyView.svelte` | dòng 1–8 | 1–8 | 29 |
| 5 | `app/src/lib/features/translation-terms/TranslationTerms.svelte` | dòng 1–40 | 1–40 | 140 |
| 6 | `app/src/lib/workspace/studio-context.ts` | dòng 22–45 | 22–45 | 179 |
| 7 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 313–324 | 313–324 | 270 |
| 8 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 129–129 | 129–129 | 132 |

## Mục tiêu

Đang viết Chương 12, bấm «+» › «Hành trình viết»: mở ở một tab cạnh Chương, không có tiêu đề lớn hay nút quay lại. Bấm về tab Chương 12 thì con trỏ còn nguyên, không phải rời Soạn thảo. Nay hai màn này là trang riêng, mở là rời vùng viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở từ «+», từ Bảng lệnh, từ liên kết ở trang Truyện | tab trong Soạn thảo; đang mở rồi thì tới tab đó |
| 2 | Mở từ trang Truyện khi chưa mở Chương nào | tab mở được một mình, dải tab có «+» để về viết |
| 3 | Hai Truyện khác nhau ở bản chính và khung phụ | theo Truyện của khung vừa viết, như [P-E42](P-E42-noi-man-menh-de.md) |
| 4 | Chuyển sang tab này khi Chương còn chữ chưa lưu | tab Chương giữ nguyên, tự lưu vẫn chạy; không qua cổng rời trang |
| 5 | Hộp Mục tiêu viết, hộp Thêm thuật ngữ đang mở mà đóng tab | như đóng hộp hôm nay |
| 6 | Địa chỉ cũ `#/p/journey`, `#/p/translation-terms?story=…` | mở đúng tab |
| 7 | Bản dịch tắt ở Truyện | không có mục Thuật ngữ |
| 8 | Lùi, Tiến | về đúng tab trước đó |

## Phạm vi sửa

`register.ts` và phần nhận Truyện, phần đầu trang của `journey/`, `translation-terms/`; `app/src/lib/shell/`, `app/src/lib/features/studio-tabs/`, `app/src/app/StudioPage.svelte`, `App.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Hai màn đổi `place` sang `tab`; tab nhận Truyện qua ngữ cảnh Soạn thảo, dùng chung cách nhớ khung vừa viết với P-E42: phiếu nào gộp trước thì làm phần đó.
- Bỏ tiêu đề lớn và nút quay lại; Esc ở gốc màn trả focus về nút đã mở.
- Mục tiêu viết nằm trong tab Hành trình viết như nay, không tách tab riêng: ghi Chỗ lệch.
- Timeline có ở trang Truyện hay không: xem [P-F18](P-F18-trang-truyen-co-tab.md), đang chờ chủ dự án; mở trong Soạn thảo do [P-E49](P-E49-cong-cu-o-khung-phu.md) nhận.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhớ tab qua lần mở app ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 6 đỏ trước khi sửa.
- [ ] Bộ thử của hai màn đạt, chỉ đổi cách mở.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nội dung hai màn.

## Bàn giao

Điền trước khi mở PR.
