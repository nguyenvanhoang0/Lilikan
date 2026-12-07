# Lilikan · Miền hỗ trợ v0

- **Tạo lúc** 2026-12-05 07:48 (UTC+07:00)
- **Ảnh hưởng đến** [duyet-pr.md](duyet-pr.md) §7 (lỗi Chặn chỉ tính trong miền này), [phieu-viec.md](phieu-viec.md) (mục **Miền hỗ trợ** của phiếu), [Hợp đồng giao tiếp v0](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §3–4, [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §3.
- **Bản sửa của** Không có.

Cập nhật 05/12: thêm MHT-04 (thời gian) và MHT-05 (một đối tượng kho mỗi tiến trình); làm rõ sau duyệt vòng 2 (độ lệch múi giờ chỉ ở nhật ký, sai số `hour_hist`, phần của P-A09) theo [Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md).

Cập nhật 06/12: làm rõ MHT-05 (thư mục bộ tệp theo đường dẫn) sau duyệt P-A09; thêm MHT-06 (gửi lại cùng `op_id`) theo [Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md).

Miền hỗ trợ là tập đầu vào mà mã phải xử lý đúng. Ngoài miền, mã chỉ cần từ chối rõ ràng hoặc không làm hỏng gì. Mỗi dòng dưới đây là một quyết định đã chốt, kèm tài liệu sở hữu hành vi đó. Người làm và người duyệt đọc ranh giới ở đây, không tự suy lại mỗi vòng.

## Các dòng đã chốt

| Mã | Miền hỗ trợ | Ngoài miền thì | Nơi chốt |
|---|---|---|---|
| MHT-01 | Số nguyên qua IPC và hợp đồng đọc nằm trong từ −(2^53 − 1) đến 2^53 − 1 (`9007199254740991`), vì phía TypeScript dùng `number`, và được viết ở dạng chính tắc mà `JSON.stringify` tạo ra: chỉ chữ số, có thể có dấu trừ, không `-0`, không phần lẻ, không mũ. Miền tính theo nguồn tạo ra (`JSON.stringify`, bản giả trong `gia/`), không theo mọi cách viết JSON cho phép. | Bị từ chối, không cần đọc đúng: số vượt cận, `-0`, `1.0`, `1e3` và mọi cách viết khác. Mã Rust đọc bằng `as_i64`/`as_u64`, không qua số thực và không bật `arbitrary_precision`. | Hợp đồng giao tiếp §3 |
| MHT-02 | Tệp SQLite của kho là tệp rỗng hoặc tệp do Lilikan tạo (`journal_mode = WAL`, `application_id` đúng). Lilikan bị ngắt giữa lúc tạo tệp vẫn thuộc miền. | `io.unreadable`, không ghi gì vào tệp. Không phục hồi giao dịch dở của tệp chế độ khác (ví dụ `journal_mode = DELETE`). | Thiết kế SQLite §3 |
| MHT-03 | Giá trị lỗi qua IPC khớp `loi.toml`: mã có trong danh mục, `retry` đúng với mã, đủ bốn trường. | Giao diện coi là `internal.bug`, không chuẩn hóa để che lỗi và không tin cờ `retry` ngoài danh mục. Kiểu và mã cùng sinh từ TOML nên sai nghĩa là lỗi phía lõi. Bộ xác thực nằm trong mã sinh của `tools/gen_ts.py`; chỗ gọi lệnh dùng lại, không viết riêng. | Hợp đồng giao tiếp §4 |
| MHT-04 | Thời gian: thời lượng trong một tiến trình đo bằng đồng hồ đơn điệu; mốc lịch là UTC mili giây (17 §6.4). Chỉ dữ liệu gom theo ngày địa phương (nhật ký tác giả, 17 §6.6) ghi thêm độ lệch múi giờ lúc ghi; chẩn đoán chỉ cần UTC. Ngày là ngày địa phương lúc thao tác; ngưỡng "sau N" dùng `>`. Đồng hồ hệ thống đổi, đổi múi giờ, ngủ máy thuộc miền: tách khoảng tại đó. Phân bổ theo giờ (`hour_hist`) là gần đúng: mỗi ngày lệch tối đa 1 phút giữa các ô. Khoảng chưa đo: mốc cuối bằng mốc đầu cộng thời gian trôi theo đồng hồ đơn điệu trong một lần mở kho, không tách khi đồng hồ đổi; đóng kho khép khoảng, mở lại khi vẫn tắt thì mở khoảng mới (17 §6.6). | Thời lượng nối qua nhiều tiến trình (ứng dụng bị ngắt) chỉ là ước lượng, có đánh dấu. Phân bổ chính xác dưới 1 phút giữa các ô giờ không cần đúng. | 17 §6.4, §6.6 |
| MHT-05 | Một tiến trình giữ một đối tượng kho cho mỗi đường dẫn; mở lần hai trong cùng tiến trình trả lại đối tượng đó và dùng chung hàng ghi. Mọi kết nối của đối tượng dùng đường dẫn đã chuẩn hóa lúc mở. | Tiến trình thứ hai mở cùng kho nhận `vault.locked`, không ghi gì: việc của P-A09 (Nghiệm thu P-A09). Thư mục kho bị dời, đổi tên hoặc đổi đích liên kết từ bên ngoài khi kho đang mở: `vault_status` báo (P-A09), không cần đọc đúng. Thư mục bộ tệp nhận diện theo đường dẫn: đặt một thư mục khác vào cùng đường dẫn khi kho đang mở là ngoài miền cho tới khi có kiểm mã kho trong kê khai (bước 5, 17 §7.4) (làm rõ 06/12 sau duyệt P-A09). Sổ đăng ký kho trên máy (adapter, 07/12 sau duyệt P-B05): đường dẫn chuẩn hóa → `vault_id` → thư mục bản làm việc; tra và tạo mục dưới khóa tệp ngắn riêng của sổ, rồi mới lấy khóa của đúng kho; mục chỉ ghi sau khi bản làm việc dựng xong. Bất biến: mỗi kho đúng một bản làm việc kể cả khi hai lượt mở đồng thời; `vault.locked` chỉ trả cho kho được yêu cầu. | Thiết kế SQLite §3 |
| MHT-06 | Giao diện gửi lại cùng `op_id` khi lượt đầu chưa trả kết quả (lỗi IPC, hết giờ chờ, ứng dụng bị ngắt), và gửi lại **trước** mọi mutation khác lên cùng đích. Lượt gửi lại không tạo bản ghi, sự kiện hay revision thứ hai; lệnh đặt giá trị áp lại đúng giá trị đó là hợp lệ. | Gửi lại sau khi đã có mutation khác trên cùng đích: lõi không cần trả lại kết quả của lượt đầu; được trả `conflict.*` hoặc áp lại lượt đầu, miễn không tạo bản ghi trùng và không hỏng dữ liệu. Giữ thứ tự gửi theo đích là việc của bên nối giao diện (P-B05). Không có bảng biên nhận chung cho mọi lệnh. | Hợp đồng giao tiếp §2 |

## Cách dùng

- Phiếu dẫn các mã MHT áp dụng ở mục **Miền hỗ trợ** ([phieu-viec.md](phieu-viec.md)). Mã chỉ cần phủ miền đó.
- Lỗi ngoài miền không là lỗi Chặn ([duyet-pr.md](duyet-pr.md) §7).
- Thêm hoặc đổi một dòng bằng PR làn TL, sửa tài liệu sở hữu hành vi cùng PR. Mỗi dòng một câu cho miền, một câu cho phần ngoài miền; kiểm được bằng máy thì thêm ca vào bộ kiểm (MHT-01 có ca HD-SO).
