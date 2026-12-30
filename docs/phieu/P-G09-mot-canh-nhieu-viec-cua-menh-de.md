# P-G09 · Một cảnh ghi được nhiều sự việc của một mệnh đề, và giữ câu đã nói (lõi)

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 3:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0314-menh-de.md), MD-73 (đỏ, TL đã đọc `vacant` ở `turns.rs` xác nhận), MD-79 phần 2. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 8. TL sửa 30/12 theo mô phỏng [#1451](https://github.com/nguyenvanhoang0/Lilikan/pull/1451). TL chốt 30/12 theo mô phỏng vòng 2 [#1467](https://github.com/nguyenvanhoang0/Lilikan/pull/1467).

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1467 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-K16](P-K16-ghi-chu-cua-menh-de.md) đã gộp #1385); **Mở khóa** [P-E41](P-E41-lenh-tauri-menh-de.md)

## Mục lục đọc

**9 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G09`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 119–305 | 119–305 | 666 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 307–525 | 307–525 | 827 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/answers/load.rs` | dòng 60–149 | 60–149 | 331 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 261–286 | 261–286 | 71 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/tests/turns.rs` | dòng 1548–1637 | 1548–1637 | 329 |
| 6 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 990–1003 | 990–1003 | 333 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/turn_types.rs` | dòng 146–189 | 146–189 | 208 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/package/record.rs` | dòng 98–127 | 98–127 | 91 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/tests/turns/before_story.rs` | dòng 167–195 | 167–195 | 132 |

## Mục tiêu

Chương 5 chưa chia cảnh: Lan thấy hung thủ, về nhà nói dối mẹ, em trai cãi lại. Ghi được cả ba việc theo đúng thứ tự, bảng cho thấy Lan «Biết» rồi «Nói dối». Nay lõi chỉ nhận một việc mỗi chỗ: ghi lời nói dối thì app không biết Lan đã thấy, nên báo Lan «Tin sai», ngược với truyện. Chính ví dụ của bản thiết kế A8 (hai việc ở cảnh 22.2) cũng không ghi được.

## Bất biến

