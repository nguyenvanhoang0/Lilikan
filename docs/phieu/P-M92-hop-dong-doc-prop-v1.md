# P-M92 · Hợp đồng đọc Mệnh đề `prop.v1` và bên cung cấp thật

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm Chuyên sâu ([P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)), mục «Ai biết gì» của hồ sơ, lớp Người biết của Wiki × Timeline (về sau).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1059](https://github.com/nguyenvanhoang0/Lilikan/pull/1059). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Hàng 8C-10, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md). Khuôn [P-M59](P-M59-hop-dong-doc-moc-v1.md); khác P-M59 ở chỗ người làm viết luôn tệp hợp đồng theo phần Hợp đồng dưới đây. Vòng 2 [#1063](https://github.com/nguyenvanhoang0/Lilikan/pull/1063): Số dòng của `m06_prop` tính lại 29/12 trên `main` đã có P-M91. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 3.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1063 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) #1039, [P-M64](P-M64-loc-menh-de-theo-chuong-dang-chua-canh.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md), [P-M59](P-M59-hop-dong-doc-moc-v1.md) đã gộp); **Mở khóa** [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md) (phần Mệnh đề)

## Mục lục đọc

**11 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M92`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–40 | 1–40 | 559 |
| 2 | `crates/lilikan-core/src/contracts/facts.rs` | dòng 1–120 | 1–120 | 544 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 1–120 | 1–120 | 320 |
| 4 | `docs/phieu/P-M59-hop-dong-doc-moc-v1.md` | dòng 30–75 | 30–75 | 660 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 1–135 | 1–135 | 486 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 20–75 | 20–75 | 232 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 56–138 | 56–138 | 396 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 138–228 | 138–228 | 345 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 371–384 | 371–384 | 66 |
| 10 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 1–86 | 1–86 | 340 |
| 11 | `crates/lilikan-core/src/modules/m06_prop/validation.rs` | dòng 17–40 | 17–40 | 78 |

## Mục tiêu

Mô-đun khác hỏi được: «Mùa gió chướng» có mệnh đề nào nhắc lá thư và có Hạnh tham gia, câu hỏi và đáp án cuối là gì, cuối truyện ai còn tin sai. Tìm «la thu» (không dấu) ra «Ai đang giữ lá thư cha Hạnh để lại?».

## Phạm vi sửa

`docs/phat-trien/hop-dong/doc/prop.v1.toml`, schema và bản giả của nó, `kiem_hop_dong.py` (phiếu cho phép); `crates/lilikan-core/src/contracts/` (`prop.rs` mới, `mod.rs`, `fixture.rs`); `crates/lilikan-core/src/modules/m06_prop/` và bộ thử; một tệp mới ở `crates/lilikan-core/tests/` cho ca trên kho thật có Wiki và Timeline. Không migration, không lệnh Tauri.

## Hợp đồng

- **Mã** `prop`, phiên bản 1, chủ `m06_prop`. Tắt `wiki.prop` hoặc Wiki của Truyện: `contract.provider_off`. Timeline tắt thì vẫn đọc được, chỗ kể trả theo Chương.
- **`propositions_get`** `{ context_id, ids (1–500) }` → `{ propositions, missing }`. Mỗi thẻ: `id`, `question`, `status`, `start_kind` (`chapter`, `scene`, `unplaced`; [P-K03](P-K03-menh-de-bat-dau-o-nen.md) sẽ thêm `before_story`, nên bên đọc phải chịu được mã lạ), `start` (`chapter_id`, `scene_id`), `answers` (phiên bản hiện hành: `answer_id`, `text`, `is_final`, `profile_id`), `participants` (`profile_id`, `role`), `turn_count` (lượt đang bật và không mất cảnh), `lifecycle`. ID hồ sơ trả ID hiện hành sau gộp.
- **`propositions_query`** `{ context_id, text?, profile_id?, status?, from_chapter_id?, to_chapter_id?, after?, limit }`, `limit` 1–500 → `{ hits, next }`. Chỉ mệnh đề đang dùng.
  - `text` khớp câu hỏi hoặc chữ của đáp án hiện hành, so bằng `bo_dau` phiên bản 1 ở cả hai vế rồi tìm chuỗi con; mỗi hit nêu khớp ở đâu và `exact` (khớp cả dấu). Trống sau khi cắt khoảng trắng: `input.invalid`.
  - `profile_id` khớp người tham gia, người trong lượt đang bật, hoặc đáp án lấy từ hồ sơ. ID đã gộp thì đi theo chuyển hướng.
  - Khoảng Chương khớp khi mệnh đề có lượt đang bật ở đơn vị kể trong khoảng. `to` đứng trước `from` theo thứ tự kể thì `input.invalid`; Chương ở Lưu trữ: `notfound.object`; chỉ có một đầu thì khoảng mở về phía kia.
  - Xếp theo giờ tạo rồi ID; `after` là con trỏ của hai khóa đó.
- **`answers_at`** `{ context_id, proposition_id, chapter_id?, scene_id? }` → mỗi người một dòng: `profile_id` (trống là Độc giả), `label`, `held`, `answer_id`, `negated`. Dùng `ClosingMap` và `board` của P-M91, không viết lại phần cắt lượt. **Không gọi thẳng `board_at`:** hàm đó cố ý bỏ qua chỗ đóng của chính mệnh đề, nên mệnh đề đã đóng sẽ tính nhầm lượt sau chỗ đóng. Tách một hàm trong `closings.rs` lấy vị trí sớm hơn giữa chỗ hỏi và chỗ đóng; `board_at` giữ nguyên cho gợi ý đóng.
  - `label` là một trong mười mã, theo Bất biến 11 của P-M67: `unknown`, `doubt_right`, `doubt_wrong`, `doubt_undetermined`, `undetermined`, `right_for_wrong_reason`, `partial`, `known`, `hard_wrong`, `wrong`. Khai ở `prop.v1.toml`; không vào `danh_muc_ma.toml` vì đây là kết quả tính, không lưu. Người chưa biết có câu hỏi thì **không có dòng**; ghi rõ câu này ở hợp đồng.
  - `held`: `none`, `answer`, `truth` (người chứng kiến giữ sự thật, không giữ một đáp án). `answer_id`, `negated` chỉ có khi `held` là `answer`.
  - Chỗ kể: trống thì cuối truyện; chỉ có Chương thì tính tới **hết** Chương; có cảnh thì tới hết cảnh; đưa cả hai thì cảnh phải thuộc Chương. Chỗ không có vị trí hoặc trước điểm bắt đầu: `input.invalid`, nêu `chapter_id` hoặc `scene_id`. Timeline tắt mà đưa `scene_id`: `module.off`, `detail = "tl.lin"`, như P-M91. Mệnh đề đã đóng: lấy chỗ sớm hơn giữa chỗ hỏi và chỗ đóng. Chưa có lượt nào thì vẫn trả người tham gia và Độc giả, «chưa rõ».
- Bên cung cấp chạy trong giao dịch của bên gọi, đọc theo lô, không gọi `read_one` từng ID. `wiki.v1` chỉ dùng `resolve` cho `profile_id` bên gọi đưa vào; ID đã lưu luôn là ID hiện hành (P-M65).
- **Bản giả:** Python tính lại `propositions_get`, `propositions_query`; `answers_at` chỉ xét schema, kết quả do bộ thử Rust so với bên thật. Khai `prop` ở `tien_to` và `THAM_CHIEU` của `kiem_hop_dong.py`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 1.000 mệnh đề, mỗi mệnh đề 200 lượt.
- Ngoài miền: giới hạn tiết lộ (chưa có M7 bước 2); mệnh đề ở ngữ cảnh nhánh; xếp theo độ khớp.

## Tiến độ

- [x] Tệp hợp đồng, schema, bản giả; bộ kiểm hợp đồng đạt
- [x] Ca đỏ ở bên cung cấp
- [x] Bên cung cấp thật
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] `start_kind` của mệnh đề có cảnh bắt đầu chưa thuộc Chương nào là `unplaced`.
- [x] Mệnh đề đóng ở 22.4 có lượt ở 23.1: hỏi ở 22.3, ở 25.1 và ở cuối truyện; rồi Lưu trữ Chương chứa chỗ đóng. Hỏi chỉ bằng cảnh; Timeline tắt có `scene_id`.
- [x] Ca ở Mục tiêu trên kho thật có Wiki, Timeline.
- [x] Tìm có dấu, không dấu; khớp câu hỏi, khớp đáp án; đáp án có phiên bản cũ chứa chữ đó mà bản hiện hành không: không khớp.
- [x] Hồ sơ đã gộp ở người tham gia, người trong lượt, đáp án; hỏi bằng ID cũ và ID mới cho cùng kết quả, không trùng hit.
- [x] Mệnh đề ở Lưu trữ: `propositions_get` trả, `propositions_query` không. ID lạ vào `missing`.
- [x] Lượt ẩn, lượt mất cảnh không làm khớp. Khoảng Chương qua hai Quyển; Timeline tắt.
- [x] `answers_at` ở 20.3 khi có lượt ngụ ý ở đó và lượt gốc phía sau; khi chưa có lượt; theo cả Chương; người chứng kiến.
- [x] Phân trang 1.000 mệnh đề, `limit` 24: không sót, không trùng; số câu SQL một trang không tăng theo số mệnh đề; ghi thời gian một trang ở cỡ của Miền hỗ trợ.
- [x] Tắt `wiki.prop`: `contract.provider_off` ở cả ba phương thức.
- [x] Bản giả và bên thật đạt cùng một bộ ca hợp đồng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1122 đã duyệt Đạt.

## Không làm

Nối vào Tìm kiếm (`n5_search`); lớp «Ai biết gì» ở hồ sơ; ai biết theo mốc của M7.

## Bàn giao

- **Đã đọc** 11/11 mục phiếu, 12/12 mục bước, Rust 1/1. Đọc thêm: báo cáo mô phỏng hai vòng; `answers.rs`, `answers/load.rs`, `closings.rs`, `places.rs` (phần tính bảng mà `answers_at` dùng); `m02_wiki/wiki_reader.rs` (khuôn con trỏ, tìm bỏ dấu); `turns.rs` 125–215 (ca kho thật bị từ chối chỗ).
- **Đã xong**: `prop.v1` (TOML, schema, bản giả, truy vấn Python), kiểu và trait ở `contracts/prop.rs`, `PropositionReader` ở `m06_prop/reader.rs`, hàm lấy chỗ sớm hơn `board_until` ở `closings.rs`. `board_at` giữ nguyên.
- **Hình dạng tự chọn**, phiếu chưa nói: mỗi hit là `id`, `question`, `matches`; mỗi chỗ khớp có `field`, `answer_id`, `text`, `exact`. `next` là chuỗi JSON `[giờ tạo, ID]`.
- **Bộ thử**: 15 ca trong mô-đun, 4 ca kho thật (`tests/propositions_contract.rs`), 3 ca bản giả, 6 phép kiểm Python. Mọi hàm đều mới nên thay cho ca đỏ trên mã cũ, tôi sửa sai mã 36 chỗ có chủ ý: 35 chỗ có ca đúng ô đó đỏ. Chỗ còn lại là nhánh `Unaware`, không tới được vì bảng đã cắt chỉ có người đã xuất hiện; giữ để `match` đủ nhánh.
- **Đo** (debug, Linux, Wiki và Timeline giả; 1.000 mệnh đề, mỗi mệnh đề 200 lượt): một trang 24 theo chữ và khoảng Chương khoảng 130 ms, chỉ theo chữ 80 ms, theo hồ sơ 2,4 ms, đọc 500 thẻ 31 ms. Số câu SQL của 30 và 1.000 mệnh đề bằng nhau. Chạy lại: `cargo test -p lilikan-core --lib measure_the_supported -- --ignored --nocapture`. Chưa đo `answers_at` ở cỡ này.
- **Kiểm**: fmt, clippy, bộ kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt. `cargo test` trên Linux: Tauri và mọi bộ thử tích hợp đạt; lõi chỉ đỏ 3 ca `n5_search::rebuild_faults` về tệp chỉ đọc vì máy chạy bằng root, chạy lại bằng người dùng thường thì đạt. Chưa chạy trên Windows.
- **Còn mở**: Không có. Phiếu kế: P-T07 (phần Mệnh đề).
- **Tiêu hao**: 1 phiên; không đo được % hạn mức.
- **Câu hỏi cho TL**
  1. Mệnh đề `unplaced` trả `start.chapter_id` là Chương đã lưu, giống bộ lọc Chương của P-M64. Có muốn để trống không?
  2. `wiki.prof` tắt cũng trả `contract.provider_off`, vì M6 cần cả hai công tắc. Đúng ý không?

**Đóng phiếu (TL, 29/12):** PR #1122 đã gộp vào `main` qua PR ghép #1177. TL trả lời: mệnh đề `unplaced` giữ Chương đã lưu; cả hai công tắc tắt đều `contract.provider_off` là đúng ý.
