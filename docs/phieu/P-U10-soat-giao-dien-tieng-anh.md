# P-U10 · Mở giao diện tiếng Anh cho bản phát hành: soát mọi màn, sửa chỗ tràn chữ

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Mọi màn của app.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07: giao diện tiếng Anh có trước beta. Câu cho TL ở [#1983](https://github.com/nguyenvanhoang0/Lilikan/pull/1983). TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md). TL sửa 2/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1330.md).

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-U15](P-U15-lich-tieng-anh.md), [P-U05](P-U05-chon-ngon-ngu-giao-dien.md), [P-U06](P-U06-chu-do-loi-sinh-theo-ngon-ngu.md), [P-U07](P-U07-ban-anh-khung-va-vung-viet.md), [P-U08](P-U08-ban-anh-cai-dat-va-du-lieu.md), [P-U09](P-U09-ban-anh-wiki-quan-he-timeline.md); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**2 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U10`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thuat-ngu-tieng-anh.md` | dòng 1–83 | 1–83 | 1.010 |
| 2 | `app/src/lib/i18n/translate.ts` | dòng 1–57 | 1–57 | 319 |

## Mục tiêu

Người viết chỉ biết tiếng Anh cài app, viết, sao lưu, phục hồi mà không gặp chữ Việt nào của app, không nút nào bị cắt chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mọi màn, hộp, menu, thông báo ở giao diện Anh | không còn chữ Việt, không mã khóa; hai phép thử. Một, câu Anh giống hệt câu Việt thì phải nằm trong danh sách cho phép (Timeline, Wiki, phím tắt), vì khoảng 210 câu Việt không có dấu. Hai, đi hết các đường dẫn bằng kho mẫu **toàn tiếng Anh** rồi dò chữ có dấu, để bắt chữ viết thẳng trong mã |
| 2 | 1.100 và 1.440 px, sáu chủ đề | không tràn, không đè, không cắt mất phần quan trọng; nhãn bị rút gọn có chú giải |
| 3 | Menu, hàng nút, tab, cột có bề rộng cố định | vừa cả hai ngôn ngữ; ưu tiên chữ ngắn hơn trước khi nới khung |
| 4 | Số 1 và số nhiều ở mọi câu đếm | đúng |
| 5 | Một tên gọi ở nhiều màn | theo bảng thuật ngữ; lệch thì sửa `en.json` |
| 6 | Trình đọc màn hình | `lang` của trang và tên điều khiển đúng ngôn ngữ |
| 7 | Bộ Playwright chính | chạy một phần ở tiếng Anh: luồng viết, lưu lỗi, sao lưu, phục hồi, nhập gói |
| 8 | Thiếu câu Anh ở PR sau này | CI đỏ: đổi cảnh báo của `tools/check_i18n.py` thành lỗi |
| 9 | Bản phát hành | chọn được English; «Theo hệ thống» và lối ở màn đầu chạy thật (gỡ cả ba chốt của P-U05) |
| 10 | Lịch ở Truyện tiếng Anh, sau [P-U15](P-U15-lich-tieng-anh.md) | soát trên màn: nhãn ngày, tên bậc, ô nhập ngày đều một thứ tiếng |

## Phạm vi sửa

`app/src/lib/` (chỉ bố cục và `en.json`), `app/src/app/`, `app/tests/`, `tools/check_i18n.py`, `.github/workflows/kiem.yml` nếu ca 7 cần (phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Ảnh chụp từng màn ở tiếng Anh, 1.100 px, để người duyệt xem một lượt.
- Ca 7 thêm không quá 10% thời gian Playwright.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề.
- **Ngoài miền:** dịch trang web, tài liệu trợ giúp ngoài app.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** dùng app bằng tiếng Anh một buổi viết trên Windows.

## Không làm

Đổi câu Việt.

## Bàn giao

Điền trước khi mở PR.
