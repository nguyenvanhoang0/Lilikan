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

Nhịp ghi theo `tham_so [luu]` (lõi nhận lệnh; nhịp do giao diện). Ghi sự kiện `doc.saved` sau ghi bền.

## Miền hỗ trợ
- Trong miền: nội dung đạt `noi_dung.schema.json`; Unicode giữ nguyên từng byte (NFC và NFD là hai nội dung khác nhau, không chuẩn hóa); số nguyên theo MHT-01; tệp kho theo MHT-02; ngắt trước commit.
- Ngoài miền: nội dung không đạt schema trả `input.invalid`, không ghi; `expected_rev` cũ bị từ chối.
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

- Commit triển khai `dc5af2d`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đạt. Cargo báo 132 ca đạt và một ca P-C03 đã được đánh dấu bỏ qua.
- `python3 docs/phat-trien/sqlite/kiem_tra.py`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` và mọi `tools/check_*.py` đạt. Hai bộ kiểm tài liệu đạt 1.860 và 211 mục.
- Trong `app/`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đạt.
- 14 bộ thử P-A04 đạt. Đo riêng với chương mẫu 20.000 từ trên Cloud Linux ở chế độ debug, lưu 10,0 ms và mở 10,0 ms.
- Phiếu kế trên làn A là [P-A05](P-A05-phien-ban-va-lich-su.md).

### Câu hỏi cho chủ dự án

- P-A04 · 17 §5.3 đề xuất zlib mức 3, còn DDL v0 nhận `zstd` và `none`. Lõi ghi zstd mức mặc định, đọc cả hai codec và dùng khóa `1:<sha256>` cho schema hiện tại. Chủ dự án có chốt codec và cách biểu diễn khóa này cho dữ liệu v0 không?
- P-A04 · 17 §5.2 giữ revision khi nội dung và đích tương đương. P-A04 dùng chung blob giữa các revision có cùng nội dung, giữ nguyên mốc khi lưu lặp ở cùng đầu và dùng `doc.saved` cho lần đổi nội dung. Hợp đồng giao tiếp yêu cầu mutation kèm sự kiện. Có cần bổ sung mã sự kiện riêng cho lúc tạo Doc trắng không?
- P-A03, P-B05 · Danh mục lệnh nêu cả tạo Doc độc lập và tạo Doc trong Chương. P-A04 tạo Doc độc lập trong ngữ cảnh đã có. Ca dùng N2 nào sẽ đặt Doc vào Chương trong cùng giao dịch khi nối adapter?
- P-A09, P-B05 · Theo danh mục, lệnh lõi `ed_doc_open` đọc đầu làm việc. 17 §5.1 chọn bản chính khi mở thường và dùng điểm cục bộ cho Viết tiếp. Lớp nối nào sẽ chọn kiểu mở và quản lý một `Editor` dùng chung giữa các cửa sổ của một không gian?
- P-A06 · Schema khung cho phép giữ nguyên tham chiếu ảnh trong JSON, còn schema nút chưa công bố trường ID ảnh. Trường nào sẽ dùng để lập `content_assets` khi có nút ảnh?
