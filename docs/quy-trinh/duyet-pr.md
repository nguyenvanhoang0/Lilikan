# Lilikan · Danh sách kiểm khi duyệt PR

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [.github/pull_request_template.md](../../.github/pull_request_template.md) (người mở PR điền theo cùng các mục). Cập nhật 04/12: duyệt hết danh sách một lần, phân mức góp ý, luật các vòng (mục 7). Cập nhật 05/12: bốn điều kiện của lỗi Chặn và [miền hỗ trợ](mien-ho-tro.md), mục Câu hỏi cho chủ dự án, ngân sách bản sửa, tiêu chuẩn theo loại phiếu, gộp sớm (mục 7–8); [mẫu lời nhắc duyệt](mau-duyet.md).
- **Bản sửa của** Không có.

Người duyệt (bạn, hoặc một AI khác duyệt chéo trước khi bạn duyệt lần cuối) đi **hết** danh sách theo thứ tự và báo mọi lỗi trong một lần; không dừng ở mục đầu tiên không đạt. Mục 1 đỏ (CI) là lỗi chặn, nhưng vẫn duyệt các mục còn lại để người làm sửa một lượt. Cách phân mức và số vòng ở mục 7.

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

## 7. Phân mức và các vòng duyệt

### Mức góp ý

| Mức | Nghĩa | Xử lý |
|---|---|---|
| **Chặn** | Đủ bốn điều kiện dưới đây, và thuộc một trong: sai ca nghiệm thu hoặc vi phạm mục "Không làm" của phiếu; vi phạm danh sách này hoặc [quy-uoc-ma.md](quy-uoc-ma.md); CI đỏ; mất hoặc hỏng dữ liệu | Sửa trước khi gộp |
| **Nên sửa** | Đúng nhưng chưa gọn, thiếu bộ thử phụ, tên chưa hay; lỗi thật nhưng đầu vào ngoài [miền hỗ trợ](mien-ho-tro.md) | Gộp trước; người duyệt ghi thành đề xuất phiếu dọn dẹp |
| **Gợi ý** | Sở thích, cách khác cũng được; ca ngoài miền chỉ để biết | Người làm tự quyết, không cần trả lời |

**Bốn điều kiện của lỗi Chặn.** Thiếu một điều kiện thì hạ xuống Nên sửa hoặc Gợi ý.

1. **Có bằng chứng:** bộ thử thất bại, hoặc ca "đầu vào X → được Y, đáng lẽ Z" (chi tiết ở các vòng bên dưới).
2. **Có căn cứ:** điều khoản của phiếu (Nghiệm thu, Không làm), tệp này, [quy-uoc-ma.md](quy-uoc-ma.md) hoặc mục đặc tả phiếu chỉ tới.
3. **Đầu vào thuộc miền hỗ trợ:** dòng MHT trong [mien-ho-tro.md](mien-ho-tro.md), hoặc điều phiếu ghi ở mục **Miền hỗ trợ**.
4. **Ảnh hưởng thật:** làm sai một ca nghiệm thu, hoặc phiếu phụ thuộc không dùng được.

Lỗi ngoài miền vẫn được ghi, nhưng chỉ ở mức Nên sửa hoặc Gợi ý. **Ngoại lệ:** lỗi mất hoặc hỏng dữ liệu do chính PR đưa vào (ví dụ ghi vào tệp ngoài miền mà đáng lẽ để nguyên) vẫn là Chặn.

Chỗ đặc tả mơ hồ là **câu hỏi cho chủ dự án**, không phải lỗi, nếu người làm đã chọn cách hẹp và ghi câu hỏi ở Bàn giao. Người duyệt không hạ câu hỏi thành lỗi Chặn.

**Bản sửa không tự mở rộng.** Bản sửa thêm tệp mới ngoài phiếu, đổi feature hoặc phụ thuộc cấp workspace (`Cargo.toml` gốc, `[workspace.dependencies]`) là Chặn, trừ khi có phiếu `TL` đã gộp cho thay đổi đó. Người làm gặp ca cần mở rộng thì dừng và hỏi ở mục Câu hỏi cho chủ dự án.

### Các vòng

