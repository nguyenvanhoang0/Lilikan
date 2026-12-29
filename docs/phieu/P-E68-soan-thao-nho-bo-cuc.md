# P-E68 · Soạn thảo nhớ bố cục tab và khung khi mở lại app

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-E49](P-E49-cong-cu-o-khung-phu.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 8. 09 §Soạn thảo đòi nhớ bố cục theo Doc và ngữ cảnh trên máy. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 8 (TL 29/12).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1139) ([P-E84](P-E84-mo-chuong-bat-ky-canh-ban-van.md) đã gộp #1261); **Mở khóa** [P-E49](P-E49-cong-cu-o-khung-phu.md)

## Mục lục đọc

**5 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E68`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 290–297 | 290–297 | 219 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 366–386 | 366–386 | 666 |
| 3 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 1–132 | 1–132 | 637 |
| 4 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 1–90 | 1–90 | 468 |
| 5 | `docs/phieu/P-B95-soan-thao-nhieu-tab-voi-doc-that.md` | dòng 34–95 | 34–95 | 1.444 |

## Mục tiêu

Tác giả đang mở ba tab; tab giữa chia hai khung, Chương 12 cạnh Chương 3. Đóng app, mở lại: đúng ba tab, đúng hai khung, con trỏ ở Chương 12, và Chương 12 là khung sửa được.

## Bất biến

1. **Mở lại không bao giờ mất chữ và không tự xin quyền sửa cho khung phụ.** Chỉ khung chính của tab đang mở xin quyền, theo Bất biến 2 và 5 của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md).
2. Bố cục hỏng, cũ, hay trỏ Doc không còn thì bỏ **đúng khung đó**, các khung khác vẫn mở; không còn khung nào thì mở như hôm nay.
3. Bố cục là thiết lập **trên máy**, theo kho; không vào gói sao lưu.
4. Điểm Viết tiếp thắng khi trái nhau: bấm Viết tiếp hay mở thẳng một Chương thì theo điều tác giả vừa bấm.
5. Ghi bố cục không chặn gõ, không tạo lượt lưu nội dung.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Một Chương trong bố cục đã vào Lưu trữ hoặc đã xóa | tab khác đủ; khung đó bỏ, có một câu |
| 3 | Đổi kho; mở lại kho cũ | mỗi kho một bố cục |
| 4 | Tắt ngang ngay sau khi chia khung | mở lại theo lần ghi gần nhất, không lỗi |
| 5 | Khung phụ là bản cũ hay So sánh ([P-E25](P-E25-noi-cot-phien-ban.md)) | mở lại chỉ đọc đúng mốc, hoặc bỏ khung |
| 6 | Dữ liệu bố cục của bản app mới hơn | bỏ qua, mở như hôm nay, không ghi đè |
| 7 | Cửa sổ hẹp hơn lần trước | xếp chồng theo luật 25/12, không mất tab |
| 8 | Đổi bố cục mười lần, không gõ gì, đóng app | không có thế hệ sao lưu mới, mốc kho không đổi |
| 9 | `ed.restore_tabs` tắt; kho chỉ đọc | mở như hôm nay; vẫn nhớ bố cục |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/app/StudioPage.svelte`, `app/src/lib/workspace/`, `app/src/lib/bridge/`, `app/tests/`. Chỗ lưu: **một tệp theo máy ở ngoài kho, theo mã kho**. Không dùng `cfg_local_set`: nó ghi vào tệp bản làm việc, làm tăng mốc kho nên bản sao lưu bị coi là cũ và đẩy bớt thế hệ có ích; kho chỉ đọc thì không ghi được. Adapter cần lệnh đọc, ghi tệp này thì nêu tên ở kế hoạch.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** dạng lưu, chỗ lưu, lúc ghi.
- Dạng lưu có số phiên bản và **chỗ cho khung không phải Doc** (loại màn, tham số), để P-E49 thêm mà không đổi dạng. Khung lạ ở bản này thì bỏ khung.
- Khóa `ed.restore_tabs` («Khôi phục tab khi mở lại», mặc định bật) đã có trong danh mục: tắt thì mở như hôm nay.
- Sửa ca 22 của P-B95 («mở lại app: một tab, một khung») theo phiếu này, nêu ở PR.
- Cùng tệp này nhớ **cột công cụ** theo máy: thứ tự và ẩn hiện trên ray, bề rộng, bảng đang mở của từng tab ([HD-61](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2210-cot-cong-cu.md)). Trong phiên thì [P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) đã giữ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 20 tab; một cửa sổ.
- **Ngoài miền:** bố cục theo từng Truyện; đồng bộ giữa hai máy.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 3 đỏ trước khi sửa.
- [ ] Bộ thử của P-B95 đạt, chỉ sửa ca 22.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** đóng, mở lại app trên Windows với ba tab.

## Không làm

Mở Wiki, Timeline trong khung (P-E49).

## Bàn giao

Điền trước khi mở PR.
