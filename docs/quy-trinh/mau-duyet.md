# Lilikan · Mẫu duyệt PR

- **Tạo lúc** 2026-12-05 07:48 (UTC+07:00)
- **Ảnh hưởng đến** [duyet-pr.md](duyet-pr.md) §7–8 (luật mà mẫu này nhắc lại), [mien-ho-tro.md](mien-ho-tro.md), [phieu-viec.md](phieu-viec.md).
- **Bản sửa của** Không có.

Mẫu để chủ dự án giao việc cho tài khoản duyệt, và để báo cáo duyệt có cùng hình dạng giữa các tài khoản.

## Lời nhắc giao cho người duyệt

```text
Duyệt PR #<số>, phiếu <mã> (Loại <nen|hop-dong|nghiep-vu>), vòng <n>.
Đọc: phiếu, docs/quy-trinh/duyet-pr.md (§7–8), docs/quy-trinh/mien-ho-tro.md.
Vòng 1: đi hết danh sách của Loại, báo mọi lỗi một lần.
Từ vòng 2: chỉ xem git diff <commit đã duyệt>..HEAD và kiểm lỗi Chặn vòng trước.
Một lỗi chỉ là Chặn khi đủ bốn điều kiện: có bằng chứng; có căn cứ trong phiếu, danh sách hoặc quy ước;
đầu vào thuộc miền hỗ trợ; ảnh hưởng thật tới nghiệm thu hoặc phiếu phụ thuộc.
Thiếu một điều kiện thì ghi Nên sửa hoặc Gợi ý. Đặc tả mơ hồ ghi vào Câu hỏi, không ghi vào lỗi.
Báo cáo theo mẫu mau-duyet.md. Cùng tài khoản duyệt mọi vòng của PR này.
```

## Báo cáo duyệt

```markdown
# Duyệt vòng <n> · PR #<số> · <mã phiếu>

## 1. Kết luận
Đạt / Cần sửa. Commit đã duyệt (đủ 40 ký tự), kết quả CI, lệnh đã chạy lại và kết quả.

## 2. Lỗi Chặn của vòng trước (từ vòng 2)
| Lỗi | Trạng thái | Bằng chứng kiểm lại |

## 3. Lỗi mới
### Chặn
| Tệp:dòng | Căn cứ | Miền hỗ trợ | Ca tái hiện | Ảnh hưởng |
### Nên sửa
| Tệp:dòng | Vấn đề | Cách sửa đề xuất |
### Gợi ý
Danh sách ngắn, không cần trả lời.

## 4. Câu hỏi cho chủ dự án
Mỗi câu một dòng: đặc tả hoặc miền chưa nói điều gì, người làm đã chọn gì, hai cách có thể chọn.

## 5. Dừng vá (chỉ khi vòng 3 còn lỗi Chặn có bằng chứng)
Nguyên nhân theo bảng ở duyet-pr.md §7 và hướng đề xuất.
```

## Ca tái hiện

Mỗi lỗi Chặn có một ca đủ để dựng thành bộ thử:

```text
Đầu vào: <tệp, lệnh hoặc dữ liệu cụ thể, đủ để chạy lại>
Chạy:    <lệnh>
Được:    <kết quả quan sát>
Đáng lẽ: <kết quả mong đợi và điều khoản đòi hỏi nó>
Miền:    <mã MHT hoặc điều phiếu ghi, chứng minh đầu vào thuộc miền>
```

Không có đủ năm dòng thì lỗi chưa đủ bằng chứng và ở mức Nên sửa.
