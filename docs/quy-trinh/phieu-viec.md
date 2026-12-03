# Lilikan · Quy trình phiếu việc

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [docs/phieu](../phieu/README.md) (mọi phiếu theo mẫu này); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §7 Phiếu việc tối thiểu (bản này là dạng dùng được của bảng đó).
- **Bản sửa của** Không có.

Một phiếu là một kết quả quan sát được, làm xong trong một đến vài phiên, ra một PR. Phiếu ghi đủ để người nhận không phải đọc thêm ngoài các mục phiếu chỉ tới.

## Mã và vị trí

- Tệp `docs/phieu/P-<làn><số>-<mô-tả>.md`, ví dụ `P-A03-vong-ghi-ban-van.md`. Làn theo [SO_HUU.toml](../../SO_HUU.toml): A, B, C, D.
- Danh sách và trạng thái ở [docs/phieu/README.md](../phieu/README.md). Người nhận đổi trạng thái trong cùng PR làm phiếu.

## Trạng thái

`cho` (chưa đủ phụ thuộc) → `san_sang` → `dang_lam` (ghi tài khoản nhận) → `cho_duyet` (đã mở PR) → `xong` (PR đã gộp). Phiếu bị chặn ghi `bi_chan` kèm lý do và phiếu cần có trước.

## Mẫu

```markdown
# P-XNN · <Kết quả quan sát được>

- **Làn** A · **Bước** S1 (15 §4 / Chia nhóm §11) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** P-…; **Mở khóa** P-…

## Mục tiêu
Một câu: sau phiếu này, ai làm được gì, kiểm bằng cách nào.

## Đọc
Chỉ các mục cần, có đường dẫn (theo docs/quy-trinh/chi-duong.md).

## Phạm vi sửa
Thư mục được sửa. Thư mục không được chạm.

## Hợp đồng
Lệnh, kiểu, lỗi, sự kiện, bảng được ghi. Có đổi hợp đồng không (mặc định: không).

## Dữ liệu
Migration nào chạy; dữ liệu mẫu dùng; cách phục hồi khi lỗi.

## Nghiệm thu
Ca cụ thể, có đầu vào và kết quả mong đợi. Lệnh kiểm phải đạt.

## Không làm
Những việc dễ lan sang mà thuộc phiếu khác.

## Bàn giao
(Người làm điền khi xong) commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.
```

## Quy tắc

- **Nhỏ:** sửa dự kiến dưới khoảng 600 dòng mã (không tính kiểu sinh, dữ liệu mẫu). Lớn hơn thì tách.
- **Một làn:** phiếu chạm hai làn tách thành hai phiếu nối nhau, hoặc ghi rõ phần của làn kia là gọi API có sẵn.
- **Không đổi hợp đồng ngầm:** cần đổi DDL, danh mục, lệnh, lỗi, hợp đồng đọc thì mở phiếu `TL` riêng hoặc ghi mục **Hợp đồng** là "đổi", liệt kê bên dùng bị ảnh hưởng; người duyệt quyết.
- **Thiếu đặc tả:** ghi câu hỏi vào mục Bàn giao, chọn cách an toàn nhất trong phạm vi, không tự mở rộng tính năng.
