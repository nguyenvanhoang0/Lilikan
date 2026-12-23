# P-B88 · Lệnh Tauri xác nhận và thu hồi mốc Xong nháp, Đã biên tập

- **Tạo lúc** 2026-12-22 22:52 (UTC+07:00)
- **Ảnh hưởng đến** [P-B55](P-B55-lenh-tauri-tien-do.md) (cùng thêm `progress_id` vào `ConfirmProgress`), màn Tiến độ [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md), phiếu nối lệnh thật P-B49 (dự kiến), `lenh_nen_v0.toml` (ba lệnh `lib_progress_*`, thêm 22/12).
- **Bản sửa của** Không có. Tách từ câu 2 của mô phỏng P-B55 ([#589](https://github.com/nguyenvanhoang0/Lilikan/pull/589)), chốt trên PR đó 22/12 20:25: 09 M9 cho tác giả xác nhận các mốc này ở màn Tiến độ, nhưng chưa có lệnh nào ghi.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A31](P-A31-xac-nhan-va-thu-hoi-tien-do-chuong.md) đã gộp #319; mốc Tiến độ đã đi theo gói của N1 nên không chờ codec nào); **Mở khóa** P-B49 (dự kiến, cùng P-B55)

## Mục lục đọc

**6 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B88`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 12–115 | 12–115 | 421 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 136–221 | 136–221 | 292 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 13–70 | 13–70 | 204 |
| 4 | `src-tauri/src/library.rs` | dòng 1–60 | 1–60 | 145 |
| 5 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1196–1202 | 1196–1202 | 390 |
| 6 | `docs/phieu/P-B55-lenh-tauri-tien-do.md` | Hợp đồng | 40–56 | 473 |

## Mục tiêu

Qua lệnh Tauri, tác giả đánh dấu Chương 12 «Xong nháp» ở revision r5, rồi «Đã biên tập» ở r7. Đọc lại thấy hai mốc với đúng revision. Thu hồi «Đã biên tập»: còn «Xong nháp» ở r5, lịch sử vẫn giữ.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (hàm lệnh và kiểu Req, Res; thêm `progress_id: Option<Uuid>` vào `ConfirmProgress`, trống thì sinh ID mới như hiện nay; ngoại lệ làn A, ghi lý do trong PR), `src-tauri/src/library.rs`, `main.rs`, kiểu TS sinh lại, bộ thử. `progress_id` cũng nằm trong phạm vi P-B55: bên gộp sau dùng lại, không thêm lần hai. Không SQL ở adapter, không migration, không giao diện.

## Hợp đồng

- **`lib_progress_get`** (query): Req `{ context_id, chapter_id, language_tag }`; Res `{ stages }`, mỗi mục `{ progress_id, stage_code, doc_id, revision_id, confirmed_utc_ms }`, theo `current_progress`. Gồm cả `ready`, `published` nếu có.
- **`lib_progress_confirm`** (mutation): Req `{ op_id, context_id, chapter_id, language_tag, stage_code, doc_id?, revision_id? }`; Res `{ progress_id }`. `stage_code` là `planned`, `writing`, `draft_done` hoặc `edited`. `ready` và `published` trả `input.invalid` (`stage_code`): hai mốc đó có đích, đi qua `pub_readiness_confirm` và `pub_record_add`.
- **`lib_progress_revoke`** (mutation): Req `{ op_id, progress_id }`; Res `{}`. Mốc `ready`, `published` trả `input.invalid` (`progress_id`), không ghi.
- **Gửi lại (MHT-06):** `op_id` là `progress_id` của lượt xác nhận. Tra `work_progress` theo ID này **trước** khi gọi `confirm_progress`: cùng ngữ cảnh, Chương, ngôn ngữ, mốc, Doc, revision thì trả ID đó, không ghi, kể cả khi mốc đã bị một lượt sau thu hồi; khác nội dung thì `conflict.state`. Ví dụ: xác nhận r5 (`op` 1), xác nhận r7 (`op` 2), gửi lại `op` 1 → trả `op` 1, r7 vẫn hiện hành. Thu hồi lần hai trả `conflict.state` như lõi.
- Lỗi khác đi nguyên từ lõi. Không phụ thuộc công tắc `lib.pub`: mốc thuộc nền N2, dùng được khi tắt M9.

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Hàm lệnh ở lõi, kiểu TS sinh
- [ ] Ba lệnh ở adapter
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu chạy qua lệnh, đọc lại sau khi mở lại kho.
- [ ] Gửi lại theo ví dụ ở Hợp đồng; gửi lại cùng `op_id` với revision khác: `conflict.state`.
- [ ] Xác nhận `ready`, `published` và thu hồi hai mốc đó: `input.invalid` đúng trường, không ghi.
- [ ] Revision của Doc khác, ngôn ngữ không khớp Doc: lỗi đi nguyên mã và trường của lõi.
- [ ] Tắt `lib.pub`: ba lệnh vẫn chạy.
- [ ] Sao lưu rồi phục hồi qua adapter: hai mốc còn đủ.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sẵn sàng đăng, lần đăng và tổng hợp ([P-B55](P-B55-lenh-tauri-tien-do.md)); chọn tập nhãn hiển thị; xác nhận nhiều Chương một lượt; giao diện.

## Bàn giao
