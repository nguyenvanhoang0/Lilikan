# P-M39 · Tiến độ: lần đăng trùng giờ chọn đúng sự kiện mới nhất

- **Tạo lúc** 2026-12-19 19:50 (UTC+07:00)
- **Ảnh hưởng đến** tổng hợp Tiến độ của [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md) («Đã đăng», «Bản cập nhật chờ đăng»), danh sách lần đăng.
- **Bản sửa của** [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md). Chặn ở duyệt vòng 1 TL trên [#405](https://github.com/nguyenvanhoang0/Lilikan/pull/405) còn mở khi P-M37 đã gộp: gỡ và đăng lại cùng mili giây, ID của lần gỡ lớn hơn ID lần đăng lại thì «Đã đăng» ra 0. Chủ dự án đồng ý 19/12 19:46. Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15. Sửa 20/12 theo mô phỏng [#442](https://github.com/nguyenvanhoang0/Lilikan/pull/442), chủ dự án đồng ý 08:46.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** dang_lam · **Nhận** @linhLan22
- **Cần có trước** — ([P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M39`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 48–182 | 48–182 | 728 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/tests.rs` | dòng 357–411 | 357–411 | 214 |

## Mục tiêu

Chương 3 có lần đăng ID 50 lúc 10 ms, lần gỡ ID 200 thay ID 50 lúc 30 ms, lần đăng lại ID 10 thay ID 200 cũng lúc 30 ms. Tổng hợp ra «Đã đăng» 1; danh sách lần đăng (chỉ có lần đăng, lần gỡ vẫn lọc bỏ như cũ) xếp ID 10 trước ID 50. Đảo thứ tự ID (gỡ nhỏ hơn đăng lại) ra cùng kết quả. Hiện mã chỉ dùng `publication_id DESC` khi trùng giờ nên ca đầu ra 0.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/summary.rs` (phép chọn sự kiện mới nhất và thứ tự danh sách) và bộ thử `m09_pub/tests.rs`.

## Hợp đồng

- Thứ tự sự kiện trong cùng Chương, ngữ cảnh, ngôn ngữ, đích (P-M37, Chốt sau gộp câu 1): khóa sắp toàn phần: `published_utc_ms` giảm dần; cùng giờ thì **độ sâu** giảm dần (số sự kiện cùng giờ mà nó thay, tính bắc cầu theo `replaces_publication_id`); rồi `publication_id` giảm dần. CTE đệ quy dùng `UNION` (không `UNION ALL`) để dừng ở chuỗi vòng của gói sửa tay. Chuỗi chỉ nối các sự kiện cùng `published_utc_ms`. Phép chọn tính trên **mọi** `record_kind` (cả lần gỡ) rồi mới lọc lấy lần đăng cho `list_publications`, để chuỗi đăng lại → gỡ → đăng không đứt mắt xích. Chuỗi rẽ nhánh: thứ tự theo độ sâu rồi ID vẫn là thứ tự toàn phần hợp lệ (chốt 20/12, giữ thay vì thuật toán Kahn).
- Một phép chọn dùng chung cho bốn chỗ: đếm «Đã đăng», chọn lần gần nhất cho «Bản cập nhật chờ đăng», thứ tự `list_publications`, thứ tự `unbound_publications`. Danh sách lần đăng vẫn không có lần gỡ. Không đổi lệnh, không đổi schema.
- Cùng sửa `summary.rs` với [P-A38](P-A38-thu-tu-revision-qua-goi.md) (phép so revision); ai gộp sau thì lấy main rồi ghép.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phép chọn dùng chung
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu: «Đã đăng» 1; đảo ID: vẫn 1.
- [ ] Đã đăng v2, Ready v3, gỡ v2 và đăng lại gắn v2 cùng giờ với lần gỡ (ID gỡ lớn hơn): «Bản cập nhật chờ đăng» hiện v3.
- [ ] Ba sự kiện cùng mili giây: A (ID 100) thay B (ID 300), C (ID 200) không liên quan → thứ tự A, B, C.
- [ ] Hai chuỗi không liên quan cùng giờ: thứ tự theo `publication_id` giảm dần, ổn định qua hai lần đọc.
- [ ] Ca `counts_the_latest_publication_kind_at_the_requested_target` hiện có vẫn đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh ghi lần đăng (Nâng cao); thứ tự revision (P-A38); codec M9 (P-M36); giao diện.

## Bàn giao
