# Lilikan · Danh sách kiểm khi duyệt PR

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [.github/pull_request_template.md](../../.github/pull_request_template.md) (người mở PR điền theo cùng các mục).
- **Bản sửa của** Không có.

Người duyệt (bạn, hoặc một AI khác duyệt chéo trước khi bạn duyệt lần cuối) đi theo thứ tự; dừng ở mục đầu tiên không đạt.

## 1. Máy kiểm

- [ ] CI xanh cả Linux và Windows. Không gộp khi đỏ, kể cả lỗi "không liên quan".
- [ ] Kiểu TS sinh ra đã commit (CI bước cuối).

## 2. Phạm vi

- [ ] PR trỏ đúng một phiếu; kết quả khớp mục Mục tiêu.
- [ ] Chỉ chạm thư mục của làn (SO_HUU.toml); ngoài làn có lý do và chấp nhận được.
- [ ] Không có tính năng ngoài phiếu, không có "dọn dẹp" lan sang tệp khác.

## 3. Dữ liệu

- [ ] Không sửa migration đã có; thay đổi schema là tệp mới đúng thư mục chủ, `kiem_tra.py --tao-so` đã chạy.
- [ ] Chỉ ghi bảng của phần sở hữu; FK chỉ tới bảng của mình và bảng nền.
- [ ] Đổi định dạng mà bản cũ không đọc đúng: có khóa `vault_capabilities`.
- [ ] Sự kiện nền ghi cùng giao dịch với thay đổi; mutation có `op_id`; sửa Doc kiểm `expected_rev`.

## 4. Hợp đồng

- [ ] Tên lệnh, kiểu, mã lỗi, mã loại, tham số lấy từ danh mục; không có hằng mới trong mã.
- [ ] Có đổi hợp đồng: bên dùng được liệt kê và đã theo, bản giả cập nhật, `kiem_hop_dong.py` đạt.
- [ ] Mô-đun không import mô-đun khác; đọc qua `contracts`.

## 4b. Quy ước mã

- [ ] Định danh, tên tệp mã, chuỗi chẩn đoán tiếng Anh; chú thích tiếng Việt; từ khớp bảng từ ([quy-uoc-ma.md](quy-uoc-ma.md) §1).
- [ ] Chữ hiện cho tác giả qua `t()`, không viết cứng; không `TODO` trống.
- [ ] Thư viện mới qua `[workspace.dependencies]`, `Cargo.lock` đã commit.

## 5. Hành vi

- [ ] Ca nghiệm thu của phiếu có bộ thử tương ứng và chạy.
- [ ] Lỗi có đường hiện cho tác giả (loi.toml `hien`), không nuốt lỗi.
- [ ] Giao diện: ảnh chụp các trạng thái; theo `docs/thiet-ke`; bàn phím đi được, đóng hộp thoại trả focus.
- [ ] Mô-đun: ba bộ thử (một mình, phụ thuộc tắt, kết hợp).

## 6. Bàn giao

- [ ] Mục Bàn giao của phiếu đã điền; phần tạm thời có mã việc; trạng thái phiếu đúng.
- [ ] Gộp bằng merge commit; phiếu kế được đổi `san_sang` nếu đủ phụ thuộc.
