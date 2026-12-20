# P-D06 · Bộ dữ liệu mẫu đợt 3 cho vỏ giao diện và bộ thử

- **Tạo lúc** 2026-12-19 14:35 (UTC+07:00)
- **Ảnh hưởng đến** giao diện đợt 3 (P-B46–P-B50) dựng trên cầu mẫu, bộ thử giao diện; mẫu «Mùa gió chướng» ở `app/src/lib/samples/`.
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12, dùng cho chặng 3d). Chủ dự án đồng ý 19/12 14:14. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#441](https://github.com/nguyenvanhoang0/Lilikan/pull/441), chủ dự án đồng ý 08:46.

- **Làn** D · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** dựng P-B46–P-B50 trên cầu mẫu

## Mục lục đọc

**3 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D06`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/samples/workspace.json` | dòng 1–60 | 1–60 | 145 |
| 2 | `app/src/lib/samples/workspace.test.js` | dòng 1–60 | 1–60 | 212 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | Mô-đun | 69–108 | 703 |

## Mục tiêu

Mẫu «Mùa gió chướng» có thêm dữ liệu của sáu mô-đun đợt 3, liên kết chéo bằng ID có sẵn trong mẫu: 12 ý tưởng (Riêng và Dùng chung, có thẻ, 3 đã dùng), 6 hồ sơ Wiki (2 Dùng chung, 1 đã gộp, có bí danh), Timeline với 8 cảnh (2 ở «Chưa phân bổ», 1 Arc), 10 phiên viết qua 5 ngày (một phiên qua nửa đêm, một ngày có ghi thủ công), 1 đích đăng với 4 lần đăng (một chưa gắn bản, một gỡ), 1 cặp bản dịch VI–EN có một phiên bản `needs_review`. Giao diện đợt 3 dựng trên cầu mẫu mà không phải tự bịa dữ liệu.

## Phạm vi sửa

`app/src/lib/samples/` (dữ liệu và bộ thử dữ liệu). Thư mục thuộc làn B (`SO_HUU.toml`): ngoại lệ của phiếu này, chỉ dữ liệu mẫu, ghi lý do trong PR. Không sửa thành phần, cầu hay `types/gen`.

## Hợp đồng

- Mỗi khối dữ liệu theo hình dạng kiểu TS sinh của mô-đun đó nếu đã có (`app/src/lib/types/gen/`), không thì theo cột DDL (`docs/phat-trien/sqlite/`); trường không có trong DDL hay kiểu sinh thì không thêm.
- Mã loại, trạng thái lấy từ `danh_muc_ma.toml`; mã chưa có trong `codes.ts` thì bộ thử dữ liệu đọc thẳng `danh_muc_ma.toml` (như `workspace.test.js` đọc `lib.page_size`). Mã chưa có trong danh mục (ví dụ `journey_manual_entries.work_kind`): hỏi TL, không tự đặt.
- Bổ sung bảng nền cần cho tham chiếu (`objects`, `doc_versions`, `doc_revisions`, `doc_version_tips`, Chương và Doc EN cần thiết) vào `workspace.json`, nối đuôi, giữ nguyên dữ liệu cũ.
- «Dùng chung» thể hiện qua `objects.owner_scope_id = library_id`; không đổi kiểu `SharedRef`, không sửa `samples/index.ts`.
- Ý tưởng theo lược đồ sau P-M17 (`m01_idea/0002`): `lifecycle_code`, `use_code` có `reference`, `idea_uses.detached_utc_ms`, `was_used`; `status_code` để `unused`.
- Trạng thái dẫn xuất (`needs_review`, đã dùng, đã gộp) dựng bằng dữ liệu, không thêm trường. Ví dụ `needs_review`: EN v2 gắn VI v1 r1 trong khi tip của VI v1 là r2.
- Mọi ID tham chiếu tới thực thể có trong mẫu; bộ thử dữ liệu kiểm điều này.
- Ngày giờ trong khoảng 01/12–05/12/2026 (UTC+07:00), khớp ví dụ ở P-M29; kịch bản lần đăng theo P-M37 (có đăng lại nếu cần). Giữ ID có sẵn trong `du_lieu_mau/workspace.sql` (khớp ID, tên), không chép `status_code`, `use_code` theo lược đồ cũ.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Dữ liệu sáu mô-đun
- [x] Bộ thử dữ liệu (ID tham chiếu, mã thuộc danh mục, số lượng)
- [x] Bàn giao

