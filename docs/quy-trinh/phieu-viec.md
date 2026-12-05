# Lilikan · Quy trình phiếu việc

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [docs/phieu](../phieu/README.md) (mọi phiếu theo mẫu này); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §7 Phiếu việc tối thiểu (bản này là dạng dùng được của bảng đó). Cập nhật 05/12: trường **Loại**, mục **Miền hỗ trợ**, điều kiện `san_sang`, câu hỏi cho chủ dự án.
- **Bản sửa của** Không có.

Một phiếu là một kết quả quan sát được, làm xong trong một đến vài phiên, ra một PR. Phiếu ghi đủ để người nhận không phải đọc thêm ngoài các mục phiếu chỉ tới.

## Mã và vị trí

- Tệp `docs/phieu/P-<làn><số>-<mô-tả>.md`, ví dụ `P-A03-vong-ghi-ban-van.md`. Làn theo [SO_HUU.toml](../../SO_HUU.toml): A, B, C, D.
- Danh sách và trạng thái ở [docs/phieu/README.md](../phieu/README.md). Người nhận đổi trạng thái trong cùng PR làm phiếu.

## Trạng thái

`cho` (chưa đủ phụ thuộc) → `san_sang` (đủ phụ thuộc và mục **Miền hỗ trợ** đã điền) → `dang_lam` (ghi tài khoản nhận) → `cho_duyet` (đã mở PR) → `xong` (PR đã gộp). Phiếu bị chặn ghi `bi_chan` kèm lý do và phiếu cần có trước.

## Mẫu

```markdown
# P-XNN · <Kết quả quan sát được>

- **Làn** A · **Loại** nen / hop-dong / nghiep-vu · **Bước** S1 (15 §4 / Chia nhóm §11) · **Cỡ** S/M · **Trạng thái** san_sang · **Nhận** —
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

## Miền hỗ trợ
Các mã MHT của [mien-ho-tro.md](mien-ho-tro.md) áp dụng cho phiếu này, và điều phiếu cần thêm (đầu vào nào phải xử lý đúng, đầu vào nào chỉ cần từ chối). Không có điều gì mới thì ghi "Chỉ các mã MHT trên". Mã chỉ phải phủ miền này.

## Tiến độ
3–5 bước con có ô đánh dấu, theo thứ tự làm. Hết phiên giữa chừng: tick tới đâu, mở PR nháp, phiên sau tiếp từ ô chưa tick.

## Nghiệm thu
Ca cụ thể, có đầu vào và kết quả mong đợi. Ca chỉ người kiểm được (chạy trên Windows, gõ IME, cảm nhận độ mượt, ảnh chụp) ghi **Người kiểm:** ở đầu; AI không tự tick ca này. Lệnh kiểm phải đạt.

## Không làm
Những việc dễ lan sang mà thuộc phiếu khác.

## Bàn giao
(Người làm điền khi xong) commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.
**Câu hỏi cho chủ dự án:** đặc tả chưa nói, hoặc ca ngoài miền đáng lo (nêu đầu vào và điều đã chọn).
```

## Quy tắc

- **Nhỏ:** sửa dự kiến dưới khoảng 600 dòng mã (không tính kiểu sinh, dữ liệu mẫu). **Cỡ** S dưới khoảng 250 dòng, M đến 600; ước lớn hơn là L và phải tách trước khi giao. Dấu hiệu cần tách: quá 5 lệnh, hoặc gom hai cơ chế độc lập (ví dụ chạy migration và hàng ghi).
- **Tách mà vẫn song song:** phiếu đầu đặt API hoặc quy ước (chữ ký hàm, thư mục, cách gom) trong mục Hợp đồng; phiếu sau giữ nguyên để các phiếu khác không phải chờ.
- **Một làn:** phiếu chạm hai làn tách thành hai phiếu nối nhau, hoặc ghi rõ phần của làn kia là gọi API có sẵn.
- **Không đổi hợp đồng ngầm:** cần đổi DDL, danh mục, lệnh, lỗi, hợp đồng đọc thì mở phiếu `TL` riêng hoặc ghi mục **Hợp đồng** là "đổi", liệt kê bên dùng bị ảnh hưởng; người duyệt quyết.
- **Thiếu đặc tả:** ghi câu hỏi vào mục Bàn giao (**Câu hỏi cho chủ dự án**), chọn cách hẹp và an toàn nhất trong phạm vi, không tự mở rộng tính năng. Chủ dự án trả lời song song, không đợi hết các vòng duyệt.
- **Miền hỗ trợ là điều kiện `san_sang`:** người viết phiếu điền mục **Miền hỗ trợ** trước khi đổi `cho` sang `san_sang`. Phiếu đụng một ranh giới chưa có dòng MHT thì thêm dòng bằng phiếu `TL` trước.
- **Loại phiếu quyết định mục duyệt:** `nen`, `hop-dong`, `nghiep-vu` theo bảng ở [duyet-pr.md](duyet-pr.md) §8.
- **Quy ước đóng băng theo đợt:** phiếu giữ quy ước lúc mở; đổi quy ước chỉ áp cho phiếu mở sau đó ([duyet-pr.md](duyet-pr.md) §8).
