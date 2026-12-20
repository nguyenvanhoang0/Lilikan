# P-A42 · Nhập gói nạp cả nhóm bản ghi của một mô-đun

- **Tạo lúc** 2026-12-19 14:10 (UTC+07:00)
- **Ảnh hưởng đến** codec gói mọi mô-đun ([P-M32](P-M32-codec-y-tuong-trong-goi.md), [P-M34](P-M34-codec-goi-wiki.md), [P-M35](P-M35-codec-goi-timeline.md), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md)), lệnh `vault_import` (P-B24).
- **Bản sửa của** [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md). Mô phỏng P-M35 ([#411](https://github.com/nguyenvanhoang0/Lilikan/pull/411)) chỉ ra: đường nhập gọi `codec.load` cho **từng bản ghi một** (`import/apply.rs:444-451`), theo thứ tự chuỗi JSON (`snapshot.rs:205`), trong khi đường dựng lại gọi `load` một lần cho cả nhóm. Codec có bản ghi phụ thuộc nhau (cảnh trỏ Timeline, gộp hồ sơ trỏ hồ sơ) có thể vỡ khóa ngoại khi nhập. Chủ dự án đồng ý 19/12 14:04. Mở rộng 19/12 16:29 (chủ dự án đồng ý): thêm kiểm xung đột trước lô nền, ca 5 của P-M34 (chốt TL trên #399): nhập gói mang trường «Nhóm máu» kiểu tùy chọn vào kho có trường cùng mã kiểu chữ phải dừng `conflict.state` trước khi ghi gì, hiện lô nền đã ghi (đếm 5 dòng sổ, 1 ảnh thay vì 4 và 0). Sửa 19/12 theo mô phỏng #425, chủ dự án đồng ý 19:40 (mục Chốt 19/12). Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#435](https://github.com/nguyenvanhoang0/Lilikan/pull/435), chủ dự án đồng ý 08:37 (mục Chốt 20/12).

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** gỡ yêu cầu «bản ghi tự đủ, thứ tự bất kỳ» khỏi P-M34, P-M35; ca 5 của P-M34

## Mục lục đọc

**9 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A42`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 100–117 | 100–117 | 62 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 183–247 | 183–247 | 203 |
| 3 | `docs/phieu/P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md` | Bất biến | 30–42 | 570 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 86–114 | 86–114 | 149 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 75–90 | 75–90 | 53 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 31–79 | 31–79 | 250 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 17–46 | 17–46 | 93 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 26–34 | 26–34 | 40 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 118–182 | 118–182 | 212 |

## Mục tiêu

Codec giả có hai bản ghi `parent` và `child` (child có khóa ngoại tới parent); chuỗi JSON của `child` đứng trước. Nhập gói vào kho khác: nạp đủ cả hai, không lỗi khóa ngoại. Hiện đường nhập nạp `child` trước và vỡ khóa ngoại.

## Bất biến

1. Với mỗi mô-đun, đường nhập gọi `codec.load` và `codec.verify` **một lần cho cả nhóm** bản ghi được nạp (các mục `take_incoming`, bản sao, mục mới), như đường dựng lại. Nhóm vẫn đến theo thứ tự chuỗi JSON (`snapshot.rs:205`); codec tự xếp phụ thuộc trong `load`.
2. Quyết định hòa giải từng mục (P-A25: `reuse`, `keep_local`, `take_incoming`, `copy`, chưa chọn) và biên nhận từng mục (`op_item_results`) giữ nguyên: mục bỏ qua không vào nhóm; biên nhận vẫn ghi theo từng mục.
3. Lỗi ở nhóm rollback cả lượt nhập như hiện nay; thử lại cùng `job_id` (P-A26) cho cùng kết quả.
4. **Kiểm xung đột trước lô nền:** trước khi lô nghiệp vụ đầu tiên của lượt nhập ghi hay công bố tài nguyên, N1 gọi phép kiểm chỉ đọc của từng codec trên kho đích (phương thức mới của `RestoreCodec`, mặc định trả `Ok`); codec trả `conflict.state` thì lượt dừng, không ghi dòng sổ, tài nguyên hay dữ liệu mô-đun nào; sổ việc ghi kết quả lỗi. Kiểm lại ở biên ghi để xung đột phát sinh sau xem trước cũng dừng trước thay đổi nghiệp vụ.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | nạp đủ, không lỗi khóa ngoại |
| 2 | Như ca 1, `child` chọn `keep_local`, `parent` mới | chỉ `parent` vào nhóm; biên nhận hai mục đúng |
| 3 | Nhóm có một bản ghi `load` lỗi | rollback cả lượt, không biên nhận dở |
| 4 | Thử lại cùng `job_id` sau ngắt | cùng kết quả (hồi quy P-A26) |
| 5 | Codec Wiki giả cũ một bản ghi mỗi hồ sơ | không đổi hành vi (hồi quy P-A25) |
| 6 | Codec giả báo xung đột kiểu trường ở kho đích | `conflict.state`; số dòng `objects` và tài nguyên như trước lượt; sổ việc có một việc `failed` `conflict.state` |
| 7 | Như ca 6, thử lại cùng `job_id` | cùng kết quả, không ghi |
| 8 | Codec không cài phép kiểm | nhập như cũ |
| 9 | Xem trước gói có hai trường khác kiểu ở kho đích | `Ok`, `conflicts` có hai mục kèm `field_code`; `vault_import` trả `conflict.state` |
| 10 | Lượt 1 commit `import.core` và mô-đun A rồi ngắt; thử lại | phép kiểm chỉ xét bản ghi chưa commit |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `package/codecs.rs` (phương thức mới của `RestoreCodec`), `package/reader.rs` (`VerifiedPackage` theo mô-đun), `import/preview.rs` (gọi phép kiểm), kiểu TS sinh lại và bộ thử.

## Hợp đồng

`RestoreCodec` thêm một phương thức kiểm xung đột chỉ đọc có cài mặc định (codec hiện có không phải sửa). Không đổi lệnh, mã lỗi.

**Chốt 19/12** (mô phỏng [#425](https://github.com/nguyenvanhoang0/Lilikan/pull/425), chủ dự án đồng ý 19:40):

- Phép kiểm xung đột là phương thức `RestoreCodec::check_conflicts(&self, workspace: &Connection, records: &[Value]) -> Result<Vec<ImportConflict>, AppError>` (sửa 20/12: trả cả danh sách), mặc định `Ok(vec![])`, nhận bản ghi **gốc** (trước `remap`), bỏ qua khi rỗng.
- Gọi trong giao dịch lô đầu, sau `enqueue_job`, trước `import.core`; `assets::prepare` giữ ở ngoài nếu tệp tạm được dọn khi lượt dừng (ghi vào Bàn giao), không công bố ảnh.
- «Rollback» ở Bất biến 3 và ca 3 nghĩa là rollback **lô mô-đun hiện tại**, chưa ghi `import_receipts`; giữ cơ chế commit theo lô của P-A25, P-A26 (lô nền đã commit không quay lui). Kiểm xung đột ở lô đầu là để lô nền không ghi khi có xung đột.
- `vault_import_preview` gọi cùng `check_conflicts` (chỉ đọc) và liệt kê xung đột; mỗi mục có `module`, `field_code`, `reason_key = "field_kind"`. Còn xung đột thì không nhập được (sửa 20:38, thay «không đổi xem trước» của chốt 19:40; cách làm chốt 20/12 bên dưới).
- Lô mô-đun có `to_load` rỗng thì không gọi `load`, `verify`; mục đã có vẫn `verify` riêng như hiện nay.
- Ca 2 có tiền điều kiện: `child` đã có trong `objects` của kho đích với nội dung khác.

**Chốt 20/12** (mô phỏng [#435](https://github.com/nguyenvanhoang0/Lilikan/pull/435), chủ dự án đồng ý 08:37):

- **Xem trước gọi được phép kiểm:** giữ `check_conflicts` ở `RestoreCodec`; `vault_import_preview` nhận thêm `&RestoreCodecRegistry<'_>`; `VerifiedPackage` mang bản ghi theo mô-đun để xem trước gọi phép kiểm từng nhóm. Các chỗ gọi (`import/mod.rs`, `package/reader.rs`, `import/directory.rs`, `import/archive.rs`, bộ thử) sửa theo.
- **Chỗ chứa:** `ImportPreview` thêm `conflicts: Vec<ImportConflict>` (`module`, `field_code`, `reason_key`, `detail`), liệt kê mọi trường lệch trong một lần. Xem trước trả `Ok` kèm danh sách; `vault_import` tự chặn bằng `conflict.state` ở lô đầu. Kiểu mới có `TS`, sinh lại kiểu TS.
- **Thử lại sau khi lượt trước đã commit một phần:** chỉ truyền vào `check_conflicts` bản ghi chưa có khóa trong `import.committed`.
- **«Dòng sổ» ở Bất biến 4 và ca 6** là dòng `objects`; sổ việc vẫn có một việc `failed` mã `conflict.state` (`enqueue_job`, `run_job`).
- **Ca 1 phải đỏ thật:** lượt nhập bật `defer_foreign_keys` (`apply.rs:142`), nên codec giả tự kiểm phụ thuộc trong `load`/`verify`, không trông vào khóa ngoại lúc `INSERT`.
- `TemporaryAsset::drop` (`assets.rs:43-52`) đã dọn tệp tạm khi `run_job` trả lỗi: không cần ghi lại vào Bàn giao.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Nạp theo nhóm
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt; ca 1 và ca 6 đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec mô-đun (phép kiểm của M2 thuộc P-M34); đối tượng ngoài gói (P-A44); định danh theo loại (P-A43).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 9/9 mục phiếu sau cập nhật #455, 1/1 mục Rust, 1/1 mục TypeScript và xác nhận kèm điều kiện trên #453. Đọc thêm mô phỏng #435, mẫu PR, quyền sở hữu N1 và danh mục để đối chiếu phạm vi. Tra kiểu, điểm gọi và bộ thử trong `import/`, `package/reader.rs` để nối xem trước, `resume.rs`, `jobs.rs`, `assets.rs` để kiểm bằng chứng, lần chạy lỗi và dọn tệp. Tra `tools/check_phieu_doc.py` để cập nhật số dòng riêng phiếu này.
- **Đã xong** Nạp và kiểm một lần cùng nhóm đã ánh xạ, giữ thứ tự nguồn, quyết định và biên nhận từng mục. Nhóm bỏ qua hết chỉ kiểm riêng mục cũ. Lỗi sau lần ghi đầu hoàn tác lô mô-đun, giữ lô nền. Ngắt sau commit rồi tiếp tục bỏ qua mục đã bền, chỉ có một biên nhận cuối.
- **Điểm nối P-B24** `vault_import_preview` nhận thêm `&RestoreCodecRegistry`. `ImportPreview.conflicts: Vec<ImportConflict>` liệt kê mọi trường lệch theo chốt 20/12 (#455), thay giới hạn một lỗi mỗi mô-đun của xác nhận ban đầu. Kiểu TS sinh từ Rust gồm `module`, `field_code`, `reason_key`, `detail`. `matches` giữ theo UUID. Xem trước và biên ghi kiểm nhóm gốc. Nhập trực tiếp báo `conflict.state` với trường lệch đầu tiên. Xung đột sau xem trước giữ nguyên dữ liệu, lưu lần chạy lỗi và bằng chứng để thử lại. `assets::prepare` ở ngoài giao dịch, `TemporaryAsset::drop` dọn tệp trước khi công bố.
- **Kiểm** Ca 1, 6, 7, 9 đỏ trên mã cũ. Ca 2–5, 8, 10 hồi quy xanh. Mười ca và ca kề hai mô-đun qua thư mục, ZIP đạt. Rust đạt 1.124 ca, bỏ qua 3. Đã kiểm SQLite, hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check.
- **Còn mở** P-B24 nối IPC, P-M34 cài phép kiểm Wiki. Theo dõi CI trên #453.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Phiếu chưa ấn định kiểu `detail`. Đã chọn chuỗi chẩn đoán tùy chọn như `AppError.detail`. P-B24 có cần kiểu khác không?
