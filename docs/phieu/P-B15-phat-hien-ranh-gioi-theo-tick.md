# P-B15 · Phát hiện ranh giới chỉ theo tick

- **Làn** B · **Bước** 4 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B14](P-B14-tin-hieu-thao-tac-editor-cho-nhat-ky.md) · **Mở khóa** —

## Mục tiêu

Mốc neo của miền đồng hồ (17 §6.6 bất biến 10) chỉ do tick của worker mở, theo thứ tự đơn điệu, kể cả khi lô IPC đã lấy mốc nhận tới worker sau tick. Tách từ P-B14 ngày 08/12 sau duyệt vòng 4 PR #93 (R4-01): `check_boundary` thay quan sát cuối theo thứ tự nhận, nên mốc nhận của một lô IPC cũ đến sau tick đổi múi giờ tạo neo mất thứ tự và ghi sai ngày cho dấu về sau.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6 bất biến 8, 10; MHT-04
- Duyệt vòng 4 PR #93 (ca R4-01) và bình luận quyết định của chủ dự án trên #93
- `src-tauri/src/journal/worker.rs` (`check_boundary`, `calendar`), `src-tauri/src/journal.rs` (`marks`)

## Quyết định 08/12 sau duyệt vòng 1 (PR #98)

- C1–C4 cùng một gốc: tick được tạo khi đến hạn trong lúc kênh còn tín hiệu có mốc sớm hơn. Sửa theo 17 §6.6 **bất biến 11**: (a) không tick trước `Opened`, mốc mở kho là neo khởi tạo (C1); (b) rút kênh trước khi tick (C2); (c) trạng thái tại mốc tick, không tick sau `Closed` (C3, C4).
- Bất biến 1 của phiếu ("chỉ tick mở mốc neo") đọc cùng bất biến 11 (a): neo đầu là mốc mở kho.
- Vòng 2 chỉ xét bất biến 11 và bốn ca C1–C4 của người duyệt; các ca hồi quy P-B14 giữ nguyên. Nên làm luôn ca tín hiệu dày bằng đồng hồ điều khiển được.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; IPC chậm theo P-B14; worker bận quá hạn nhịp; đổi đồng hồ, múi giờ, ngủ theo MHT-04.
- Khi P-B15 gộp, miền tạm thời của R4-01 (17 §6.6 bất biến 10, MHT-04) hết hiệu lực; PR đóng phiếu đánh dấu hết hiệu lực ở hai chỗ đó.

## Quyết định 08/12 sau duyệt vòng 2 (PR #98)

- C1–C4 đã sửa. **C5** (mở kho chậm làm tick đầu bị tính là ngủ) sửa theo 17 §6.6 bất biến 11 (d): phép thử ngủ đo giữa hai tick liên tiếp, tick đầu so với lúc bắt đầu nhịp sau `Opened`. Ca bắt buộc: `Opened` tới sau 5.100 ms, hoạt động ở +5.200, +9.000, +10.200 ms, đóng ở +11.100 ms → một phiên sử dụng kết `closed`.
- **C6 không phải lỗi:** `src-tauri/src/journal.rs` là tệp gốc của mô-đun `journal/`; phạm vi sửa ghi thiếu, đã bổ sung dưới đây.
- **Vòng 3 là vòng cuối trước Dừng vá**, chỉ xét C5.

## Phạm vi sửa

`src-tauri/src/journal/`, `src-tauri/src/tests/`, `src-tauri/src/journal.rs` (tệp gốc của mô-đun `journal/`, bổ sung 08/12)

## Bất biến (bắt buộc)

1. Chỉ tick của worker phát hiện ranh giới và mở mốc neo. Mốc nhận của lô IPC chỉ dùng để quy mốc dấu (`mốc nhận − age_ms`), không bao giờ thay quan sát cuối dùng cho phát hiện.
2. Danh sách mốc neo tăng ngặt theo đồng hồ đơn điệu; `calendar` tìm trên danh sách luôn có thứ tự.
3. Kết quả ghi bền không phụ thuộc thứ tự nhận giữa tick và lô IPC khi mọi mốc giữ nguyên.

## Tiến độ

- [x] Viết ca R4-01 và ca đảo thứ tự nhận trước, đỏ với mã P-B14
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
