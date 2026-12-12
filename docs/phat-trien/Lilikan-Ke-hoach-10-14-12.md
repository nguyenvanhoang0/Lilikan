# Kế hoạch 10–14/12: chạy khi tài khoản Claude điều phối gần hết hạn mức

- **Tạo lúc** 2026-12-10 20:05 (UTC+07:00)
- **Ảnh hưởng đến** [Trạng thái điều phối](Lilikan-Trang-thai-dieu-phoi.md) (đợt 2: thêm luồng thiết kế, TL nháp do GPT); [phieu-viec.md](../quy-trinh/phieu-viec.md) (người viết phiếu nháp).
- **Bản sửa của** Không có.

## Tình hình

- Claude C1 (điều phối) còn 20% đến thứ Hai 14/12: chỉ dùng để chốt và gộp, không viết phiếu. Claude C2 còn 100%: dành cho canvas.
- GPT: G1 (x1), G2–G5 (x2), rảnh. Từ nay đến thứ Hai, **GPT gánh cả phần viết phiếu nháp**; chủ dự án chốt câu hỏi; C2 làm việc cần canvas.
- Mở ngay được: P-B17 (#127, dừng ở ca 4), duyệt P-B20 (#116), P-B23 (#128). Đợt 2 chưa có phiếu lõi.

## Quyết định áp dụng mặc định

Áp dụng từ sáng 11/12 nếu chủ dự án không đổi:

| Câu | Mặc định |
|---|---|
| Ổ đầy, OneDrive | Ổ đầy trong miền (giữ trạng thái, báo lỗi, không hỏng kho). OneDrive, Dropbox trong miền ở mức phát hiện và cảnh báo. Ổ mạng ngoài miền |
| TCVN3, VNI | v0 phát hiện và báo "tệp dùng bảng mã cũ", không chuyển |
| Thiếu WebView2 | Bộ cài kèm trình cài WebView2 chạy ngoại tuyến; lúc chạy vẫn thiếu thì hộp Windows kèm liên kết |
| P-B17 ca 4 | CI kiểm quyết định của adapter qua hàm hộp thoại thay được (Đợi thêm, Mở lại); bấm hộp thật chuyển sang Người kiểm. Lượt mở thứ ba khi lượt hai đang chờ: chung hạn, một hộp |
| P-B21 giờ lưu | v0 ghi "theo lần lưu gần nhất", chưa ghi giờ (không đổi hợp đồng) |
| P-B22 | Kho lần trước: đọc từ sổ đăng ký kho (mục có `open_seq` lớn nhất, MHT-05), không thêm mã thiết lập N6; lệnh đọc `vault_last_get` làm ngay trong P-B22, không còn phiếu C14 (đổi 11/12 chiều, PR TL); đích của màn 4b, 4c là kho của lượt mở vừa lỗi, không phải kho lần trước (sửa 12/12 theo duyệt #154). Nút "Chỉ chỗ mới…" chờ A17 |
| Wiki linh hoạt | Chỉ đưa vào v0 bốn mục đã chốt trong báo cáo 20 ngày (từ điển trường, tham chiếu toàn vẹn, ID gói/tùy chọn, mục tự tạo). Phần còn lại để sau |

## Phân việc đến thứ Hai

| Tài khoản | Việc (theo thứ tự) |
|---|---|
| **G1** (x1) | Tiếp tục P-B17 theo mặc định ca 4 → phiếu sửa bộ thử P-B19 "3 and 5" chập chờn trên Windows (G2 viết phiếu nháp) |
| **G2** (x2) | Duyệt mã P-B20, P-B23 (phần mã, bộ thử; phần hình để C2) → duyệt các PR phiếu nháp của G3–G5 → duyệt P-B17 |
| **G3** (x2) | **TL nháp, chuỗi sao lưu:** bất biến, bảng ca, dòng MHT cho N1, N4; phiếu A15 (khung bộ tệp có điểm mở rộng cho mô-đun), D03, A16, A17. Kèm PR **tệp dùng chung tuần 1** (mã, tham số, lệnh, khóa chữ; khoảng số migration cho từng mô-đun) |
| **G4** (x2) | **TL nháp, chuỗi tìm và xuất:** bất biến N3; phiếu C11 (khung bộ chiếu có chỗ đăng ký), C12, C13, D04, A19 |
| **G5** (x2) | **TL nháp, khung mô-đun:** phiếu khung (migration v0, kho dữ liệu, lệnh tối thiểu) cho M01, M03–M10 dựa trên DDL v0 và hợp đồng đọc có sẵn. M02 Wiki chờ chốt dữ liệu Wiki linh hoạt |
| **C2** (Claude 100%) | Canvas: (1) chốt dữ liệu Wiki linh hoạt thành bảng trường cho G5; (2) thiết kế sao lưu, nhập, xuất, phục hồi (ghi rõ phần đổi dữ liệu cho G3); (3) Duyệt phần hình P-B20, P-B23 |
| **C1** (Claude 20%) | Chỉ gộp PR và trả lời câu chặn. Thứ Hai nhận lại điều phối, viết phiếu Wiki 7B |

Khi phiếu nháp nào gộp và `san_sang`, tài khoản GPT rảnh nhận làm ngay (mỗi x2 tối đa 2 phiên cùng lúc). Người viết phiếu nháp không tự làm phiếu mình viết.

## Quy tắc TL nháp do GPT (đến thứ Hai)

1. Mỗi PR phiếu nháp gồm 3–6 phiếu cùng chuỗi, trạng thái `cho`, nhánh `lam/TL-nhap-<chuỗi>`. Chạy `python3 tools/check_phieu_doc.py --print-step viet-phieu` và làm đúng mục lục đó; `--fix` rồi kiểm đạt trước khi đẩy.
2. Không tự đặt mã, số, tên ngoài PR tệp dùng chung của G3. Câu đặc tả chưa nói: ghi dòng **Cần chốt** kèm đề xuất, không tự chọn.
3. Phiếu Cơ chế có Bất biến kèm ví dụ số, Bảng ca, Miền hỗ trợ có dòng Ngoài miền. Cỡ S, chia nhỏ theo chuỗi; Đầu nhóm chỉ cho phiếu khung.
4. G2 duyệt PR phiếu nháp một lượt (thân tiếng Anh, Ý chính tiếng Việt): đúng đặc tả 09, 15, 17; phụ thuộc đúng; không trùng phạm vi giữa phiếu chạy song song. Chủ dự án gộp và chốt các dòng Cần chốt; phiếu hết Cần chốt thì đổi `san_sang` trong cùng PR hoặc PR kế.

## Lời mở cho phiên TL nháp (G3, G4, G5)

```text
Bạn là TL nháp của Lilikan (repo nguyenvanhoang0/Lilikan), viết phiếu cho chuỗi <CHUỖI>.
Đọc docs/phat-trien/Lilikan-Ke-hoach-10-14-12.md (toàn tệp) và chạy
python3 tools/check_phieu_doc.py --print-step viet-phieu; chỉ đọc thêm đúng các mục đặc tả phiếu cần.
Viết các phiếu: <DANH SÁCH> theo Quy tắc TL nháp trong kế hoạch. Không viết mã.
Nhánh lam/TL-nhap-<chuỗi> từ main mới nhất; --fix, kiểm đạt; mở PR "TL nháp · <chuỗi>".
Trả lời trong phiên bằng tiếng Việt, ngắn: phiếu đã viết, phụ thuộc, các dòng Cần chốt.
```
