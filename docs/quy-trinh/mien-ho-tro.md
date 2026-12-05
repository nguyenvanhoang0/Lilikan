# Lilikan · Miền hỗ trợ v0

- **Tạo lúc** 2026-12-05 07:48 (UTC+07:00)
- **Ảnh hưởng đến** [duyet-pr.md](duyet-pr.md) §7 (lỗi Chặn chỉ tính trong miền này), [phieu-viec.md](phieu-viec.md) (mục **Miền hỗ trợ** của phiếu), [Hợp đồng giao tiếp v0](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §3–4, [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §3.
- **Bản sửa của** Không có.

Miền hỗ trợ là tập đầu vào mà mã phải xử lý đúng. Ngoài miền, mã chỉ cần từ chối rõ ràng hoặc không làm hỏng gì. Mỗi dòng dưới đây là một quyết định đã chốt, kèm tài liệu sở hữu hành vi đó. Người làm và người duyệt đọc ranh giới ở đây, không tự suy lại mỗi vòng.

## Các dòng đã chốt

| Mã | Miền hỗ trợ | Ngoài miền thì | Nơi chốt |
|---|---|---|---|
| MHT-01 | Số nguyên qua IPC và hợp đồng đọc nằm trong từ −(2^53 − 1) đến 2^53 − 1 (`9007199254740991`), vì phía TypeScript dùng `number`. | Schema từ chối; mã Rust không cần đọc chính xác số lớn hơn và không bật `arbitrary_precision`. | Hợp đồng giao tiếp §3 |
| MHT-02 | Tệp SQLite của kho là tệp rỗng hoặc tệp do Lilikan tạo (`journal_mode = WAL`, `application_id` đúng). Lilikan bị ngắt giữa lúc tạo tệp vẫn thuộc miền. | `io.unreadable`, không ghi gì vào tệp. Không phục hồi giao dịch dở của tệp chế độ khác (ví dụ `journal_mode = DELETE`). | Thiết kế SQLite §3 |
| MHT-03 | Giá trị lỗi qua IPC khớp `loi.toml`: mã có trong danh mục, `retry` đúng với mã, đủ bốn trường. | Giao diện coi là `internal.bug`, không chuẩn hóa để che lỗi và không tin cờ `retry` ngoài danh mục. Kiểu và mã cùng sinh từ TOML nên sai nghĩa là lỗi phía lõi. Bộ xác thực nằm trong mã sinh của `tools/gen_ts.py`; chỗ gọi lệnh dùng lại, không viết riêng. | Hợp đồng giao tiếp §4 |

## Cách dùng

- **Người duyệt:** đầu vào ngoài miền không thể là lỗi Chặn ([duyet-pr.md](duyet-pr.md) §7). Ghi lại ở mức Nên sửa hoặc Gợi ý. Ngoại lệ: PR tự đưa vào việc mất hoặc hỏng dữ liệu, ví dụ ghi vào tệp ngoài miền mà đáng lẽ để nguyên.
- **Người làm:** mục **Miền hỗ trợ** của phiếu dẫn các mã MHT áp dụng và nêu thêm điều phiếu cần. Mã chỉ cần phủ miền đó. Không thêm cơ chế để phủ ca ngoài miền; thấy ca đáng lo thì ghi vào mục **Câu hỏi cho chủ dự án** ở Bàn giao.
- **Chủ dự án:** thêm hoặc đổi một dòng bằng PR làn TL. Dòng mới ghi tài liệu sở hữu hành vi và sửa tài liệu đó cùng PR. Dòng chỉ có ở đây mà tài liệu sở hữu chưa ghi thì chưa có hiệu lực.

## Cách ghi một dòng

Mỗi dòng một câu cho miền và một câu cho phần ngoài miền. Không ghi lý do dài; lý do nằm ở tài liệu sở hữu. Có thể kiểm bằng máy thì thêm ca vào bộ kiểm tương ứng. MHT-01 do `kiem_hop_dong.py` (ca HD-SO) kiểm.
