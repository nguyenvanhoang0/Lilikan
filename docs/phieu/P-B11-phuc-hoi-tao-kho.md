# P-B11 · Phục hồi tạo kho khi tiến trình bị ngắt

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B05](P-B05-dau-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Tiến trình bị ngắt ở bất kỳ bước nào khi adapter tạo bản làm việc cho một kho, kể cả bị ngắt lần nữa trong lúc phục hồi, thì lần gửi lại cùng `op_id` hoặc lần khởi động sau vẫn cho đúng một bản làm việc với cùng `vault_id`, và không làm sai thứ tự "mở gần nhất". Tách từ P-B05 ngày 07/12 sau duyệt vòng 5 PR #69 (C8, C11): các vòng vá lần lượt lộ thêm ca ngắt, nên phần phục hồi được thiết kế lại trọn vẹn ở phiếu riêng.

## Đọc

- [Miền hỗ trợ](../quy-trinh/mien-ho-tro.md) MHT-02, MHT-05 (sổ đăng ký kho, thiết kế (a)–(c)), MHT-06
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2, khối "Mở kho và vòng lưu ở adapter"
- Duyệt vòng 4 và 5 của PR #69 (ca C8, C11) và bình luận quyết định của chủ dự án trên #69
- Mã sổ đăng ký trong `src-tauri/src/vault.rs` sau khi P-B05 gộp (`create`, `recover`, `record`)

## Phạm vi sửa

`src-tauri/src/vault.rs`, `src-tauri/src/tests.rs` (hoặc tệp thử riêng trong `src-tauri/src/`). Không đổi lõi, không đổi kiểu IPC.

## Bất biến (bắt buộc)

1. **Ghi trước, đổi tên sau.** Không lần đổi tên hay dời thư mục bản làm việc nào xảy ra khi mục `pending` chưa ghi bền `vault_id` của đích, ở cả đường tạo lẫn đường phục hồi. Đường phục hồi đọc được `vault_id` từ thư mục tạm thì ghi `vault_id` vào `pending` (thay sổ nguyên tử) trước khi đổi tên.
2. **Xóa `pending` sau cùng.** Với bản đã dựng đủ, `pending` chỉ bị xóa trong cùng lần thay sổ chốt mục đã công bố; bản tạm dựng chưa đủ thì được bỏ `pending` và dọn thư mục tạm (MHT-05 (a); sửa 07/12 sau duyệt vòng 1 #80); mọi trạng thái đĩa giữa hai lần thay sổ đều tiếp tục được từ `pending`.
3. **Phục hồi không phải là mở.** Chốt mục khi phục hồi không tăng `open_seq` và không đổi mục "mở gần nhất". Chỉ lượt mở đã giữ phiên thành công mới tăng `open_seq`, và ghi sau bước giữ phiên; bị ngắt sau khi ghi thì coi như kho đã mở. Không đòi việc ghi sổ và việc trả `opened` cho giao diện xảy ra nguyên tử (làm rõ 07/12 sau duyệt vòng 1 #80). Kho chưa từng mở có `last_opened_utc_ms = null`.
4. **Một kho, một bản làm việc.** Sau mọi chuỗi ngắt trong bảng ca, mỗi thư mục kho có đúng một bản làm việc trong `vaults/`; không còn thư mục tạm mồ côi sau lần lấy khóa sổ kế tiếp.

Được phép bỏ hẳn bước đổi tên (thư mục bản làm việc đặt tên cố định ngay từ đầu, ghi sổ là bước công bố duy nhất) nếu giữ được bốn bất biến; khi đó ghi lựa chọn và lý do vào Bàn giao.

## Miền hỗ trợ

- Trong miền: ngắt tiến trình (dừng cứng) ở mọi biên ghi tệp của adapter khi tạo hoặc phục hồi, một hoặc hai lần liên tiếp; gửi lại cùng `op_id` (MHT-06); thư mục kho bị dời khi ứng dụng đã dừng (MHT-05).
- Ngoài miền: đĩa đầy, mất điện làm hỏng tệp sổ (sổ thay nguyên tử là đủ), sửa tay `vaults.json` hay thư mục trong vùng dữ liệu.

## Tiến độ

- [ ] Viết bảng ca trước, đỏ với mã hiện có ở C8 (ngắt hai lần) và C11
- [ ] Sửa `create`, `recover` theo bất biến 1–2
- [ ] Tách chốt mục phục hồi khỏi `record` theo bất biến 3

## Nghiệm thu

- [ ] Bảng ca: điểm ngắt {sau ghi `pending`, sau dựng xong, sau ghi `vault_id`, sau đổi tên, sau chốt mục} × {một lần ngắt, ngắt lần hai trong lúc phục hồi ở từng điểm tương ứng} → gửi lại cùng `op_id` cho đúng một bản làm việc, cùng `vault_id`, không thư mục tạm
- [ ] C11: mở A, ngắt khi đang tạo B sau đổi tên, dời thư mục B; khởi động với `vault_folder = null` tự mở A, không gọi hộp chọn, `open_seq` của A vẫn lớn nhất
- [ ] Ca C1–C10 của P-B05 vẫn đạt
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt; CI 5/5

## Không làm

Không đổi vòng lưu, không đổi giao diện, không thêm mã lỗi hay tham số.

## Bàn giao

(chưa có)
