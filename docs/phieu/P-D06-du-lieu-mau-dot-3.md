# P-D06 · Bộ dữ liệu mẫu đợt 3 cho vỏ giao diện và bộ thử

- **Tạo lúc** 2026-12-19 14:35 (UTC+07:00)
- **Ảnh hưởng đến** giao diện đợt 3 (P-B46–P-B50) dựng trên cầu mẫu, bộ thử giao diện; mẫu «Mùa gió chướng» ở `app/src/lib/samples/`.
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12, dùng cho chặng 3d). Chủ dự án đồng ý 19/12 14:14. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#441](https://github.com/nguyenvanhoang0/Lilikan/pull/441), chủ dự án đồng ý 08:46. Sửa vòng 1 theo [quyết định TL trên PR #454](https://github.com/nguyenvanhoang0/Lilikan/pull/454#issuecomment-7879134333).

- **Làn** D · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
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
- Mã loại, trạng thái lấy từ `danh_muc_ma.toml`; mã chưa có trong `codes.ts` thì bộ thử dữ liệu đọc thẳng TOML. Bản ghi thủ công của mẫu dùng `writing` theo mã hoạt động N6. Tập giá trị `journey_manual_entries.work_kind` chốt khi làm ca dùng ghi.
- Bổ sung bảng nền cần cho tham chiếu (`objects`, `doc_versions`, `doc_revisions`, `doc_version_tips`, Chương và Doc EN cần thiết) vào `workspace.json`, nối đuôi, giữ nguyên dữ liệu cũ.
- «Dùng chung» thể hiện qua `objects.owner_scope_id = library_id`. Liên kết `scope_shared_refs` dùng đúng các cột DDL, gồm `added_utc_ms`. Kiểu `SharedRef` và `samples/index.ts` giữ hợp đồng đọc hiện có.
- Ý tưởng theo lược đồ sau P-M17 (`m01_idea/0002`): `lifecycle_code`, `use_code` có `reference`, `idea_uses.detached_utc_ms`, `was_used`; `status_code` để `unused`.
- Trạng thái dẫn xuất (`needs_review`, đã dùng, đã gộp) dựng bằng dữ liệu, không thêm trường. Ví dụ `needs_review`: EN v2 gắn VI v1 r1 trong khi tip của VI v1 là r2.
- Mọi ID tham chiếu tới thực thể có trong mẫu; bộ thử dữ liệu kiểm điều này. Doc gắn Chương trỏ tới revision của chính Doc đó trong cùng ngữ cảnh.
- Ngày giờ trong khoảng 01/12–05/12/2026 (UTC+07:00), khớp ví dụ ở P-M29. Mẫu có ba hàng `publish` (một chưa gắn bản) và một `unpublish`. Ca đăng lại và trùng giờ thuộc P-M37/P-M39. Giữ ID và tên có sẵn trong `du_lieu_mau/workspace.sql`; dùng `status_code` và `use_code` theo lược đồ hiện hành.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Dữ liệu sáu mô-đun
- [x] Bộ thử dữ liệu (ID tham chiếu, mã thuộc danh mục, số lượng)
- [x] Bàn giao

## Nghiệm thu

- [x] PR #454 Đạt (Hà), CI 5/5, gộp 2425477 20/12.
- [x] Số lượng và các ca đặc biệt ở Mục tiêu có trong mẫu.
- [x] Bộ thử dữ liệu đỏ khi đổi một ID tham chiếu thành ID không có.
- [x] `pnpm` lint, check, test và bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh.

## Không làm

Cầu mẫu cho lệnh (thuộc phiếu giao diện); dữ liệu đợt 4 (Quan hệ, Lịch, Mệnh đề, Dữ kiện).

## Bàn giao

- **Đã đọc** 6/6 mục bước sửa góp ý + 3/3 mục phiếu + 1/1 mục TypeScript. Đọc báo cáo vòng 1, quyết định TL #454 và phần Hợp đồng cập nhật trên `main` (#456). Đối chiếu DDL `nen/0002_n2_cau_truc.sql` của `scope_shared_refs` và các hàng Doc/revision để kiểm khóa và ngữ cảnh.
- **Đã xong** Đủ dữ liệu sáu mô-đun. Commit `38cb58b` sửa cả bảy liên kết Dùng chung sang `added_utc_ms` và kiểm revision của Doc gắn Chương theo Doc và ngữ cảnh. Mã mẫu và kịch bản đăng theo quyết định TL ghi trong Hợp đồng.
- **Kiểm** `node --test src/lib/samples/workspace-round-three.test.js` có 5 ca đỏ trước khi sửa, 14/14 đạt sau sửa. Hai UUID thiếu, revision của Doc khác và ngữ cảnh khác đều bị từ chối. Thử riêng ba lần đổi ID trong tệp mẫu đều đỏ đúng trường. Chèn thử 7/7 liên kết vào SQLite theo DDL. Node 163/163, `pnpm` check, lint, format:check, build, DDL, hợp đồng và mọi `check_*.py` đạt. Rust chạy trên CI vì Cloud thiếu Cargo. Kết quả CI và Playwright hiện trên PR.
- **Còn mở** Cầu mẫu đợt 3 thuộc P-B46–P-B50. Ca dùng ghi sẽ chốt tập giá trị `work_kind`.
- **Tiêu hao** 2 phiên. Cloud thiếu số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án** Đã chốt ở [quyết định TL trên PR #454](https://github.com/nguyenvanhoang0/Lilikan/pull/454#issuecomment-7879134333).
