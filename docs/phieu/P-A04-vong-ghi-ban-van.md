# P-A04 · Ghi và mở Doc theo revision, không mất chữ khi ngắt

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho · **Nhận** —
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
- **Cần chốt trước `san_sang`:** mốc thời gian revision theo MHT-04 (đề xuất); lượt đọc thấy một ảnh chụp cho cả closure (A07-Q2); có giới hạn kích thước một Doc không (đề xuất: không giới hạn ở v0, đo với chương 20.000 từ).

## Tiến độ

- [ ] `content_blobs` theo hash
- [ ] `ed_doc_create`, `ed_doc_open`
- [ ] `ed_doc_save` kiểm `expected_rev`, ghi `doc.saved`
- [ ] Bộ thử ngắt giữa giao dịch

## Nghiệm thu

- [ ] Lưu rồi mở lại đúng nội dung, kể cả Unicode tổ hợp và NFD
- [ ] Hai lần lưu cùng nội dung dùng chung một blob
- [ ] `expected_rev` cũ bị từ chối, không đè bản mới
- [ ] Ngắt giữa giao dịch (giả lập panic trước commit): mở lại thấy revision trước, không hỏng
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm phiên bản v2, khôi phục (P-A05).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
