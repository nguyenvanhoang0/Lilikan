# P-B88 · Lệnh Tauri xác nhận và thu hồi mốc Xong nháp, Đã biên tập

- **Tạo lúc** 2026-12-22 22:52 (UTC+07:00)
- **Ảnh hưởng đến** [P-B55](P-B55-lenh-tauri-tien-do.md) (cùng thêm `progress_id` vào `ConfirmProgress`), màn Tiến độ [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md), phiếu nối lệnh thật P-B49 (dự kiến), `lenh_nen_v0.toml` (ba lệnh `lib_progress_*`, thêm 22/12); nhãn Chương ở [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md).
- **Bản sửa của** Không có. Tách từ câu 2 của mô phỏng P-B55 ([#589](https://github.com/nguyenvanhoang0/Lilikan/pull/589)), chốt trên PR đó 22/12 20:25: 09 M9 cho tác giả xác nhận các mốc này ở màn Tiến độ, nhưng chưa có lệnh nào ghi.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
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

`crates/lilikan-core/src/foundation/n2_library/` (hàm lệnh và kiểu Req, Res; thêm `progress_id: Option<Uuid>` vào `ConfirmProgress`, trống thì sinh ID mới như hiện nay; ngoại lệ làn A, ghi lý do trong PR), `crates/lilikan-core/src/modules/m09_pub/` (hai hàm đặt, thu hồi không đích; ngoại lệ làn D), `src-tauri/src/library.rs`, `main.rs`, kiểu TS sinh lại, bộ thử. `progress_id` cũng nằm trong phạm vi P-B55: bên gộp sau dùng lại, không thêm lần hai. Không SQL ở adapter, không migration, không giao diện.

## Hợp đồng

- **`lib_progress_get`** (query): Req `{ context_id, chapter_id, language_tag }`; Res `{ stages }`, mỗi mục `{ progress_id, stage_code, doc_id, revision_id, confirmed_utc_ms }`, theo `current_progress`. Gồm cả `ready`, `published` nếu có; sắp theo thứ tự `planned`, `writing`, `draft_done`, `edited`, `ready`, `published`.
- **`lib_progress_confirm`** (mutation): Req `{ op_id, context_id, chapter_id, language_tag, stage_code, doc_id?, revision_id? }`; Res `{ progress_id }`. `stage_code` là `planned`, `writing`, `draft_done` hoặc `edited`. **`ready`, `published`** (chốt 23/12, chủ dự án đồng ý 09:08) tùy công tắc `lib.pub` ở phạm vi của Chương: **tắt** thì nhận, không có đích, bắt buộc có revision; **bật** thì trả `input.invalid` (`stage_code`), vì hai mốc đó có đích, đi qua `pub_readiness_confirm` và `pub_record_add`. Bật lại sau đó không xóa mốc đã đặt; mốc không đích không tính vào kho Chương.
- **`lib_progress_revoke`** (mutation): Req `{ op_id, progress_id }`; Res `{}`. Mốc `ready`, `published`: `lib.pub` tắt thì thu hồi được; bật thì `input.invalid` (`progress_id`), không ghi.
- **Dữ liệu đăng đã có thì không đè.** `lib.pub` tắt mà Chương, ngôn ngữ đó đang có mốc `ready` gắn đích còn hiệu lực (với `ready`) hoặc có hàng `pub_records` (với `published`): đặt và thu hồi đều trả `conflict.state`, không ghi, để khỏi mất đích hay lệch với lần đăng.
- **Chỗ đặt mã:** hai mốc này cần đọc bảng của M9 nên hàm đặt và thu hồi không đích nằm ở `m09_pub`, gọi ca dùng của N2 trong cùng giao dịch. Adapter chỉ chọn hàm theo mốc; N2 không đọc bảng của M9.
- **Gửi lại (MHT-06):** `op_id` là `progress_id` của lượt xác nhận. Tra `work_progress` theo ID này **trước** khi gọi `confirm_progress`: cùng ngữ cảnh, Chương, ngôn ngữ, mốc, Doc, revision thì trả ID đó, không ghi, kể cả khi mốc đã bị một lượt sau thu hồi; khác nội dung thì `conflict.state`. Ví dụ: xác nhận r5 (`op` 1), xác nhận r7 (`op` 2), gửi lại `op` 1 → trả `op` 1, r7 vẫn hiện hành. Thu hồi lần hai trả `conflict.state` như lõi; bên gọi gửi lại cùng lượt mà nhận mã này thì đọc `lib_progress_get`, mốc không còn là đã xong.
- Lỗi khác đi nguyên từ lõi. Bốn mốc đầu không phụ thuộc `lib.pub`: chúng thuộc nền N2, dùng được khi tắt M9.

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Hàm lệnh ở lõi, kiểu TS sinh
- [x] Ba lệnh ở adapter
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu chạy qua lệnh, đọc lại sau khi mở lại kho.
- [x] Gửi lại theo ví dụ ở Hợp đồng; gửi lại cùng `op_id` với revision khác: `conflict.state`.
- [x] `lib.pub` bật: xác nhận `ready`, `published` và thu hồi hai mốc đó đều `input.invalid` đúng trường, không ghi.
- [x] `lib.pub` tắt: đặt `ready` ở r7 rồi `published` ở r7, thu hồi `published`; bật lại: `ready` còn, kho Chương của M9 không đếm nó.
- [x] `lib.pub` tắt, có từ trước `ready` gắn đích và một lần đăng: đặt, thu hồi `ready`, `published` đều `conflict.state`, mốc cũ còn nguyên.
- [x] Xác nhận «Xong nháp» r5 rồi r7: `lib_progress_get` chỉ có r7; hai hàng nối nhau bằng cùng một mốc thời gian (đầu vào của [P-M50](P-M50-ky-xong-nhap-theo-lan-dau.md)).
- [x] Revision của Doc khác, ngôn ngữ không khớp Doc: lỗi đi nguyên mã và trường của lõi.
- [x] Tắt `lib.pub`: ba lệnh vẫn chạy.
- [x] Sao lưu rồi phục hồi qua adapter: hai mốc còn đủ.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #629, duyệt Đạt vòng 1, CI 5/5, gộp `2cd3ea7` 23/12)

## Không làm

Sẵn sàng đăng, lần đăng và tổng hợp ([P-B55](P-B55-lenh-tauri-tien-do.md)); chọn tập nhãn hiển thị; xác nhận nhiều Chương một lượt; giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 6/6 mục phiếu, Rust 1/1, TypeScript 1/1. Ngoài mục lục đã đối chiếu SO_HUU, các dòng danh mục, khung Bàn giao và mẫu PR để kiểm phạm vi, hợp đồng và cách nộp. Đọc phần liên quan trong M9 (mod.rs, records.rs, summary.rs, tests.rs) để xác định phạm vi công tắc, đích và cách dựng ca. Dùng mẫu IPC ở tests.rs và tests/translation.rs để kiểm mở lại và phục hồi.
- **Đã xong** Ba lệnh Tauri và kiểu sinh. N2 so yêu cầu với cả hàng đã thu hồi trước khi thay mốc. M9 kiểm công tắc của Quyển hoặc Truyện và dữ liệu đăng trong giao dịch ghi. Khi thu hồi, lõi tra loại mốc theo ID vì yêu cầu không gửi loại.
- **Kiểm** 3 ca lõi và 4 ca IPC đỏ trên mã cũ, xanh sau sửa. Đã kiểm mở lại, sao lưu và phục hồi hai revision. Đạt fmt, Clippy, cargo test với 3 luồng (1.841 đạt, 4 bỏ qua), hai bộ kiểm đặc tả, mọi tools/check_*.py, pnpm check, lint, format:check và bộ thử Node.
- **Còn mở** Xem CI trên [PR #629](https://github.com/nguyenvanhoang0/Lilikan/pull/629). Hai mục Nên sửa của vòng 1 (tách ca có riêng `ready` gắn đích và riêng lần đăng; dời các lệnh lên trên khối thử) để phiếu dọn dẹp.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo trong phiên. 1 phiên.
- **Câu hỏi cho chủ dự án** Đã xong ở #643: TL đồng bộ mô tả lib_progress_confirm và lib_progress_revoke trong lenh_nen_v0.toml theo bình luận PR. Đã áp dụng quyết định 23/12 cho phép hai mốc không đích có revision khi tắt lib.pub và không có dữ liệu đăng tương ứng.
