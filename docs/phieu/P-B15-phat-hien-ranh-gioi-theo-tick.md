# P-B15 · Phát hiện ranh giới chỉ theo tick

- **Làn** B · **Bước** 4 · **Cỡ** S · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-B14](P-B14-tin-hieu-thao-tac-editor-cho-nhat-ky.md) · **Mở khóa** —

## Mục tiêu

Mốc neo của miền đồng hồ (17 §6.6 bất biến 10) chỉ do tick của worker mở, theo thứ tự đơn điệu, kể cả khi lô IPC đã lấy mốc nhận tới worker sau tick. Tách từ P-B14 ngày 08/12 sau duyệt vòng 4 PR #93 (R4-01): `check_boundary` thay quan sát cuối theo thứ tự nhận, nên mốc nhận của một lô IPC cũ đến sau tick đổi múi giờ tạo neo mất thứ tự và ghi sai ngày cho dấu về sau.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6 bất biến 8, 10; MHT-04
- Duyệt vòng 4 PR #93 (ca R4-01) và bình luận quyết định của chủ dự án trên #93
- `src-tauri/src/journal/worker.rs` (`check_boundary`, `calendar`), `src-tauri/src/journal.rs` (`marks`)

## Phạm vi sửa

`src-tauri/src/journal/`, `src-tauri/src/tests/`

## Bất biến (bắt buộc)

1. Chỉ tick của worker phát hiện ranh giới và mở mốc neo. Mốc nhận của lô IPC chỉ dùng để quy mốc dấu (`mốc nhận − age_ms`), không bao giờ thay quan sát cuối dùng cho phát hiện.
2. Danh sách mốc neo tăng ngặt theo đồng hồ đơn điệu; `calendar` tìm trên danh sách luôn có thứ tự.
3. Kết quả ghi bền không phụ thuộc thứ tự nhận giữa tick và lô IPC khi mọi mốc giữ nguyên.

## Tiến độ

- [ ] Viết ca R4-01 và ca đảo thứ tự nhận trước, đỏ với mã P-B14
- [ ] Sửa phát hiện ranh giới theo bất biến 1–2

## Nghiệm thu

- [ ] Ca R4-01 (đúng mốc của lượt duyệt vòng 4 #93): ngày 15/12 và 14/12 mỗi ngày 2 tiếng; chỉ một lần đổi múi giờ tại tick +6.800 ms
- [ ] Cùng dữ liệu, đảo thứ tự nhận giữa tick và lô A: kết quả SQLite giống hệt
- [ ] Bảng ca 10 ô của bất biến 10 và các ca hồi quy của P-B14 vẫn đạt
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi hợp đồng `cfg_activity_mark`, quy tắc đếm, cửa sổ sắp xếp.

## Bàn giao

(chưa có)
