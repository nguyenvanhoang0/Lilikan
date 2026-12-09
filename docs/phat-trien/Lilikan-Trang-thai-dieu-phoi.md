# Lilikan · Trạng thái điều phối

- **Tạo lúc** 2026-12-08 21:30 (UTC+07:00)
- **Ảnh hưởng đến** [docs/phieu](../phieu/README.md) (phiếu đang mở, quyết định chờ); [phieu-viec.md](../quy-trinh/phieu-viec.md) (Quyết định của TL). Tệp này thay cho việc giữ trạng thái trong một cuộc trò chuyện điều phối kéo dài.
- **Bản sửa của** Không có.

Mỗi đợt mở **một cuộc trò chuyện điều phối mới**. Cuộc mới chỉ đọc tệp này, không đọc lại các cuộc trước. Quyết định 08/12: cuộc điều phối đợt đầu kéo quá 130 lượt, dùng chung hạn mức với tài khoản Claude làm làn B, trong khi trạng thái thật đã nằm trong repo.

Cách dùng: TL cập nhật tệp này trong cùng PR với mọi thay đổi trạng thái lớn (đóng đợt, chốt quyết định, mở phiếu mới). Trạng thái từng phiếu xem bằng `python3 tools/check_phieu_doc.py --status`, không chép vào đây.

## Đợt hiện tại

- **Đợt đầu (bước 0–4)**: xong 08/12, 39 phiếu. Nghiệm thu người kiểm P-B10 trên Windows đạt.
- **Đợt 2 (bước 5–6, tới ứng viên beta)**: chưa viết phiếu. Viết theo [phieu-viec.md](../quy-trinh/phieu-viec.md), gồm dấu Cơ chế và UI/UX. Hai phiếu hạ tầng P-A14 và P-B19 đi đầu.
- **Việc làm trước đợt 2** ([Nhóm ca biên](Lilikan-Nhom-ca-bien-2026-12-08.md)): bất biến, bảng ca, dòng MHT và hạ tầng thử cho N1 (sao lưu, chỉ mục), N3, N4, N7, N8, N9, N13. Chốt trước: OneDrive và đĩa đầy trong hay ngoài miền (đặc tả 15 §4 bước 3 đòi giữ trạng thái khi đầy ổ, MHT chưa có dòng); TCVN3, VNI-Windows có nhập ở v0 không; WebView2 thiếu thì báo hay tự cài.
- Kế hoạch các đợt sau: đợt 3 gồm 7A–7F, đợt 4 gồm 8A–8C và 9, đợt 5 gồm bước 10 và phát hành ([15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4).

## Quyết định đang chờ chủ dự án

| Phiếu | Cần chốt |
|---|---|
| P-B16 | Hạn chờ giao diện trả lời yêu cầu đóng (tham số mới); WebView2 sập thì tự tải lại hay hỏi trước, giới hạn số lần |
| P-B17 | Plugin single-instance hay tự làm qua khóa tệp; cửa sổ cũ đang kẹt thì làm gì |
| P-C10 | Căn cứ phân biệt `crash`, `forced_close`, `unknown` trong v0; cách đo `library_ready` |
| P-A14 | Đồng hồ dạng trait đối tượng hay tham số kiểu; điểm ngắt tự viết hay thư viện |
| P-B19 | Đồng hồ giả của Playwright và `node:test`, hay lớp đồng hồ tiêm vào `Autosave` |
| P-B20 | Canvas A0 đổi 09/12 ([ghi chép](../thiet-ke/README.md#0912--thư-viện-và-trang-truyện-a0)): thanh tiến độ Quyển ở v0; nơi nhớ kiểu xem Cột / Lưới; thẻ "Một mạch" hay giữ mục Ngoài Quyển; ngoại lệ cho quy tắc dropdown với hàng tab điều hướng |

Sau khi chốt: TL điền Bất biến, Bảng ca (phiếu Cơ chế), bỏ dòng Cần chốt, chuyển `san_sang`. Mỗi quyết định ghi kèm ví dụ số.

## Quy trình đã đổi trong đợt đầu, cần nhớ khi điều phối

- Bước 0 kiểm điều kiện (`--gate`) rồi mới đọc. Đọc theo mục lục (`--print`, `--print-step`).
- Phiếu Cơ chế: có Bất biến, Bảng ca, Ngoài miền trước khi giao. Phiên đầu chỉ nộp kế hoạch (`duyet-ke-hoach`).
- Mốc dừng cứng: một phiếu mỗi phiên; ngữ cảnh khoảng 150k; họ lỗi lần thứ 3.
- Bàn giao gọn (khoảng 400 chữ), có dòng Tiêu hao. Báo cáo duyệt có giới hạn độ dài. Không commit chỉ để ghi CI.
- Bảng phiếu trong README sinh tự động; PR của phiếu không sửa README.
- Mỗi phiếu có **Hạng** (TL, Thẳng, Thường, Cơ chế, Đầu nhóm): quyết định độ sâu tự kiểm, độ sâu vòng 1 (sâu hơn một lớp) và giới hạn vòng (dự kiến + 1). Phiếu bốn đặc điểm rủi ro trở lên thì tách trước khi giao.
- Quy trình đóng băng trong đợt; chỉ đổi giữa hai đợt. Cuối đợt so số vòng thật với dự kiến theo hạng.

## Liên kết ngoài repo

- Canvas thiết kế (chuẩn UI): https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42
- Trang quản lý phiếu và prompt: https://claude.ai/artifact/EcTpZgBtWYbRiER43wNV59
- Tổng kết đợt đầu (Sheet): https://claude.ai/artifact/2vwq87oKPmPpA2jmk72314

## Lời mở cho cuộc điều phối mới

```text
Bạn điều phối Lilikan (repo nguyenvanhoang0/Lilikan). Chỉ đọc theo thứ tự:
1. docs/phat-trien/Lilikan-Trang-thai-dieu-phoi.md
2. python3 tools/check_phieu_doc.py --status
3. python3 tools/check_phieu_doc.py --print-step viet-phieu
Không đọc lại các cuộc trò chuyện trước. Việc của đợt này: <ghi việc>.
```
