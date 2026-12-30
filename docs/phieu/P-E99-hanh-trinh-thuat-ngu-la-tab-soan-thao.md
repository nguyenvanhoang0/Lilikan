# P-E99 · Hành trình viết và Thuật ngữ bản dịch là tab trong Soạn thảo

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Hành trình viết, Thuật ngữ bản dịch.
- **Bản sửa của** Không có. TL viết 29/12 theo A1.2 #119 (chủ dự án chốt 29/12, chép vào repo ở [#849](https://github.com/nguyenvanhoang0/Lilikan/pull/849)). TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 8. TL sửa 30/12 theo mô phỏng [#1371](https://github.com/nguyenvanhoang0/Lilikan/pull/1371). Phần trang Truyện và địa chỉ tách sang P-F61. TL chốt 30/12 theo mô phỏng vòng 2 [#1381](https://github.com/nguyenvanhoang0/Lilikan/pull/1381).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1381 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E12](P-E12-thuat-ngu-ban-dich.md), [P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1201); **Mở khóa** [P-F61](P-F61-soan-thao-mo-khi-chua-co-chuong.md)

## Mục lục đọc

**13 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E99`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/shell/registry.ts` | dòng 1–45 | 1–45 | 243 |
| 2 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 640–658 | 640–658 | 48 |
| 3 | `app/src/lib/features/journey/JourneyView.svelte` | dòng 1–8 | 1–8 | 29 |
| 4 | `app/src/lib/features/translation-terms/TranslationTerms.svelte` | dòng 1–40 | 1–40 | 140 |
| 5 | `app/src/lib/workspace/studio-context.ts` | dòng 24–52 | 24–52 | 180 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 313–324 | 313–324 | 270 |
| 7 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 129–129 | 129–129 | 132 |
| 8 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 1–60 | 1–60 | 385 |
| 9 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 184–214 | 184–214 | 125 |
| 10 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 90–112 | 90–112 | 69 |
| 11 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 190–210 | 190–210 | 88 |
| 12 | `app/src/lib/features/command-palette/commands.ts` | dòng 150–168 | 150–168 | 64 |
| 13 | `app/src/lib/features/toolset/register.ts` | dòng 1–14 | 1–14 | 57 |

## Mục tiêu

Đang viết Chương 12, bấm «+» › «Hành trình viết» hay gọi từ Bảng lệnh: mở ở một tab cạnh Chương, không có tiêu đề lớn hay nút quay lại. Bấm về tab Chương 12 thì con trỏ còn nguyên, không phải rời Soạn thảo. Nay Bảng lệnh đưa tới một trang trống ghi «Không tìm thấy Truyện.»

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở từ «+», từ Bảng lệnh | tab trong Soạn thảo, theo Truyện của khung vừa viết; đang mở rồi thì tới tab đó |
| 2 | Hai Truyện ở bản chính và khung phụ | mỗi cặp màn và Truyện một tab; hai tab cùng loại thì tên tab kèm tên Truyện |
| 3 | Mở tab xong, mọi khung viết đã ẩn | tab giữ Truyện của nó, không nhảy về Truyện của bản chính |
| 4 | Chuyển sang tab này khi Chương còn chữ chưa lưu | tab Chương giữ nguyên, tự lưu vẫn chạy; không qua cổng rời trang, không khép phiên viết |
| 5 | Hộp Mục tiêu viết, hộp Thêm thuật ngữ đang mở, bấm Ctrl+W | không có gì xảy ra |
| 6 | Đang ở tab Chương, tab kia đang ẩn, bấm Esc | ở nguyên; nay bị đưa về trang Truyện, vì Hành trình viết nghe Esc trên cả cửa sổ |
| 7 | Bản dịch tắt ở Truyện; tắt khi Soạn thảo đang mở | «+» và Bảng lệnh không có mục Thuật ngữ; tab đang mở hiện câu «đang tắt» |
| 8 | Rời Soạn thảo rồi Tiến | về đúng tab đang mở lúc rời. Lùi, Tiến không đi qua từng tab |
| 9 | «Về vùng viết» ở trạng thái trống của Hành trình viết | chuyển về tab có khung đang sửa, không đóng tab |

## Phạm vi sửa

`journey/`, `translation-terms/` (đăng ký, nhận Truyện, đầu trang, `onback`, câu «đang tắt», `vi.json` của thư mục); `app/src/lib/shell/`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/command-palette/`, `app/src/app/StudioPage.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Hai màn đổi `place` sang `tab`; tab **giữ Truyện của nó** (nay `openView` khóa tab chỉ bằng mã màn). Dùng chung cách nhớ khung vừa viết với [P-E42](P-E42-noi-man-menh-de.md): phiếu nào gộp trước thì làm phần đó. Chừa chỗ cho Truyện trong dạng lưu của [P-E68](P-E68-soan-thao-nho-bo-cuc.md).
- Bỏ `needsParams` ở Thuật ngữ, thay bằng Truyện của khung vừa viết; thiếu bước này thì Bảng lệnh không có Thuật ngữ.
- Truyện truyền vào màn qua `params` (`story`), như hai màn đang đọc; không đổi `FeatureViewProps`.
- «Bộ công cụ» vẫn là trang riêng: mở bằng `commands.navigate` tới `#/p/toolset?story=…`, không sửa `App.svelte`. Hai màn khai `feature` ở `register.ts` và `viewCommands` phải chuyển nó đi (nay gắn cứng `null`) để ca 7 chạy.
- Bảng lệnh có thêm **«Mở Bộ công cụ của Truyện này»**, cũng theo khung vừa viết (MD-137); câu «đang tắt» của tab kèm lối đó.
- Bỏ tiêu đề lớn và nút quay lại; Esc ở gốc màn trả focus về tab đang chọn trên dải, không đóng tab; tab ẩn không nhận Esc.
- Mở từ trang Truyện, địa chỉ cũ, và Soạn thảo khi chưa có Chương nào là việc của P-F61: tới lúc đó liên kết ở trang Truyện vẫn mở trang riêng như nay.
- Mục tiêu viết nằm trong tab Hành trình viết như nay, không tách tab riêng: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhớ tab qua lần mở app ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 6, 7 đỏ trước khi sửa.
- [ ] Bộ thử của hai màn đạt, chỉ đổi cách mở.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nội dung hai màn.

## Bàn giao

Điền trước khi mở PR.
