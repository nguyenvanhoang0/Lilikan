# P-M37 · Tiến độ: đếm theo mức đã đạt và lần đăng chưa gắn bản

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** tổng hợp Tiến độ của [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), giao diện Tiến độ (P-B49).
- **Bản sửa của** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md). Lượt kiểm 19:30 18/12 (hai 🟠 về cách đếm), tách khỏi PR #332 để không mở lại vòng duyệt (quyết định TL 18/12).

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) đã gộp 19/12, #332); **Mở khóa** P-B44 (dự kiến)

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M37`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md` | Hợp đồng | 36–45 | 355 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 2. Tiến độ và lần đăng | 1192–1203 | 508 |

## Mục tiêu

Truyện có 60 Chương: Chương 1 chỉ có mốc `published` (xác nhận thẳng, không qua `draft_done`), Chương 2 có một lần đăng chưa gắn bản. Tổng hợp vẫn ra 60/48/32: Chương 1 vào cả 60 và 48; Chương 2 vào «Đã đăng» và báo riêng «1 chưa gắn bản».

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` (tổng hợp) và bộ thử.

## Hợp đồng

- Đếm theo mức đã đạt: Chương có mốc hiện hành ở trạng thái đó hoặc trạng thái sau (`draft_done` < `edited` < `ready` < `published`).
- «Đã đăng» của một Chương: lần đăng gần nhất ở đích (theo `published_utc_ms`) là `publish` hoặc `republish`, kể cả lần chưa gắn bản; lần gần nhất là `unpublish` thì không đếm. Chương có mốc `published` do tác giả xác nhận mà không có lần đăng nào vẫn đếm (chủ dự án 19/12). Số chưa gắn bản báo riêng (09 M9). Gắn bản sau thì ghi `published` lúc đó bằng revision ở `position` nhỏ nhất của Doc vai main.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Đếm theo mức và lần chưa gắn bản
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu ra 60/48/32 và 1 chưa gắn bản.
- [x] Gắn bản cho lần đăng của Chương 2: số chưa gắn bản về 0, Chương 2 có mốc `published`.
- [x] Chương 3 đăng rồi gỡ: không vào «Đã đăng»; đăng lại: vào lại.
- [x] Chương 1 (mốc `published`, không lần đăng) vẫn vào «Đã đăng».
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec M9 (P-M36); thứ tự revision qua gói (P-A38); giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 2/2 mục phiếu + 1/1 mục Rust. Đọc thêm Điểm nối và Bàn giao P-M24, quyết định ở #332/#398/#402/#403, danh mục và DDL liên quan để đối chiếu phạm vi, mốc N2 và loại lần đăng. Tra `SO_HUU.toml`, khung Bàn giao, danh sách tự duyệt và mẫu PR. Đọc thân truy vấn tổng hợp, kiểm mốc N2 và gắn revision để xác định điều kiện và điểm sửa.
- **Đã xong** `4d19f3b`. Tổng hợp 60/48/32 với 16 chương trong kho và một lần chưa gắn bản. Trạng thái đăng theo lần mới nhất ở đích. Gắn bản giữ lịch sử và dùng revision của Doc vai `main` theo thứ tự công bố.
- **Kiểm** 4 ca đỏ ở `58d76c8`, 16/16 ca M9 sau sửa. SQLite 2.319 ca, hợp đồng 226 ca, mọi `tools/check_*.py` và ba lệnh pnpm đạt. Bộ Rust đầy đủ đạt, gồm 933 ca lõi và 121 ca Tauri. Ca Tauri `late_marks_of_the_previous_doc_keep_their_times_after_a_doc_switch` đỏ ở lượt kiểm nhanh và xanh ở lượt Rust đầy đủ. `setup_env.sh` dừng vì thiếu `sudo`, các lệnh kiểm dùng bộ công cụ đã có trong workspace.
- **Tự kiểm** Đã đọc các quyết định liên quan của chủ dự án. Cả bốn ca đã đỏ trên mã cũ và chạm đúng điều kiện. Sửa tại truy vấn tổng hợp và giao dịch gắn bản. Đã đối chiếu các hành vi đã chốt trong phạm vi phiếu.
- **Còn mở** Duyệt #404. P-B44 nối IPC sau khi đủ phụ thuộc.
- **Tiêu hao** Một phiên. Workspace không cung cấp tỷ lệ hạn mức 5 giờ trước và sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Nếu gắn chỉ có Doc vai bản dịch, có cần mốc N2 riêng? Hiện vẫn gắn bản và bỏ cảnh báo. Hai lần cùng giờ giữ thứ tự phụ `publication_id DESC`. Có cần quy tắc khác cho giờ trùng? Mốc N2 thiếu đích, nên chỉ dùng khi Chương chưa có lịch sử v0 ở bất kỳ đích nào trong cùng nhánh và ngôn ngữ. Có cần tính mốc xác nhận tay khi chỉ có lịch sử ở đích khác?
