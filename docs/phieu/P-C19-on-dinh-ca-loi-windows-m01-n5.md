# P-C19 · Hai ca lõi m01_idea và n5_search không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-19 09:05 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (windows-latest) của mọi PR.
- **Bản sửa của** Không có. Chủ dự án đồng ý 19/12 09:00. Trong 30 lượt đo của #380 (P-B52, lượt chạy 50423755113): `m01_idea::tests::deduplicates_title_and_body_hits_before_and_after_rebuild` đỏ ở lượt 8 và 19; `n5_search::tests::projectors::rebuild_after_pruning_leaves_events_after_the_snapshot_pending` đỏ ở lượt 23. Cả hai ngoài nhóm Tauri của P-B52. Sửa 20/12 theo mô phỏng [#432](https://github.com/nguyenvanhoang0/Lilikan/pull/432), chủ dự án đồng ý 08:37 (mục Chốt 20/12).

- **Làn** C · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/tests.rs` | dòng 246–377 | 246–377 | 410 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/tests/projectors.rs` | dòng 313–366 | 313–366 | 198 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/tests/support.rs` | dòng 23–93 | 23–93 | 257 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/rebuild.rs` | dòng 102–137 | 102–137 | 117 |

## Mục tiêu

Hai ca chạy 30 lượt liền trên Windows đều xanh, và nếu lỗi nằm ở mã (không ở bộ thử) thì có ca tái hiện ổn định rồi mới sửa.

## Bất biến

1. Không ignore, không nới thời hạn sản phẩm, không thêm `sleep` cố định; chờ theo điều kiện (mốc thế hệ chỉ mục, sự kiện đã xử lý).
2. Bằng chứng trước: thông báo lỗi và nhật ký của ba lượt đỏ, phân loại mỗi ca là thứ tự thời gian (đồng hồ, nhịp nền N5), khóa tệp Windows, hay lỗi thật của chỉ mục.
3. Lỗi thật của N5 (sự kiện sau mốc chụp bị mất hay đếm hai lần) là lỗi sản phẩm: sửa ở `n5_search/`, ca tái hiện đỏ ổn định trước khi sửa.

**Bằng chứng ba lượt đỏ** (run `50423755113`, TL tải log 20/12 theo câu hỏi của mô phỏng [#432](https://github.com/nguyenvanhoang0/Lilikan/pull/432)):

- Job `155580146585` (lượt 8): `m01_idea::tests::deduplicates_title_and_body_hits_before_and_after_rebuild` panic ở `m01_idea/tests.rs:258:44`: `AppError { code: "db.integrity", detail: Some("locking protocol") }`.
- Job `155580146774` (lượt 19): cùng ca, panic ở `m01_idea/tests.rs:262:9`: «search rebuild did not finish».
- Job `155580146859` (lượt 23): `n5_search::tests::projectors::rebuild_after_pruning_leaves_events_after_the_snapshot_pending` panic ở `n5_search/tests/support.rs:52:36`: `Timeout`. Nghi `support.rs:32` làm mất `busy_timeout` sau lần chờ đầu (mô phỏng #432).

**Cách chạy 30 lượt:** một job Windows tạm (`workflow_dispatch` hoặc trên nhánh) lặp riêng hai ca 30 lần; lỗi chỉ hiện khi chạy cả bộ thì lặp cả binary `lilikan-core` (không gồm Tauri). Gỡ workflow tạm trước khi xin gộp.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | m01_idea dedupe, 30 lượt Windows | 30 xanh |
| 2 | n5 rebuild sau dọn lịch sử, 30 lượt Windows | 30 xanh |
| 3 | Ca tái hiện (nếu lỗi ở mã) | đỏ trước sửa, xanh sau sửa |

## Phạm vi sửa

Hai tệp bộ thử trên và `foundation/n5_search/tests/support.rs` (bộ giữ khóa ghi của bộ thử); `modules/m01_idea/` hoặc `foundation/n5_search/` (mã sản phẩm) chỉ khi Bất biến 3 áp dụng (ghi lý do trong PR). Workflow tạm chạy 30 lượt được thêm trên nhánh và gỡ trước khi xin gộp.

## Hợp đồng

Không đổi lệnh, không migration.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Kế hoạch kèm phân loại từ nhật ký (phiên đầu chỉ nộp kế hoạch)
- [ ] Sửa theo bằng chứng
- [ ] 30 lượt Windows, Bàn giao

## Nghiệm thu

- [ ] Ba ca của Bảng ca đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nhóm ca Tauri (P-B52); ca B40 (P-B53).

## Bàn giao

- **Đã đọc 12/12 mục bước + 4/4 mục phiếu**, thêm 1/1 mục Rust. Đọc thêm các mục từ Mục tiêu đến Không làm để lập kế hoạch theo Bảng ca, mẫu PR để điền PR nháp, và #432 để đối chiếu quyết định 20/12. Tra `n5_search/{tests.rs,query.rs,index.rs,rebuild.rs}`, `n1_vault/{storage/mod.rs,jobs.rs,core_events.rs}` và đoạn `bind`/`catch_up` trong `m01_idea/tests.rs` để xác định cách chờ việc, giữ khóa và chốt mốc đọc.
- **Đã xong** — Kế hoạch phiên đầu trong [PR nháp #459](https://github.com/nguyenvanhoang0/Lilikan/pull/459).
- **Kiểm** — Cổng bắt đầu đạt. GitHub xác nhận các job lượt 8, 19, 23 thất bại. Máy hiện tại bị từ chối tải log thô, nên phân loại dựa trên trích đoạn TL ghi trong phiếu. Chưa chạy ca đỏ hay bộ kiểm.
- **Còn mở** — Chờ xác nhận kế hoạch. Sau đó tái hiện trên mã cũ, sửa theo bằng chứng và chạy 30 lượt Windows.
- **Tiêu hao** — 1 phiên. Chưa có số đo hạn mức 5 giờ trước và sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** — Chưa có câu hỏi về đặc tả MHT-02. Cần kiểm chứng liệu hai lỗi m01 có chung nguyên nhân và worker N5 trả gì trước khi kênh hết hạn.
