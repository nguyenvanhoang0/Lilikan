# P-U05 · Chọn ngôn ngữ giao diện Việt, Anh: hạ tầng chữ, số nhiều, ngày giờ và ô ở Cài đặt

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Mọi màn của app.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07: giao diện tiếng Anh có trước beta. Thiết kế: L3 mục 9. TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md). TL sửa 2/1 theo [kiểm định mã nguồn 15:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/1548.md), mục 1. TL sửa 2/1 theo [kiểm định mã nguồn 2/1 19:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/1948.md).

- **Làn** C · **Bước** Đợt 5 (trước beta) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-U10](P-U10-soat-giao-dien-tieng-anh.md)

## Mục lục đọc

**3 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U05`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/i18n/translate.ts` | dòng 1–57 | 1–57 | 319 |
| 2 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 108–118 | 108–118 | 151 |
| 3 | `docs/quy-trinh/thuat-ngu-tieng-anh.md` | dòng 1–83 | 1–83 | 1.010 |

- **Gấp** (TL 2/1): mọi phiếu có chữ sau này phụ thuộc cách viết ở đây.

## Mục tiêu

Cài đặt › Giao diện › «Ngôn ngữ giao diện»: Theo hệ thống, Tiếng Việt, English. Chọn English giữa lúc viết: menu, nút đổi ngay; bài đang mở, con trỏ, vùng chọn, chỗ cuộn và các tab còn nguyên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; đổi lại tiếng Việt | như Mục tiêu; không nạp lại trang, chữ chưa lưu không mất |
| 2 | «Theo hệ thống», Windows tiếng Việt; Windows tiếng khác | tiếng Việt; tiếng Anh |
| 3 | Máy đã dùng app từ trước bản này, Windows tiếng Anh, chưa từng chọn | **giữ tiếng Việt**: cập nhật không được tự đổi chữ của người đang dùng |
| 4 | Lần mở đầu tiên trên máy mới | màn đầu có lối đổi ngôn ngữ ngay, ghi bằng chính ngôn ngữ đó («English», «Tiếng Việt») |
| 5 | Câu Anh còn thiếu | hiện câu Việt, cảnh báo khi dev; không bao giờ hiện mã khóa |
| 6 | `{count\|chapter\|chapters}` với 1, 0, 2 | «1 chapter», «0 chapters», «2 chapters»; câu Việt không đổi cách viết |
| 7 | Ngày, giờ, số, «2 ngày trước», tên ngôn ngữ, xếp A–Z ở khoảng 25 chỗ đang ghi cứng `"vi"` | theo ngôn ngữ giao diện, qua **một** tệp chung; xếp tên truyện, hồ sơ vẫn đúng với chữ Việt |
| 7a2 | Tên có số: «Tầng 1», «Tầng 2», «Tầng 9», «Tầng 10», «Tầng 11» ở danh sách Wiki, hộp gộp hồ sơ, Ý tưởng, Timeline, ô chọn chung, Bảng lệnh | 1, 2, 9, 10, 11 ở mọi nơi: một phép xếp tên có so số (`numeric`) ở `app/src/lib/text/`, hàng 7 dùng chính phép đó. Kệ Truyện ở lõi để nguyên, ghi ở Bàn giao |
| 7b | **Đọc** số tác giả gõ ở năm nơi chỉ hiểu dấu chấm kiểu Việt (`parseTarget`, `parseFirstChapter`, `parseLength`, `readNumber`, `numberProblem`): giao diện tiếng Anh điền sẵn «1,000» rồi báo số sai, hay hiểu «1,440» là 1,44 | một hàm đọc đặt cạnh hàm viết ở tệp chung, cả năm nơi gọi. Ca: số nào app viết ra thì đọc lại đúng số đó, ở cả hai ngôn ngữ. Ô trường của Wiki vẫn không đoán «1.500» |
| 8 | Chữ của tác giả, `lang` của vùng viết, bộ đếm, cột Kiểm tra | theo ngôn ngữ tài liệu, không đổi |
| 9 | Chữ viết cứng trong màn, ngoài `t()` | không còn; phép kiểm đỏ khi có chỗ mới |
| 10 | Chữ tính sẵn một lần lúc nạp tệp (hằng ngoài thành phần) | đổi theo khi đổi ngôn ngữ; phép kiểm đỏ khi gọi `t()` ở cấp tệp |
| 11 | Bảng lệnh, Mở nhanh khi giao diện là tiếng Anh | tìm được bằng cả tên Anh lẫn tên Việt không dấu |
| 12 | Hai cửa sổ; kho chỉ đọc | đổi cùng lúc; kho chỉ đọc thì đổi được trong lần mở app này, không ghi, có dòng nói rõ (thiết lập «của máy» nằm trong tệp của kho); ô này không khóa cùng các ô khác |
| 12b | Màn mở kho, màn lỗi, lúc chưa có kho nào mở | theo bản chép trên máy, như chủ đề |
| 13 | Nháp rời còn **trống** tạo từ trước khi đổi ngôn ngữ của Thư viện, nay mở lại (câu hỏi ở [#1983](https://github.com/nguyenvanhoang0/Lilikan/pull/1983)) | lấy ngôn ngữ hiện hành, như Truyện trống; nháp đã có chữ thì giữ nguyên |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử (ca 13); `app/src/lib/i18n/`, `app/src/lib/text/` (tệp định dạng chung), `app/src/lib/features/settings-general/`, mọi tệp `app/src/` có `"vi"` ghi cứng hay chữ ngoài `t()` (chỉ đúng chỗ đó), `app/index.html`, `app/tests/`; `tools/check_i18n.py` mới (phiếu cho phép); `crates/lilikan-core/src/foundation/n6_framework/configuration/` nếu ca 3 cần; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Khóa `ui.lang` đã có trong `danh_muc_ma.toml`. Không migration.

## Hợp đồng

- Câu Anh ở `en.json` cạnh từng `vi.json`; đường nạp phải nhận `../features/*/en.json`.
- `t()` giữ chữ ký; ngôn ngữ là trạng thái `$state` ở `i18n/`, để màn tự vẽ lại. Đừng đổi từng nơi gọi.
- `tools/check_i18n.py`: khóa lệch giữa hai tệp, tham số lệch, `t()` ở cấp tệp, chữ Việt ngoài `vi.json`. Thiếu câu Anh chỉ **cảnh báo** tới khi [P-U10](P-U10-soat-giao-dien-tieng-anh.md) chuyển thành lỗi.
- **Bản phát hành** chưa có tiếng Anh tới khi P-U10 gộp, ở cả ba chỗ: ô chọn không có English, «Theo hệ thống» luôn ra tiếng Việt, lối đổi ở màn đầu ẩn. Bản dev và bộ thử thì có. Một ca thử trên bản phát hành.
- Không dịch ở phiếu này, trừ màn Cài đặt ngôn ngữ và lối ở màn đầu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** ngôn ngữ thứ ba; chữ viết từ phải sang trái; cài đặt vùng riêng cho ngày, số.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 có chữ chưa lưu.
- [ ] Bộ thử giao diện tiếng Việt đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dịch các màn ([P-U07](P-U07-ban-anh-khung-va-vung-viet.md), [P-U08](P-U08-ban-anh-cai-dat-va-du-lieu.md), [P-U09](P-U09-ban-anh-wiki-quan-he-timeline.md)); chữ do lõi sinh ([P-U06](P-U06-chu-do-loi-sinh-theo-ngon-ngu.md)).

## Bàn giao

Điền trước khi mở PR.
