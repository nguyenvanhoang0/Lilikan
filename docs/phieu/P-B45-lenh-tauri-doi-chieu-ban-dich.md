# P-B45 · Lệnh Tauri của Đối chiếu bản dịch

- **Tạo lúc** 2026-12-19 14:25 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Đối chiếu bản dịch (P-B50), [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md), `lenh_nen_v0.toml` (hai lệnh `tr_*` thêm 19/12).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12). Theo quy tắc «lệnh ghi chờ codec» (`phieu-viec.md`, 18/12) phiếu chờ [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md). Chủ dự án đồng ý 19/12 14:14. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#447](https://github.com/nguyenvanhoang0/Lilikan/pull/447), chủ dự án đồng ý 10:55 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo mô phỏng #506 (nhóm 2): `#[ts(optional)]` cho `url`, `pub use` ở `m10_tr/mod.rs`, sinh lại TS. Sửa 21/12 theo mô phỏng #506 (nhóm 4): mục Chốt 21/12 ở Hợp đồng.

- **Làn** B · **Bước** Đợt 3 (3c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** — ([P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md) đã gộp 21/12 #478, [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) registry codec chung của adapter đã gộp 21/12 #279; [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md) đã gộp); **Mở khóa** P-B50 (dự kiến)

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B45`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md` | Hợp đồng | 32–40 | 275 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/types.rs` | toàn tệp | 1–99 | 320 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 1–86 | 1–86 | 366 |
| 4 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | toàn tệp | 1–165 | 666 |
| 5 | `crates/lilikan-core/src/modules/m10_tr/mod.rs` | toàn tệp | 1–44 | 122 |
| 6 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 67–68 | 67–68 | 82 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả gắn EN v2 với nguồn VI v1, đổi sang VI v2 có xác nhận, rồi đọc danh sách phiên bản của Doc EN kèm trạng thái `current`, `needs_review`, `source_missing`, qua hai lệnh Tauri sinh kiểu TS. Đăng ký codec `m10_tr` vào registry sao lưu và phục hồi của adapter.

## Điểm nối

- `modules/m10_tr/source.rs` `set_source(vault, &SetSourceReq, now)`; `comparison.rs` `list_sources(vault, context_id, doc_id)`; kiểu ở `types.rs` (`SetSourceReq`, `SourceReference`, `ExternalSource`, `VersionSource`).
- Codec `m10_tr` của P-M38 → registry ở adapter (cùng chỗ P-B24 đăng ký `m02_wiki`).

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M10, đăng ký lệnh và codec), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m10_tr/types.rs` chỉ thêm derive `Serialize`, `Deserialize`, `TS` và bốn kiểu `TrSourceSetReq`, `TrSourceSetRes`, `TrSourceListReq`, `TrSourceListRes`, kèm `#[ts(optional)]` cho `ExternalSource.url` (tiền lệ `n3_editor/mod.rs`); `m10_tr/mod.rs` thêm `pub use` bốn kiểu đó (ngoại lệ làn D, ghi lý do trong PR). Chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #506). Không SQL, không nghiệp vụ ở adapter.

## Hợp đồng

- `tr_source_set` (mutation, có `op_id`): Req `{ op_id, context_id, translated_doc_id, translated_version_id, source: { revision: { doc_id, revision_id } } | { external: { label, url? } }, confirmed }`; Res `{ source_binding_id }`.
- `tr_source_list` (query): Req `{ context_id, doc_id }`; Res `{ versions: VersionSource[] }` (`TrSourceListRes`), `versions` như `list_sources` trả (sửa 20/12 19:26, khớp Chốt).
- `source` dạng gắn thẻ ngoài, chữ thường: `{revision: {doc_id, revision_id}}` hoặc `{external: {label, url?}}`; `url` kiểu `url?: string` (không `string | null`); gửi `url: null` trả `input.invalid`.
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `module.off` kèm `detail = "lang.pair"`). Tên lệnh đã ghi ở `lenh_nen_v0.toml`.

**Chốt 20/12** (mô phỏng [#447](https://github.com/nguyenvanhoang0/Lilikan/pull/447), chủ dự án đồng ý 10:55):

- P-B24 dựng một `CodecRegistry` và một `RestoreCodecRegistry` dùng chung cho adapter, đăng ký mọi codec đã gộp (báo cáo định kì 03:30, Quyết định TL trên #279); phiếu này chỉ thêm một dòng đăng ký `m10_tr`.
- Giữ chốt 19/12 (#434): `source` gắn thẻ ngoài, chữ thường; kiểu Req/Res ở `m10_tr/types.rs` kèm `TS`. `TrSourceListRes` là object `{ versions: [...] }`.
- Lỗi đi nguyên từ lõi, kể cả `notfound.archived` khi Doc đã Lưu trữ (giao diện đề nghị khôi phục, `loi.toml`).
- `op_id` có trong Req; đặt lại cùng nguồn trả ID cũ, không tạo dòng mới (MHT-06); lõi không lưu `op_id`.

**Chốt 21/12** (mô phỏng #506, chủ dự án đồng ý 09:03):

- **`url: null`:** adapter đọc Req qua `serde_json::Value` (hoặc kiểu trung gian) để trả `input.invalid` (`url`) thay vì lỗi giải mã của IPC (thành `internal.bug`).
- Lỗi đi nguyên còn gồm `notfound.archived`.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Hai lệnh, kiểu TS sinh
- [x] Đăng ký codec `m10_tr`
- [x] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [x] Gắn, đổi có xác nhận, đọc qua lệnh cho đúng kết quả của ca 7F bước 1 (P-M25).
- [x] Đổi nguồn thiếu `confirmed` trả `input.invalid`; `lang.pair` tắt thì ghi trả `module.off`, đọc vẫn chạy.
- [x] Sao lưu rồi phục hồi qua adapter giữ liên kết (codec đã đăng ký).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện (P-B50); đổi ngôn ngữ Doc; thuật ngữ, gói ngữ cảnh (P-M30).

## Bàn giao

- **Đã đọc 12/12 mục bước + 6/6 mục phiếu**, Rust 1/1, TypeScript 1/1. Đọc thêm mục tiêu, điểm nối, phạm vi, hợp đồng, nghiệm thu và giới hạn của P-B45 để áp dụng các chốt. Tra SO_HUU, danh mục và mẫu PR để kiểm phạm vi, mã và bàn giao. Đọc phần chọn revision trong n3_editor/mod.rs và src-tauri/src/editor.rs vì ca VI v2 mở nhầm bản chính. Tra n4_versions/create.rs để kiểm đầu đang viết, bộ thử M10 và P-B24 để dựng kho và phục hồi.
- **Đã xong** Hai lệnh Tauri dùng ca có sẵn của M10. Kiểu TS phân biệt revision và external, cho phép bỏ url. Registry chụp và phục hồi cùng dùng TrPackageCodec.
- **Kiểm** Sáu ca adapter đỏ trên mã cũ do thiếu lệnh hoặc thiếu codec, nay xanh. Đã kiểm gửi lại, đổi có xác nhận, ba trạng thái, nguồn ngoài, lỗi url, tắt lang.pair và ID sau phục hồi. 39 ca M10 đạt. quick_check 10/10 gồm fmt, Clippy, cargo test, mọi check_*.py, check, lint, format:check và node --test. Kiểm SQLite và hợp đồng đạt. Máy thiếu sudo nên dùng thư viện Tauri giải nén trong thư mục tạm.
- **Tự kiểm** Đã đọc các quyết định trên phiếu và PR. Các ca đỏ gọi IPC và sao lưu thật qua adapter thử. Đã sửa ở điểm đăng ký lệnh và codec, giữ nghiệp vụ tại lõi. Không thấy thiếu hành vi đã chốt.
- **Còn mở** Giao diện thuộc P-B50.
- **Tiêu hao** Hạn mức 5 giờ trước → sau không có số đo. Một phiên, ngữ cảnh cao nhất ước tính 55k token.
- **Câu hỏi cho chủ dự án** Không có.
