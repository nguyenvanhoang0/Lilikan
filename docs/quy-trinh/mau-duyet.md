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
Phân mức theo duyet-pr.md §7 (bốn điều kiện của lỗi Chặn). Đặc tả mơ hồ ghi vào Câu hỏi, không ghi vào lỗi.
Trước khi hỏi hoặc nêu một chỗ "đặc tả chưa nói": tra phiếu và phiếu kề, đặc tả phiếu dẫn tới, mien-ho-tro.md,
các quyết định đã ghi và danh mục, hợp đồng (duyet-pr.md §7). Tài liệu đã trả lời thì dẫn nguồn, không hỏi.
Báo cáo theo mẫu mau-duyet.md. Cùng tài khoản duyệt mọi vòng của PR này.
```

## Báo cáo duyệt

**Giới hạn độ dài** (08/12: 113 báo cáo đợt đầu dài 104.521 chữ, khoảng 925 chữ mỗi báo cáo, và người sửa đọc lại mọi vòng cũ):

- Vòng 1: tối đa khoảng 700 chữ, không kể ca tái hiện của lỗi Chặn. Từ vòng 2: tối đa khoảng 400 chữ.
- Lỗi Chặn: đủ ca tái hiện năm dòng. Nên sửa: mỗi lỗi một dòng bảng. Gợi ý: tối đa 5 dòng.
- Không nhắc lại mục đã đạt, không tóm tắt lại PR, không chép lại đặc tả: dẫn tệp và mục.
- Từ vòng 2 chỉ có mục 1, 2 và lỗi mới do bản sửa gây ra.
- Kế hoạch của phiếu Cơ chế ([phien-code.md](phien-code.md) §2) trả lời bằng một bình luận ngắn, chỉ một trong hai: "Xác nhận kế hoạch", hoặc "Xác nhận kế hoạch kèm điều kiện" rồi các điều kiện đánh số (bất biến hiểu sai, ô bảng ca thiếu ca đỏ, ca không chạm điểm ngắt). Không yêu cầu nộp lại kế hoạch; chỉ nêu điều làm đổi kết quả, không nêu câu chữ.

```markdown
# Duyệt vòng <n> · PR #<số> · <mã phiếu>

## 1. Kết luận
Đạt / Cần sửa. Hạng, độ sâu đã duyệt (L1–L4), vòng số mấy trên giới hạn. Nếu có lỗi Chặn ở lớp sâu hơn độ sâu tự kiểm: một dòng "Hạng nên là …". Commit đã duyệt (đủ 40 ký tự), kết quả CI, lệnh đã chạy lại và kết quả.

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
Mỗi câu một dòng: đặc tả hoặc miền chưa nói điều gì, người làm đã chọn gì, hai cách có thể chọn, và dòng **Đã tra:** (nguồn đã xem, đoạn trả lời một phần nếu có). Việc tài liệu đã giao cho phiếu khác không đưa vào đây.

## 5. Dừng vá (chạm giới hạn của hạng còn lỗi Chặn có bằng chứng, hoặc Chặn không giảm qua hai vòng)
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

Đây là dạng bằng chứng mà [duyet-pr.md](duyet-pr.md) §7 đòi cho lỗi Chặn.