1. **Vòng 1** duyệt đủ danh sách, báo mọi lỗi một lần, mỗi lỗi ghi mức. Câu hỏi về đặc tả hoặc miền hỗ trợ tách khỏi bảng lỗi, ghi riêng thành mục **Câu hỏi cho chủ dự án**. Chủ dự án trả lời song song lúc người làm sửa. Đặc tả mơ hồ thì báo chủ dự án ngay ở vòng 1, không chờ vòng 3.
2. **Từ vòng 2**: kiểm các lỗi Chặn của vòng trước đã sửa chưa, và chỉ xem phần đã đổi (`git diff <commit đã duyệt>..HEAD`). Không nêu góp ý mới về mã không đổi, trừ lỗi Chặn có bằng chứng.
3. **Bằng chứng** (bắt buộc cho mọi lỗi Chặn từ vòng 2): một bộ thử thất bại, hoặc ca cụ thể "đầu vào X → được Y, đáng lẽ Z" chỉ đúng tệp:dòng và điều khoản bị vi phạm. Không có bằng chứng thì góp ý hạ xuống **Nên sửa**.
4. **Người làm phản biện được**: không đồng ý thì trả lời kèm lý do; hai bên giữ ý thì chủ dự án chốt, quyết định ghi vào tài liệu sở hữu hành vi để không hỏi lại.
5. **Vòng 3 vẫn còn lỗi Chặn có bằng chứng**: dừng vá. Chủ dự án chọn một hướng và ghi vào ghi chú phiếu:

| Nguyên nhân | Hướng |
|---|---|
| Phiếu quá to hoặc gom nhiều cơ chế | Gộp phần đã chắc, tách phần còn lỗi thành phiếu mới |
| Đặc tả mơ hồ, mỗi vòng hiểu một kiểu | Chốt đặc tả trước rồi mới sửa mã |
| Tài khoản làm yếu ở loại việc này | Đổi người làm hoặc model |
| Thiết kế phần đó sai | Viết lại phần đó theo hướng mới, không vá tiếp |

Cùng một tài khoản duyệt cả các vòng của một PR. Ghi số vòng vào ghi chú phiếu.

### Dấu hiệu lặp

Lỗi đã sửa bị nêu lại; người duyệt trái với chính mình ở vòng trước; số lỗi Chặn không giảm; góp ý dồn vào mã PR không chạm. Gặp dấu hiệu nào thì dừng duyệt, chủ dự án tự đọc danh sách và phân mức.


## 8. Tiêu chuẩn theo loại phiếu, gộp sớm, đóng băng quy ước

### Loại phiếu

Phiếu ghi **Loại** ở dòng đầu ([phieu-viec.md](phieu-viec.md)). Người duyệt chỉ áp mục duyệt của loại đó; mục hoãn thì ghi rõ phiếu nào nhận lại. Phiếu chưa ghi Loại: chủ dự án ghi vào ghi chú phiếu khi giao.

| Loại | Ví dụ | Áp dụng | Hoãn |
|---|---|---|---|
| `nen` (dựng nền) | P-A01, P-B01 | Mục 1, 2, 4, 4b, 6; mục 3 nếu có migration; mục 5: ca nghiệm thu, đường hiện lỗi | Giao diện: ảnh chụp trạng thái rỗng, cửa sổ hẹp và chuẩn focus đầy đủ chuyển cho phiếu bộ UI chung (P-B02, P-B06, P-B07) |
| `hop-dong` (hợp đồng và bản giả) | P-D02 | Mục 1, 2, 4, 4b, 6; kiểm schema, bản giả và ca mẫu | Mục 3 và mục 5 khi PR không đổi DDL và không có giao diện |
| `nghiep-vu` (nghiệp vụ mới) | phiếu mô-đun, luồng viết | Cả danh sách, gồm ba bộ thử của mô-đun | Không |

### Gộp sớm

Hết lỗi Chặn thì gộp, không chờ mục Nên sửa. Mục Nên sửa dồn vào một phiếu `TL` dọn dẹp mỗi đợt. Ca đã ghi **Người kiểm:** trong phiếu (ví dụ chạy trên Windows) không chặn gộp, trừ khi phiếu ghi rõ đó là điều kiện gộp; người làm ghi ca còn lại vào Bàn giao để chủ dự án kiểm sau.

### Đóng băng quy ước theo đợt

Thay đổi quy ước mã hoặc luật duyệt chỉ áp dụng cho phiếu mở sau thời điểm đổi (ghi ở dòng "Cập nhật" đầu tài liệu). PR đang duyệt giữ quy ước lúc phiếu mở. Ngoại lệ: lỗi an toàn dữ liệu.

### Mục tiêu số lượt

Dự kiến 3–4 lượt cho một phiếu: một lượt làm có tự duyệt, một lượt duyệt đủ, một lượt sửa, một lượt xác nhận chỉ xem diff. Phiếu cỡ S có thể thử giới hạn 2 vòng rồi để chủ dự án quyết. Đây là đề xuất cần thử; ghi số vòng thực tế vào ghi chú phiếu để có dữ liệu.
