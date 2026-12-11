# P-T03 · Bất biến, bảng ca và dòng MHT cho N3 (văn bản Unicode và tiếng Việt)

- **Làn** TL · **Bước** Đợt 2 · **Cỡ** M · **Hạng** TL · **Trạng thái** cho_duyet · **Nhận** lethihaha
- **Cần có trước** —; **Mở khóa** P-C11, P-C12, P-D04 và mọi phiếu Cơ chế N3 về sau

## Mục lục đọc

**7 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T03`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Hiệu chỉnh so với bản tổng hợp gốc | 32–38 | 177 |
| 2 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Việc làm trước cho mỗi nhóm | 39–55 | 232 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.1. Neo văn bản và ba trục tự sự | 303–328 | 978 |
| 4 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | Quy tắc phân định khi triển khai | 41–50 | 357 |
| 5 | `docs/phieu/P-B31-phong-chu-viet-dau-chong.md` | Mục tiêu | 18–23 | 169 |
| 6 | `docs/phieu/P-A04-vong-ghi-ban-van.md` | Miền hỗ trợ | 29–33 | 103 |
| 7 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–36 | 1.463 |

Ngoài bảng: đọc `docs/phat-trien/sqlite/bo_dau.py` (đầu tệp, phần giải thích phiên bản 1) và `docs/hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md` dòng 169–175 (đếm ký tự theo UAX #29, Telex và VNI).

## Mục tiêu

Trước phiếu Cơ chế đầu tiên của N3, đặc tả có một bảng bất biến và một bảng ca cho văn bản Unicode và tiếng Việt, kèm dòng MHT; bảng có cột "đang soạn IME" và một hàng hiển thị dấu chồng nối với ca đo của P-B31. Kiểm bằng cách: người duyệt đọc từng bất biến và không tìm ra đầu vào hiểu được hai cách.

## Nội dung phải viết

Đặt ở **Đặc tả 17, mục mới 6.8 "Văn bản Unicode và tiếng Việt: bất biến và bảng ca"**. Mỗi bất biến kèm một ví dụ số "đầu vào → kết quả", định nghĩa ngay thuật ngữ mới.

**Bất biến** phải trả lời được (gợi ý, người viết sửa theo đặc tả):
- Nội dung lưu giữ nguyên từng byte (P-A04) và **khóa dùng để tìm** là dạng nào; chuỗi NFC `ếX` và NFD tương đương tìm ra nhau không (đối chiếu `bo_dau.py` phiên bản 1 và ca TT-12).
- Vị trí đo bằng gì ở từng chỗ: UTF-16 (neo, giao diện), byte (SQLite), cụm ký tự (đếm chữ, UAX #29); ví dụ chuỗi có dấu chồng NFD, emoji ghép ZWJ, khoảng trắng không ngắt cho ba số khác nhau.
- Tìm cụm vắt qua ranh giới đoạn, và qua ranh giới giữa hai nhãn định dạng, có khớp không.
- Surrogate lẻ và ký tự điều khiển khi nhập: từ chối, thay hay giữ.
- Dán văn bản: giữ nguyên byte hay đổi sang NFC.

**Bảng ca.** Hàng: thao tác (lưu, đóng, đổi tab, tìm, đếm chữ, neo, hiển thị). Cột: dạng chuỗi (NFC, NFD, hỗn hợp, ZWJ, khoảng trắng không ngắt, surrogate lẻ) **và cột "đang soạn IME"** (đang giữa tổ hợp Telex hoặc VNI khi lưu, đóng, đổi tab: bản lưu có gồm chuỗi chưa chốt không). Mỗi ô một kết quả.

**Hàng hiển thị dấu chồng.** Một hàng riêng cho ấ ầ ắ ằ ế ề ố ồ (hoa và thường), NFC và NFD: chữ hiện đúng, dấu nằm trên chữ, không tách rời. Ô này **nối với ca 6 của P-B31** (đo bề rộng NFC và NFD trên WebView2, ca Người kiểm); ghi tên ca đó thay vì viết lại phép đo. Hạ tầng dữ liệu của hàng này là bộ chuỗi mẫu **P-D05**.

**Dòng MHT.** Thêm vào `docs/quy-trinh/mien-ho-tro.md` dòng **MHT-12** (P-T02 giữ MHT-07 đến MHT-11 cho N4 và N1; quyết định TL 11/12 sau duyệt vòng 1 #150, để hai PR không trùng số; đổi số thì sửa cả mọi chỗ dẫn tới) cho: dạng Unicode trong miền, bộ gõ trong miền (Telex, VNI trên Windows), surrogate lẻ, khoảng trắng không ngắt, ZWJ.

## Phạm vi sửa

`docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` (chỉ thêm mục 6.8), `docs/quy-trinh/mien-ho-tro.md` (chỉ thêm dòng), mô tả PR. Không chạm mã, `bo_dau.py` hay `bo_dau_mau.json`.

## Hợp đồng

Không đổi.

## Dữ liệu

Không.

## Miền hỗ trợ

- Trong miền của phiếu: dòng MHT mới là đầu ra, người viết đề xuất, chủ dự án chốt.
- Ngoài miền: bảng mã cũ TCVN3, VNI-Windows (N9, phát hiện và báo, không chuyển); chữ ngoài tiếng Việt và Latin (CJK, RTL) ở mức tìm và đếm.
- **Câu hỏi cho chủ dự án (bắt buộc đặt ở Bàn giao):** có đổi sang NFC khi dán không. Hiện giữ nguyên byte theo P-A04. Người viết ghi hai phương án kèm hệ quả cho tìm kiếm, neo và ca đo P-B31, chọn mặc định "giữ nguyên byte" nếu chủ dự án chưa trả lời, và viết bất biến theo mặc định đó với dòng **Cần chốt**.

## Tiến độ

- [x] Bất biến
- [x] Bảng ca có cột IME và hàng dấu chồng
- [x] Dòng MHT
- [x] Câu hỏi NFC khi dán ở Bàn giao
- [x] Chạy bộ kiểm; ghi Bàn giao

## Nghiệm thu

- [x] Mỗi bất biến có ví dụ số, nêu rõ đơn vị vị trí (byte, UTF-16 hay cụm ký tự)
- [x] Bảng ca có cột "đang soạn IME" và hàng dấu chồng trỏ tới ca 6 của P-B31
- [x] Mỗi ô có đúng một kết quả; không ô nào ghi "tùy"
- [x] Dòng MHT đủ trong miền, ngoài miền và hành vi khi ngoài miền
- [x] Hai bộ kiểm đặc tả và mọi `tools/check_*.py` đạt; `check_phieu_doc.py --fix` không báo lỗi

## Không làm

Không viết mã, bộ thử hay bộ chuỗi mẫu (P-D05); không đổi quy tắc giữ byte của P-A04; không đổi `bo_dau.py`.

## Bàn giao

- **Đã đọc 12/12 mục bước + 7/7 mục phiếu.** Đối chiếu khóa tìm, số đếm và IME qua `bo_dau.py`, tài liệu 05, 17 §6.2, ED-03/04 và P-B04. Tra ca 3/6 P-B31 để dẫn đúng ca. Tra khung Bàn giao, mẫu PR và danh sách tự duyệt TL.
- **Đã xong** Đặc tả 17 §6.8 có tám bất biến và bảng ca. Miền N3 mang mã MHT-12 (đổi từ MHT-07 theo quyết định TL 11/12, vì P-T02 giữ MHT-07 đến MHT-11). Commit đặc tả `e1650f9`. [Mục 6.8](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#unicode-va-tieng-viet)
- **Kiểm** Rust fmt/clippy/test đạt (431 ca đạt, 2 bỏ qua). `kiem_tra.py` 1878/0, `kiem_hop_dong.py` 213/0, mọi `tools/check_*.py` và ba lệnh pnpm đạt. `check_phieu_doc.py --fix` 61/0 trên bản sao. Ba mục lục ngoài phạm vi có cảnh báo cột Dòng/Chữ. Đối chiếu 8 ví dụ số và 13 ví dụ FTS5.
- **Còn mở** Chủ dự án duyệt MHT và chốt cách dán. P-D05 tiếp tục bộ chuỗi mẫu. P-B31 tách phép đo ở ca 3 và quan sát WebView2 ở ca 6, §6.8 dẫn cả hai. Ca 6 chờ Người kiểm P-B31.
- **Tiêu hao** Một phiên thực hiện sau khi phiếu đủ điều kiện. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo trong phiên.

**Câu hỏi cho chủ dự án**

1. Khi dán `e\u0302\u0301X`, giữ nguyên 6 byte hay đưa về NFC còn 4 byte? Mặc định là giữ nguyên byte, phù hợp P-A04. Cả hai phương án trả cùng kết quả tìm; offset scalar của `X` trong đoạn gốc là 3 nếu giữ byte và 1 nếu dán thành NFC. Nếu chọn NFC, chỉ chuẩn hóa lúc dán mới và vẫn thử hiển thị đầu vào NFD ở ca 6 P-B31 qua một Doc giữ NFD, vì lượt dán khi đó chỉ kiểm đường chuyển sang NFC.
2. Có chốt chờ Telex/VNI kết thúc và ghi bền trước khi đóng hoặc đổi tab không? Có từ chối cả lượt dán gặp `Cc` ngoài tab và xuống dòng hợp lệ không?
3. Phiếu gợi ý UTF-16 cho neo. §6.8 áp dụng đúng §6.1, dùng UTF-16 trong editor và Unicode scalar khi lưu neo. Xác nhận hai đơn vị này làm căn cứ cho các phiếu triển khai?
