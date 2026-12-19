# P-C19 · Hai ca lõi m01_idea và n5_search không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-19 09:05 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (windows-latest) của mọi PR.
- **Bản sửa của** Không có. Chủ dự án đồng ý 19/12 09:00. Trong 30 lượt đo của #380 (P-B52, lượt chạy 50423755113): `m01_idea::tests::deduplicates_title_and_body_hits_before_and_after_rebuild` đỏ ở lượt 8 và 19; `n5_search::tests::projectors::rebuild_after_pruning_leaves_events_after_the_snapshot_pending` đỏ ở lượt 23. Cả hai ngoài nhóm Tauri của P-B52.

- **Làn** C · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C19`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/tests.rs` | dòng 240–269 | 240–269 | 113 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/tests/projectors.rs` | dòng 300–340 | 300–340 | 125 |

## Mục tiêu

Hai ca chạy 30 lượt liền trên Windows đều xanh, và nếu lỗi nằm ở mã (không ở bộ thử) thì có ca tái hiện ổn định rồi mới sửa.

## Bất biến

1. Không ignore, không nới thời hạn sản phẩm, không thêm `sleep` cố định; chờ theo điều kiện (mốc thế hệ chỉ mục, sự kiện đã xử lý).
2. Bằng chứng trước: thông báo lỗi và nhật ký của ba lượt đỏ, phân loại mỗi ca là thứ tự thời gian (đồng hồ, nhịp nền N5), khóa tệp Windows, hay lỗi thật của chỉ mục.
3. Lỗi thật của N5 (sự kiện sau mốc chụp bị mất hay đếm hai lần) là lỗi sản phẩm: sửa ở `n5_search/`, ca tái hiện đỏ ổn định trước khi sửa.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | m01_idea dedupe, 30 lượt Windows | 30 xanh |
| 2 | n5 rebuild sau dọn lịch sử, 30 lượt Windows | 30 xanh |
| 3 | Ca tái hiện (nếu lỗi ở mã) | đỏ trước sửa, xanh sau sửa |

## Phạm vi sửa

Hai tệp bộ thử trên; `modules/m01_idea/` hoặc `foundation/n5_search/` chỉ khi Bất biến 3 áp dụng (ghi lý do trong PR).

## Hợp đồng

Không đổi lệnh, không migration.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [ ] Kế hoạch kèm phân loại từ nhật ký (phiên đầu chỉ nộp kế hoạch)
- [ ] Sửa theo bằng chứng
- [ ] 30 lượt Windows, Bàn giao

## Nghiệm thu

- [ ] Ba ca của Bảng ca đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nhóm ca Tauri (P-B52); ca B40 (P-B53).

## Bàn giao