## Nghiệm thu

- [x] Số lượng và các ca đặc biệt ở Mục tiêu có trong mẫu.
- [x] Bộ thử dữ liệu đỏ khi đổi một ID tham chiếu thành ID không có.
- [x] `pnpm` lint, check, test và bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh.

## Không làm

Cầu mẫu cho lệnh (thuộc phiếu giao diện); dữ liệu đợt 4 (Quan hệ, Lịch, Mệnh đề, Dữ kiện).

## Bàn giao

- **Đã đọc** 12/12 mục bước + 3/3 mục phiếu + 1/1 mục TypeScript. Đọc thêm Mục tiêu–Không làm của phiếu, khung Bàn giao, tiêu chí L2, mẫu PR và `SO_HUU.toml` để xác định phạm vi. Đối chiếu #409/#434, mô phỏng #441, danh mục, tham số, lỗi, lệnh, DDL và mẫu SQLite để chọn hình dạng và mã. Đọc đoạn hợp đồng P-M20/M25/M29/M37 và `samples/index.ts` để giữ đường đọc cũ. Tra `uses.rs`, `ideas.rs`, `lifecycle.rs`, `shared_stamp.rs`, `view.rs`, `comparison.rs`, `content.rs` để xác định đích lượt dùng, gộp, tip nguồn và blob. Tra bộ thử N2/N4 đọc mẫu cũ và ca Rust Windows để đối chiếu CI.
- **Đã xong** Dữ liệu và bộ thử cho 12 ý tưởng, 6 hồ sơ Wiki, 8 cảnh và 1 Arc, 10 phiên viết, 4 lần đăng và một cặp VI–EN. Commit dữ liệu `d1fefbb`, `de54361`. Dùng chung có chủ Thư viện và liên kết tới Truyện. Tám cảnh đều hiện trong luồng đọc cảnh dự kiến. Mẫu M10 dùng tip VI r2 trong khi lượt Viết tiếp cũ của Mùa gió chướng vẫn đọc r1.
- **Kiểm** 9/9 ca mới đỏ trên mẫu cũ rồi xanh. Ba ca Dùng chung và Timeline đỏ trước khi bổ sung liên kết và chỉnh trạng thái cảnh. Đổi UUID đích thật làm ca kiểm tham chiếu đỏ đúng trường. 158/158 ca Node đạt, cùng `pnpm` check, lint, format:check, build, DDL, hợp đồng, mọi `check_*.py` và Quick Check 6/6. Chèn 148 hàng và 7 liên kết Dùng chung vào DDL với khóa ngoại bật. Bộ Rust chạy trên CI do máy Cloud thiếu Cargo và thư viện Tauri. Kết quả Playwright và CI hiện ở PR.
- **Còn mở** Cầu mẫu đợt 3 thuộc P-B46–P-B50.
- **Tiêu hao** 1 phiên. Phiên Cloud chưa có số đo % hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

- Có sinh thêm mã mô-đun vào `codes.ts` ở phiếu riêng và chốt danh mục `journey_manual_entries.work_kind` không? Bộ thử hiện dùng mã loại sinh sẵn, đọc các mã mô-đun trực tiếp từ TOML và dùng `writing` cho bản ghi thủ công theo mã hoạt động N6.
- P-M37 có cần mẫu `republish` riêng không? Mẫu này dùng ba lần đăng, trong đó một lần chưa gắn bản, và một lần gỡ. Ngày giờ theo khoảng P-D06 đã chốt.
