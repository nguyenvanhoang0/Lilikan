# P-M92 · Hợp đồng đọc Mệnh đề `prop.v1` và bên cung cấp thật

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm Chuyên sâu ([P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)), mục «Ai biết gì» của hồ sơ, lớp Người biết của Wiki × Timeline (về sau).
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Hàng 8C-10, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md). Khuôn [P-M59](P-M59-hop-dong-doc-moc-v1.md); khác P-M59 ở chỗ người làm viết luôn tệp hợp đồng theo phần Hợp đồng dưới đây.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M64](P-M64-loc-menh-de-theo-chuong-dang-chua-canh.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md), [P-M59](P-M59-hop-dong-doc-moc-v1.md) đã gộp); **Mở khóa** [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md) (phần Mệnh đề)

## Mục lục đọc

**7 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M92`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–40 | 1–40 | 559 |
| 2 | `crates/lilikan-core/src/contracts/facts.rs` | dòng 1–120 | 1–120 | 544 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 1–120 | 1–120 | 320 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 1–135 | 1–135 | 486 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 20–75 | 20–75 | 232 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 1–100 | 1–100 | 392 |
| 7 | `docs/phieu/P-M59-hop-dong-doc-moc-v1.md` | dòng 30–75 | 30–75 | 660 |

## Mục tiêu

Mô-đun khác hỏi được: «Mùa gió chướng» có mệnh đề nào nhắc lá thư và có Hạnh tham gia, câu hỏi và đáp án cuối là gì, cuối truyện ai còn tin sai. Tìm «la thu» (không dấu) ra «Ai đang giữ lá thư cha Hạnh để lại?».

## Phạm vi sửa

`docs/phat-trien/hop-dong/doc/prop.v1.toml`, schema và bản giả của nó, chỗ khai trong bộ kiểm hợp đồng (phiếu cho phép); `crates/lilikan-core/src/contracts/` (`prop.rs` mới, `mod.rs`, `fixture.rs`); `crates/lilikan-core/src/modules/m06_prop/` và bộ thử; một tệp mới ở `crates/lilikan-core/tests/` cho ca trên kho thật có Wiki và Timeline. Không migration, không lệnh Tauri.

## Hợp đồng

- **Mã** `prop`, phiên bản 1, chủ `m06_prop`. Tắt `wiki.prop` hoặc Wiki của Truyện: `contract.provider_off`. Timeline tắt thì vẫn đọc được, chỗ kể trả theo Chương.
- **`propositions_get`** `{ context_id, ids (1–500) }` → `{ propositions, missing }`. Mỗi thẻ: `id`, `question`, `status`, `start` (`chapter_id`, `scene_id`), `answers` (phiên bản hiện hành: `answer_id`, `text`, `is_final`, `profile_id`), `participants` (`profile_id`, `role`), `turn_count`, `lifecycle`. ID hồ sơ trả ID hiện hành sau gộp.
- **`propositions_query`** `{ context_id, text?, profile_id?, status?, from_chapter_id?, to_chapter_id?, after?, limit }`, `limit` 1–500 → `{ hits, next }`. Chỉ mệnh đề đang dùng.
  - `text` khớp câu hỏi hoặc chữ của đáp án hiện hành, so bằng `bo_dau` phiên bản 1; mỗi hit nêu khớp ở đâu.
  - `profile_id` khớp người tham gia, người trong lượt đang bật, hoặc đáp án lấy từ hồ sơ. ID đã gộp thì đi theo chuyển hướng.
  - Khoảng Chương khớp khi mệnh đề có lượt đang bật ở đơn vị kể trong khoảng. `to` đứng trước `from` theo thứ tự kể thì `input.invalid`.
  - Xếp theo giờ tạo rồi ID; `after` là con trỏ của hai khóa đó.
- **`answers_at`** `{ context_id, proposition_id, chapter_id?, scene_id? }` → mỗi người một dòng: `profile_id` (trống là Độc giả), nhãn của ô, `answer_id`, `negated`. Trống chỗ kể thì lấy cuối truyện. Dùng thẳng luật của P-M67.
- Bên cung cấp chạy trong giao dịch của bên gọi, đọc theo lô. Hồ sơ đọc qua `wiki.v1`.
- **Với [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md):** `answers_at` theo điểm đóng ngay khi phiếu đó vào `main`; phiếu nào gộp sau thì thêm ca thử.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 1.000 mệnh đề, mỗi mệnh đề 200 lượt.
- Ngoài miền: giới hạn tiết lộ (chưa có M7 bước 2); mệnh đề ở ngữ cảnh nhánh; xếp theo độ khớp.

## Tiến độ

- [ ] Tệp hợp đồng, schema, bản giả; bộ kiểm hợp đồng đạt
- [ ] Ca đỏ ở bên cung cấp
- [ ] Bên cung cấp thật
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu trên kho thật có Wiki, Timeline.
- [ ] Tìm có dấu, không dấu; khớp câu hỏi, khớp đáp án; đáp án có phiên bản cũ chứa chữ đó mà bản hiện hành không: không khớp.
- [ ] Hồ sơ đã gộp ở người tham gia, người trong lượt, đáp án; hỏi bằng ID cũ và ID mới cho cùng kết quả, không trùng hit.
- [ ] Mệnh đề ở Lưu trữ: `propositions_get` trả, `propositions_query` không. ID lạ vào `missing`.
- [ ] Lượt ẩn, lượt mất cảnh không làm khớp. Khoảng Chương qua hai Quyển; Timeline tắt.
- [ ] Phân trang 1.000 mệnh đề, `limit` 24: không sót, không trùng; số câu SQL một trang không tăng theo số mệnh đề.
- [ ] Tắt `wiki.prop`: `contract.provider_off` ở cả ba phương thức.
- [ ] Bản giả và bên thật đạt cùng một bộ ca hợp đồng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối vào Tìm kiếm (`n5_search`); lớp «Ai biết gì» ở hồ sơ; ai biết theo mốc của M7.

## Bàn giao

Điền trước khi mở PR.
