# P-M37 · Tiến độ: đếm theo mức đã đạt và lần đăng chưa gắn bản

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** tổng hợp Tiến độ của [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), giao diện Tiến độ (P-B49).
- **Bản sửa của** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md). Lượt kiểm 19:30 18/12 (hai 🟠 về cách đếm), tách khỏi PR #332 để không mở lại vòng duyệt (quyết định TL 18/12).

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** linhLan22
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
- [ ] Đếm theo mức và lần chưa gắn bản
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu ra 60/48/32 và 1 chưa gắn bản.
- [ ] Gắn bản cho lần đăng của Chương 2: số chưa gắn bản về 0, Chương 2 có mốc `published`.
- [ ] Chương 3 đăng rồi gỡ: không vào «Đã đăng»; đăng lại: vào lại.
- [ ] Chương 1 (mốc `published`, không lần đăng) vẫn vào «Đã đăng».
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec M9 (P-M36); thứ tự revision qua gói (P-A38); giao diện.

## Bàn giao
