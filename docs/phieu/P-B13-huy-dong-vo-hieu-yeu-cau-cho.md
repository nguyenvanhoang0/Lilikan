# P-B13 · Hủy đóng vô hiệu yêu cầu đóng đang chờ

- **Làn** B · **Bước** 4 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Khi tác giả hủy thao tác đóng cửa sổ (chọn Tiếp tục viết, hoặc lưu lỗi), không yêu cầu đóng nào còn đang chờ được phép hủy cửa sổ về sau. Tách từ P-B10 ngày 07/12 sau duyệt vòng 4 PR #81 (lỗi R4-01): bấm đóng lần nữa khi hộp xác nhận đang mở bắt đầu một lượt chờ mẫu SD-02; tác giả chọn Tiếp tục viết, sang Chương B và gõ; mẫu trả về thì lượt chờ cũ vẫn hủy cửa sổ và chữ ở B mất.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.2, khối "Bất biến kết phiên" (bất biến 2, 5, 7)
- Duyệt vòng 4 PR #81 (ca R4-01) và bình luận quyết định của chủ dự án trên #81
- Bộ điều phối kết phiên trong `app/src/lib/workspace/writing-session.ts`, `app/src/app/` sau khi P-B10 gộp

## Phạm vi sửa

`app/src/lib/workspace/`, `app/src/app/`, `app/tests/`

## Bất biến (bắt buộc)

1. Mỗi yêu cầu đóng mang một mã thế hệ do bộ điều phối cấp ở cấp cửa sổ.
2. Hủy thao tác đóng (Tiếp tục viết, hoặc lưu lỗi theo bất biến 2) làm mọi yêu cầu đóng đang chờ mất hiệu lực. Ngay trước khi hủy cửa sổ, kiểm lại mã còn hiệu lực; mất hiệu lực thì không hủy.
3. Khi hộp xác nhận đóng đang mở, yêu cầu đóng mới không bắt đầu một lượt chờ mới; nó chỉ đưa focus về hộp xác nhận.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; mọi chuỗi đóng, xác nhận, hủy đóng, điều hướng và gõ qua giao diện trong một cửa sổ; IPC chậm nhưng có kết quả.
- Ngoài miền: như P-B10.

## Tiến độ

- [ ] Viết ca R4-01 trước, đỏ với mã P-B10
- [ ] Cấp và kiểm mã thế hệ cho yêu cầu đóng theo bất biến 1–3

## Nghiệm thu

- [ ] Ca R4-01 (đúng chuỗi của lượt duyệt vòng 4 #81): sau Tiếp tục viết, mẫu SD-02 trả về không hủy cửa sổ; chữ ở B được tự lưu theo nhịp
- [ ] Ca: yêu cầu đóng khi hộp xác nhận đang mở chỉ đưa focus về hộp, không có lượt chờ mới
- [ ] Các ca kết phiên của P-B10 (B10-1 đến B10-10) vẫn đạt
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi vòng lưu, lệnh, hay bộ ghi chẩn đoán.

## Bàn giao

(chưa có)