1. **Lượt trên màn là một cảnh; trong đó có nhiều sự việc** (A1.2 #66). Mỗi hàng `prop_turns` là một sự việc.
2. Các việc cùng chỗ xếp theo `sort`, rồi theo ID; kết quả không phụ thuộc thứ tự đọc.
3. Dữ liệu đã có giữ nguyên thứ tự và cho đúng bảng câu trả lời như trước.
4. Chữ của câu đã nói giữ nguyên như gõ, không ảnh hưởng bảng, gợi ý đóng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, Chương chưa chia cảnh; rồi cùng ca ở một cảnh | ba việc, đúng thứ tự; Lan «Biết», lời của Lan «Nói dối» |
| 2 | Ví dụ A8: hai việc ở cảnh 22.2 | ghi được, bảng khớp A8 |
| 3 | Đổi thứ tự hai việc trong một cảnh | bảng tính lại; hai lượt đặt cùng `sort` thì vẫn ổn định |
| 4 | Thêm một việc vào cảnh đã có ba việc; dời một việc **tạo từ sớm** sang cảnh có việc tạo sau | đứng cuối cảnh |
| 5 | Một việc đang ẩn ở cùng cảnh | không cản việc khác |
| 6 | Dời, xóa, khôi phục cảnh có ba việc; gắn lại việc mất cảnh vào cảnh đã có việc | cả ba đi theo; gắn được, đứng cuối cảnh |
| 7 | Đóng mệnh đề ở một cảnh có ba việc | cả ba đều tính trước chỗ đóng |
| 8 | Gộp hồ sơ, nhập gói có hai việc cùng cảnh | giữ cả hai (như nay ở phần gói) |
| 9 | Việc có câu «Thằng nhỏ đá bóng làm bể đó bác», sao lưu, phục hồi; gói cũ không có trường | còn nguyên; trống |
| 10 | Gửi lại lượt tạo cùng `op_id`, khác câu | `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (gồm phần gói) và bộ thử; `crates/lilikan-core/tests/` (ba tệp dựng `TurnContent`); `app/src/lib/samples/workspace.json` (trường `quote`); **một** migration mới, số kế tiếp ở `docs/phat-trien/sqlite/workspace/m06_prop/`; `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` (đoạn mở đầu M6 và hàng MD-02); `src-tauri/src/tests/module_hooks.rs` (chỉ thêm trường khi dựng dữ liệu). Không lệnh Tauri.

## Hợp đồng

- Bỏ phép cấm `vacant` ở Chương và cảnh, như [P-K03](P-K03-menh-de-bat-dau-o-nen.md) đã bỏ cho «Nền». Kho không có chỉ mục duy nhất nên không cần dựng lại bảng.
- Cột `quote TEXT NOT NULL DEFAULT ''` ở `prop_turns`, thêm bằng `ALTER TABLE`; trong gói chỉ ghi khi khác rỗng, `codec_version` giữ 1, đúng khuôn của [P-K16](P-K16-ghi-chu-cua-menh-de.md).
- Đổi sang chỗ khác, hay gắn lại, mà không gửi `sort` thì việc đứng **cuối** chỗ mới; giữ nguyên chỗ thì giữ `sort`. Tính bằng số lớn nhất ở chỗ đích cộng một, trừ chính nó, **không** qua `automatic_sort`: hàm đó lọc theo thứ tự tạo, nên việc tạo sớm sẽ chen lên đầu. `create_turn` giữ `automatic_sort` như nay (nay `update_turn` giữ số cũ, nên việc chuyển vào sẽ chen lên đầu cảnh).
- Hàm đặt thứ tự `reorder_turns(vault, context, proposition, place: NarrativePlace, ids) -> Result<(), AppError>`, kiểm `writable` như các hàm ghi khác, không cần `op_id` vì gửi lại cho cùng kết quả: `place` là chỗ **đang lưu** (Nền, hoặc Chương kèm cảnh nếu có), không phụ thuộc Timeline bật hay tắt; `ids` là **mọi** việc ở chỗ đó, gồm việc đang ẩn, theo thứ tự mới. Ghi 1…n trong một giao dịch. Trùng ID: `input.invalid`; lệch với kho: `conflict.state`; chỗ không có việc nào mà gửi rỗng thì được, không ghi gì. Hàng cũ chưa có Chương so bằng `IS`, không bằng `=`.
- **Bốn** ca đổi kỳ vọng theo Bất biến 1: `a_scene_holds_one_turn_per_proposition`, `a_chapter_holds_one_turn_per_proposition`, ca `occupied` của việc mất cảnh, và hai dòng cuối của `several_turns_share_the_place_before_the_story` (`before_story.rs`).
- Ở bảng câu trả lời, lượt ngụ ý từ mệnh đề khác vẫn đứng sau việc trực tiếp cùng cảnh: `sort` chỉ có nghĩa trong một mệnh đề.
- `quote` không chặn, không cắt, như ghi chú của P-K16; đi qua `same_fields` (ca 10). «2.000 chữ» là ký tự.
- #1411 (P-G07) chạm `workspace.json`, `module_hooks.rs`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 200 việc một mệnh đề, 20 việc một cảnh; câu tới 2.000 chữ.
- **Ngoài miền:** gắn câu vào đúng đoạn văn; «đã biết từ trước» (chờ chủ dự án).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 6 đỏ trước khi sửa.
- [x] Bộ thử của P-M41, P-M67, P-M70, P-M91, P-M92 đạt; ngoài bốn ca nêu trên không đổi kỳ vọng nào.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1498 đã duyệt Đạt.
  Lệnh kiểm tại máy đã đạt, chờ CI.

## Không làm

Lệnh ([P-E41](P-E41-lenh-tauri-menh-de.md)), màn ([P-E42](P-E42-noi-man-menh-de.md)).

## Bàn giao

- **Đã đọc:** 9/9, và báo cáo mô phỏng vòng 2. Đọc thêm: `answers.rs` (phép chạy lại bảng), `places.rs`, `package/storage.rs`, PR của P-K16 (khuôn thêm cột).
- **Đã xong:** bỏ `vacant`; migration `0007_cau_da_noi.sql` thêm cột `quote`; trường `quote` ở `TurnContent`, `Turn` và bản ghi gói (chỉ ghi khi khác rỗng, `codec_version` giữ 1); `last_sort` cho việc đổi chỗ hay gắn lại; `reorder_turns`. Đặc tả 09: đoạn mở đầu M6 và MD-02.
- **Điểm nối cho [P-E41](P-E41-lenh-tauri-menh-de.md):** `reorder_turns(vault, ctx, proposition, place, ids)`. `list_turns` để trống `scene` khi Timeline tắt, nên lúc đó bên gọi không dựng được `place` của việc đang lưu ở cảnh từ kết quả này; gửi Chương thì gặp `conflict.state`.
- **Ca đỏ, hai lượt trên mã đã thêm cột và `reorder_turns`:** còn `vacant` thì 18 ca đỏ (ca 1 đến 7 và bốn ca đổi kỳ vọng), vì chỗ đã có việc bị từ chối. Bỏ `vacant` mà giữ cách tính `sort` cũ thì còn 5 ca đỏ (ca 4, vế gắn lại của ca 6), vì việc tạo sớm chen lên đầu. Ca 8 đến 10 không chạy trên mã cũ.
- **Bốn ca đổi kỳ vọng:** hai ca đổi tên thành `a_scene_holds_many_turns_per_proposition`, `a_chapter_holds_many_turns_per_proposition`; `occupied`; hai dòng cuối của `several_turns_share_the_place_before_the_story`. Không đổi kỳ vọng nào khác.
- **Đã chọn:** ở cảnh, `reorder_turns` chỉ so cảnh, không so Chương, như `NarrativePlace::same`: hàng cũ chưa có Chương và việc mới ở cùng cảnh vẫn là một chỗ. Gửi Chương đã cũ kèm đúng cảnh thì vẫn nhận.
- **Kiểm:** fmt, clippy, DDL, hợp đồng, mọi `tools/check_*` đạt. `cargo test` đạt ở lõi và `src-tauri`, trừ ba ca `p_c13_round_*` của N5 đỏ vì máy chạy bằng root, chạy lại bằng tài khoản thường thì xanh. `app/`: check, lint, prettier, 623 ca Node đạt; Playwright để CI (máy không tải được Chromium đúng bản của gói).
- **Ngoài phạm vi, chưa sửa:** `Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md` dòng M6 ghi «mỗi cảnh một lượt», chưa nói một lượt có nhiều sự việc.
- **Còn mở:** lệnh Tauri ([P-E41](P-E41-lenh-tauri-menh-de.md)), màn ([P-E42](P-E42-noi-man-menh-de.md)).
- **Tiêu hao:** một phiên; không đo được phần trăm hạn mức.

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 30/12):** PR #1498 đã gộp vào `main` qua PR ghép #1560. Hai mục Nên sửa của lượt duyệt cuối (thứ tự lượt khi Timeline tắt) chuyển sang P-E41.
