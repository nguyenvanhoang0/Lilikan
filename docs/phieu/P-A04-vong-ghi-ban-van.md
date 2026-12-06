# P-A04 · Ghi và mở Doc theo revision, không mất chữ khi ngắt

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** [P-A05](P-A05-phien-ban-va-lich-su.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md), [P-C04](P-C04-tim-kiem-co-ban.md), [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Ca dùng N3, N4 cho `ed_doc_create`, `ed_doc_open`, `ed_doc_save`: nội dung có cấu trúc lưu `content_blobs` theo hash, `doc_revisions` bất biến, `doc_heads`, kiểm `expected_rev`.

## Đọc

- [09 · N3](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-02), [N4](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-phien-ban)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.1–5.3
- `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql`, `0004_n4_phien_ban.sql`
- `docs/phat-trien/sqlite/json/noi_dung.schema.json`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/`, `foundation/n4_versions/`

## Hợp đồng

`conflict.stale` khi `expected_rev` cũ; `conflict.edit_rights` khi khung khác giữ quyền.

## Dữ liệu

Nhịp ghi theo `tham_so [luu]`. Lõi nhận lệnh, nhịp do giao diện. Ghi `doc.created` khi tạo Doc trắng và `doc.saved` khi nội dung đổi, cùng giao dịch với thay đổi.

## Miền hỗ trợ
- Trong miền: nội dung đạt `noi_dung.schema.json`; Unicode giữ nguyên từng byte (NFC và NFD là hai nội dung khác nhau, không chuẩn hóa); số nguyên theo MHT-01; tệp kho theo MHT-02; ngắt trước commit; gửi lại theo MHT-06.
- Ngoài miền: nội dung không đạt schema hoặc vượt độ sâu mặc định của `serde_json` (17 §5.3) trả `input.invalid`, không ghi; `expected_rev` cũ bị từ chối.
- Đã chốt 05/12: thời gian theo MHT-04; `Vault::read` thấy một mốc cho cả closure (Thiết kế SQLite §3); không giới hạn kích thước một Doc ở v0, đo với chương 20.000 từ.

## Tiến độ

- [x] `content_blobs` theo hash
- [x] `ed_doc_create`, `ed_doc_open`
- [x] `ed_doc_save` kiểm `expected_rev`, ghi `doc.saved`
- [x] Bộ thử ngắt giữa giao dịch

## Nghiệm thu

- [x] Lưu rồi mở lại đúng nội dung, kể cả Unicode tổ hợp và NFD
- [x] Hai lần lưu cùng nội dung dùng chung một blob
- [x] `expected_rev` cũ bị từ chối, không đè bản mới
- [x] Ngắt giữa giao dịch (giả lập panic trước commit): mở lại thấy revision trước, không hỏng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm phiên bản v2, khôi phục (P-A05).

## Bàn giao

- Commit triển khai `1e74225` sau rebase lên `main` tại `23a562d`. Commit sửa sau duyệt `07be8a3`.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` và `cargo test -q --locked` đạt. Cargo báo 141 ca đạt, gồm 17 ca P-A04, và một ca P-C03 có thuộc tính bỏ qua.
- `python3 docs/phat-trien/sqlite/kiem_tra.py`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` và mọi `tools/check_*.py` đạt. Hai bộ kiểm tài liệu đạt 1.864 và 211 mục.
- Trong `app/`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đạt. `git diff --check` đạt, kiểu TypeScript sinh ra khớp bản commit.
- Chương mẫu 20.000 từ trên Cloud Linux ở chế độ debug lưu 19,4 ms và mở 15,3 ms.
- Phiếu kế trên làn A là [P-A05](P-A05-phien-ban-va-lich-su.md). [P-A12](P-A12-chuong-co-doc-trong.md) nối ca tạo Doc vào lệnh tạo Chương sau P-A03 và P-A04.

### Quyết định sau duyệt vòng 1

- **A04-Q1.** Theo 17 §5.3 và DDL v0, ghi zstd mức mặc định, đọc zstd/none, sắp khóa JSON theo thứ tự byte, giữ `float_roundtrip`, dùng khóa `1:<sha256>`.
- **A04-Q2, Q4.** `n3_editor::create_doc` nhận giao dịch của bên gọi. Tạo Doc trắng phát đúng một `doc.created` cùng revision đầu có `is_content_write = 0`. Khi bên gọi rollback, Doc, blob, revision và sự kiện đều bị bỏ. Bộ thử `rolls_back_doc_creation_with_the_callers_transaction` kiểm giao dịch chung.
- **A04-Q3.** Dùng `op_id` làm ID Doc khi tạo và ID revision khi lưu có thay đổi. Lượt gửi lại đúng yêu cầu của lần lưu có thay đổi trả revision đã ghi khi mốc đó còn trong lịch sử. Lượt lưu không đổi giữ nguyên mốc và gửi lại được khi đầu vẫn là mốc gốc. Gửi lại sau một mutation khác cùng đích nằm ngoài MHT-06 và có thể trả `conflict.stale`.
- **A04-Q5.** Giữ `jsonschema`, `zstd` và `float_roundtrip`. Đã bỏ `unbounded_depth` và `serde_stacker`. Lõi trả `input.invalid` cho cây vượt giới hạn mặc định theo 17 §5.3. [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/46#issuecomment-7453673794)

### Ca tái hiện

- `cargo test -q -p lilikan-core creates_one_blank_version_on_create_retry` đỏ trước sửa vì có 0 sự kiện tạo, trong khi phải có 1. Sau sửa, ca đạt với một `doc.created` và không phát lại khi gửi lại cùng `op_id`.
- `cargo test -p lilikan-core -q rejects_content_beyond_the_default_json_reader_limit` đỏ trước sửa vì cây ở ngưỡng bộ đọc từ chối vẫn được bộ ghi chấp nhận. Sau sửa, ca đạt với cây 127 tầng ghi và mở được, cây 128 tầng trả `input.invalid`.
- `round_trips_the_pb04_editor_tree_and_preserves_block_ids` kiểm đầu ra editor có tiêu đề, đoạn, xuống dòng chủ ý và dấu phân cảnh. Cây mở lại đạt cả hai schema và giữ ID các đoạn.

### Việc còn mở

- Việc đồng bộ blob giả trong `du_lieu_mau/workspace.sql` và gom helper thư mục thử, cận MHT-01 dùng chung được dành cho TL dọn dẹp. Blob mẫu hiện tại có payload ngoài schema P-A04. Dạng số tự dựng `1e3` cho giá trị nguyên nằm ngoài MHT-01.
- Chọn bản chính thuộc P-A05. Viết tiếp thuộc P-A09 và nối luồng thuộc P-B05. Tham chiếu `content_assets` được lập khi có schema nút ảnh theo luồng P-A06.
