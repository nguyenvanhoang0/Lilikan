# P-A72 · Cần xử lý: đọc danh sách và đánh dấu xong, bỏ qua, mở lại

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** `n2_library`; màn Cần xử lý của [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md) khi nối (dự kiến).
- **Bản sửa của** Không có. Hai lệnh `lib_review_list`, `lib_review_resolve` có trong danh mục từ đầu mà lõi chưa có ca dùng nào: các mô-đun đã ghi việc vào `review_queue` nhưng không ai đọc được. Thấy khi rà phiếu nối đợt 3; chủ dự án đồng ý 25/12 15:37. Sửa 25/12 (TL) theo mô phỏng #874, chủ dự án đồng ý 21:22: thêm chuyển `done` → `stale` cho Hoàn tác, tên cảnh tra kèm ngữ cảnh, thứ tự kiểm khi gửi lại, chốt các trường của lệnh đọc.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #874 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md) đã gộp #679); **Mở khóa** phiếu nối màn Cần xử lý (dự kiến)

## Mục lục đọc

**10 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A72`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–228 | 1–228 | 832 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 112–134 | 112–134 | 126 |
| 3 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 176–200 | 176–200 | 423 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–60 | 1–60 | 263 |
| 5 | `src-tauri/src/library.rs` | dòng 1–80 | 1–80 | 198 |
| 6 | `app/src/lib/features/review-queue/queue.ts` | dòng 1–109 | 1–109 | 397 |
| 7 | `docs/phieu/P-B81-can-xu-ly-va-gan-lai-neo.md` | dòng 30–60 | 30–60 | 863 |
| 8 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 52–53 | 52–53 | 41 |
| 9 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 38–54 | 38–54 | 96 |
| 10 | `app/src/lib/bridge/gen/commands.ts` | dòng 516–521 | 516–521 | 13 |


## Mục tiêu

Tác giả xóa một đoạn có neo cảnh và xóa vĩnh viễn một hồ sơ đang được nhắc tới. Mở Cần xử lý: hai việc đang mở, mỗi việc có tên Truyện, loại việc, tên của thứ bị ảnh hưởng, lúc phát sinh. Lọc theo «Cần gắn lại neo cảnh» còn một. Bấm Bỏ qua thì việc rời danh sách đang mở; xem nhóm Đã bỏ qua thì thấy, bấm Mở lại thì về.

## Bất biến

1. **N2 là nơi duy nhất đọc và đổi trạng thái theo lệnh.** Phiếu không đổi cách các mô-đun mở, đóng việc.
2. **Đánh dấu không sửa dữ liệu gốc.** Bỏ qua hay đánh dấu xong không đụng cảnh, hồ sơ.
3. **Không ghi trên trạng thái đã cũ.** Bên gọi gửi trạng thái đang thấy; khác hiện trạng thì `conflict.stale`. Đích đã đúng trạng thái muốn đặt thì thành công, không ghi (gửi lại an toàn).
4. **Chuyển hợp lệ:** `open` → `done`, `dismissed`; `done`, `dismissed` → `open`; `stale` → `done`; `done` → `stale`, chỉ để Hoàn tác «Đóng việc» của việc «Nguồn đã đổi» ([P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md)). Khác đi thì `input.invalid`. `resolved_utc_ms` có giờ khi thành `done`, `dismissed`; trống khi về `open`, `stale`.
5. **Việc không bị giấu.** Loại việc app chưa biết, đích đã xóa vĩnh viễn, tên không đọc được: vẫn có dòng, tên trống.
6. **N2 không đọc bảng của mô-đun.** Tên hồ sơ, cảnh, ý tưởng lấy qua điểm nối; một điểm nối lỗi thì chỉ các tên đó trống.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Lọc theo loại việc, theo Truyện, theo trạng thái, kết hợp | đúng tập; `counts` theo loại không đổi khi lọc loại |
| 3 | 60 việc, cỡ trang 24, có việc cùng mili-giây | ba trang, không trùng, không sót |
| 4 | Bỏ qua việc vừa được mô-đun đóng | `conflict.stale` |
| 5 | Gửi lại Bỏ qua sau khi mất kết quả | thành công, `resolved_utc_ms` không đổi |
| 6 | Mở lại việc đã xong; đánh dấu `stale` thành bỏ qua; đóng việc `stale` rồi Hoàn tác | `open`, giờ trống; `input.invalid`; về `stale`, giờ trống |
| 7 | Việc của Truyện ở Lưu trữ | không có trong danh sách; khôi phục Truyện thì có lại |
| 8 | Việc của Thư viện (hồ sơ Dùng chung) | có, tên Truyện trống |
| 9 | Đích ở Lưu trữ; đã xóa vĩnh viễn; mã loại lạ | dòng vẫn có, `target_presence` đúng |
| 10 | Tắt Wiki, Timeline | việc cũ vẫn đọc và đánh dấu được |
| 11 | Mô-đun mở lại việc tác giả đã đánh dấu xong | theo cách mô-đun đó đang làm (hồi quy) |
| 12 | Kho chỉ đọc | đọc được; đổi việc `open` sang `done` trả lỗi chỉ đọc sẵn có |
| 13 | Cùng `scene_id` ở hai ngữ cảnh, khác tiêu đề | mỗi việc hiện tên theo ngữ cảnh của nó |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (tách `review.rs` khi cần) và bộ thử; `m01_idea/`, `m02_wiki/`, `m04_tl/`: **chỉ** hiện thực điểm nối tên (ngoài làn A, phiếu cho phép); `src-tauri/src/library.rs`, `main.rs` và bộ thử adapter; kiểu TS sinh lại. Không migration, không thêm tên lệnh.

## Hợp đồng

- `lib_review_list`: `Req { scope_id?, item_kinds?, state, after?, limit }`, `Res { items, next, counts }`. `state` là một giá trị; `counts: [{ item_kind, count }]` đếm theo `scope_id`, `state`, chỉ ở trang đầu (trang sau trống). `item_kinds` rỗng coi như không lọc. `after` là `{ created_utc_ms, item_id }`. `scope_id` của Truyện ở Lưu trữ hay không có thì trả danh sách rỗng. Việc mới nhất trước, rồi theo ID. `limit` 1–200.
- `items: [{ item_id, item_kind, source_part, state, scope_id, story_title, context_id, target_id, target_kind, target_title, target_presence, payload, created_utc_ms, resolved_utc_ms }]`. `target_presence`: `active`, `archived`, `missing`. Đích trống, ở ngoài gói hay đã xóa vĩnh viễn đều là `missing`. Đích là tài nguyên ảnh thì tên trống. `payload` trả nguyên JSON.
- `lib_review_resolve`: `Req { op_id, item_id, expected_state, state }`, `Res { item }`. Kiểm **trạng thái muốn đặt** trước `expected_state`: đã đúng thì trả thành công (ca 5). `op_id` nhận theo chuẩn lệnh ghi, không lưu bảng riêng vì không có migration.
- **Điểm nối tên:** một trait ở N2, ví dụ `ReviewTargetNames { fn kind(&self) -> &str; fn titles(&self, conn, targets: &[(Option<ContextId>, Uuid)]) -> Result<Map<(Option<ContextId>, Uuid), String>, AppError> }` (cảnh có khóa chính gồm cả ngữ cảnh), adapter truyền danh sách. Truyện, Quyển, Chương, Doc do N2 tự đọc. Tên cảnh lấy tiêu đề, trống thì trống.
- Một lượt đọc dùng một ảnh chụp; số câu SQL không tăng theo số việc.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 việc.
- Ngoài miền: gắn lại neo từ màn này; tự đóng việc theo lịch; gộp nhiều việc cùng đích.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Đọc, đánh dấu, điểm nối tên
- [x] Hai lệnh ở adapter, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ba ca của Bảng ca đạt.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #915, duyệt vòng 1 Đạt, CI xanh, gộp `f1de2880` 26/12)

## Không làm

Màn thật (phiếu nối sau); loại việc mới; đổi cách mở, đóng việc của mô-đun.

## Bàn giao

- **Đã đọc 12/12 mục bước + 10/10 mục phiếu**, Rust 1/1, TS 1/1. Đọc thêm phần Bất biến, Bảng ca, Hợp đồng và phạm vi của phiếu để dựng ca. Tra SO_HUU, lỗi, tham số, DDL đối tượng, phạm vi, bảng tên và lưu trữ để ghép khóa. Đọc Vault::read để xác nhận ảnh chụp, helper kho N2, cấu hình, Harness và ca chỉ đọc để dựng dữ liệu. Đối chiếu mẫu PR và khung Bàn giao.
- **Đã xong** ở `fcda5b42`. Hai lệnh đọc và đánh dấu qua Tauri. Phân trang theo thời gian giảm dần rồi ID tăng dần. Đếm trước lọc loại, chỉ trang đầu. Tra tên theo lô, phân biệt cùng một cảnh ở hai ngữ cảnh. Lỗi một nguồn chỉ làm trống tên của nguồn đó. Đánh dấu chỉ đổi hàng việc, gửi lại giữ mốc đóng.
- **Kiểm** 13/13 ca và IPC thành công, lỗi của cả hai lệnh. Thêm 5.000 việc với một nguồn lỗi. Rust fmt, Clippy, test (2.741 đạt, 7 bỏ qua), SQLite, hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check và Node đạt. quick_check hết 900 giây ở cargo test, chạy trực tiếp đạt.
- **Tự kiểm** Đã rà quyết định phiếu và PR. Mã cũ thiếu hai lệnh. Đối chiếu bổ sung sau triển khai bằng cùng 12 ca IPC trên hai bản, đỏ trên bản cũ và xanh trên bản mới. Ca 11 hồi quy xanh từ đầu. Kiểm trạng thái ở giao dịch N2, không vá riêng từng nguồn. Chưa thấy hành vi đã chốt bị bỏ sót.
- **Còn mở** Màn thật thuộc phiếu nối sau. CI xem PR #915.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Có giữ cách trả `notfound.object` khi đánh dấu việc không tồn tại hoặc thuộc Truyện đang Lưu trữ, và dùng chuỗi rỗng cho tên thiếu không?
- **Đã chốt** (chủ dự án 26/12 11:01) Việc của Truyện đang ở Lưu trữ thì `lib_review_resolve` trả `notfound.archived`; việc không có thì giữ `notfound.object`. Sửa ở [P-A73](P-A73-danh-dau-viec-cua-truyen-luu-tru.md). Tên thiếu giữ chuỗi rỗng.
