# P-B18 · Điểm Viết tiếp khớp bản đã lưu khi tiến trình bị ngắt

- **Làn** B · **Bước** 4 · **Cỡ** S · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Sau khi tiến trình bị ngắt giữa lúc gõ, mở lại thì con trỏ về đúng vị trí trong bản đã lưu, kể cả khi phần bị mất nằm giữa đoạn. Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12: sau ca End task, SD-02 ghi `automatic.right_doc_wrong_position` (lần chạy `D812B6CE`, 15:09). Phần mất là một từ ở cuối đoạn nên vị trí bị kẹp về cuối đoạn trùng chỗ đúng; nếu phần mất nằm giữa đoạn, con trỏ sẽ sai.

## Nguyên nhân cần xác nhận

`offset` của điểm vượt độ dài đoạn trong revision đã lưu, tức điểm được ghi với vị trí lấy sau lần gõ chưa lưu. Trái bất biến 3 và 6a của 17 §5.2: vị trí lấy cùng lúc với bản nội dung của từng yêu cầu lưu; điểm chỉ ghi từ kết quả lưu thành công mà `Autosave` đã chấp nhận. Bước đầu là tìm đường ghi điểm không đi qua bất biến này (ví dụ ghi điểm cấp Doc lúc đổi vùng chọn, hay lượt gửi lại dùng vị trí mới).

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.2, khối "Bất biến kết phiên" (bất biến 3, 4, 6a)
- P-B10 mục Bàn giao, "Sửa sau duyệt vòng 1" và "vòng 2"; `app/src/lib/workspace/writing-session.ts`, `caret.ts`

## Phạm vi sửa

`app/src/lib/workspace/`, `app/tests/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; ngắt tiến trình chính ở bất kỳ lúc nào giữa hai nhịp lưu.
- Ngoài miền: như P-B10.

## Tiến độ

- [ ] Viết ca đỏ: gõ giữa một đoạn sau lần lưu bền, ngắt trước nhịp lưu kế, mở lại
- [ ] Sửa đường ghi điểm cho đúng bất biến 3, 6a
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca: điểm Doc và điểm không gian sau mọi chuỗi gõ, lưu, ngắt luôn có `offset` không vượt đoạn trong revision đã lưu
- [ ] Các ca B10-1 đến B10-10 và B13 vẫn đạt
- [ ] **Người kiểm:** trên Windows sửa giữa một đoạn ở trên, End task `lilikan.exe` trước nhịp lưu, mở lại: con trỏ ở đúng chỗ đã lưu; SD-02 ghi `automatic.right_doc_right_position`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không khôi phục vị trí cuộn (`scroll_ratio`).

## Bàn giao

(Người làm điền khi xong)
