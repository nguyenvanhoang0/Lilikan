# P-M68 · Quan hệ có hiệu lực tại mốc: ai sở hữu, ai đang giữ

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** `m07_moc`; lớp Quan hệ của màn Wiki × Timeline (A5), hồ sơ tại Chương N (9-7).
- **Bản sửa của** Không có. Hàng 9-5 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 24/12 21:31. Phân vai hai bảng theo Q2 (20/12): `rel_spans` là khoảng tồn tại, `moc_relation_states` là giá trị đổi theo mốc trong khoảng đó. Sửa 25/12 (TL) theo mô phỏng #799, chủ dự án đồng ý 08:26: mã lý do của biên thời gian thế giới, đếm cả hai đầu ở loại không hướng, kết quả từng Chương của ca 5, chỗ đặt bộ thử.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #799 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M47](P-M47-trang-thai-theo-moc.md) đã gộp #552, [P-M56](P-M56-hop-dong-doc-rel-v1.md) đã gộp #722); **Mở khóa** 9-7 (Kế hoạch đợt 4)

## Mục lục đọc

**8 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M68`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 25–313 | 25–313 | 900 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 135–242 | 135–242 | 338 |
| 3 | `crates/lilikan-core/src/contracts/rel.rs` | dòng 9–142 | 9–142 | 498 |
| 4 | `docs/phat-trien/hop-dong/doc/rel.v1.toml` | dòng 1–24 | 1–24 | 276 |
| 5 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 89–150 | 89–150 | 358 |
| 6 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 30–40 | 30–40 | 796 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 15–68 | 15–68 | 179 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 84–108 | 84–108 | 93 |


## Mục tiêu

Lá thư gấp tư: Cha Hạnh **sở hữu** suốt truyện. **Đang giữ** là Cha Hạnh từ Chương 1 đến hết Chương 8, Ông Sáu từ Chương 9 đến hết Chương 13, Hạnh từ Chương 14. Trong lúc Ông Sáu giữ, tác giả ghi thêm: «cất trong áo» từ Chương 9, «giấu dưới ván đò» từ Chương 12.

Tra lá thư ở Chương 12: chủ sở hữu Cha Hạnh, người đang giữ Ông Sáu, «giấu dưới ván đò». Ở Chương 8 người đang giữ là Cha Hạnh. Dời Chương 12 lên trước Chương 9: không phải ghi lại gì, lần tra sau tự theo thứ tự mới.

## Bất biến

Dùng lại thuật ngữ đơn vị, mốc tra và ba pha của P-M47.

1. **Khoảng tồn tại đọc từ `rel.v1`, đổi về nửa mở.** Biên cuối theo Chương, cảnh của M3 là **hết** Chương, cảnh đó, nên đổi thành ngay sau đơn vị cuối của Chương, hoặc ngay sau cảnh đó. Ví dụ Chương 8 có hai cảnh ở chỉ số 9 và 10 thì khoảng hết ở Chương 8 phủ tới 10. Biên đầu là đơn vị đầu tiên. Quan hệ không có khoảng thì phủ suốt Truyện.
2. **Nhiều khoảng thì lấy hợp.** Có một khoảng phủ chắc chắn là có hiệu lực; không có nhưng có khoảng có thể phủ là chưa xác định; còn lại là không có hiệu lực, không trả về.
3. **Biên không so được thì nói chưa xác định.** Biên `unknown`, biên trỏ Chương hay cảnh không còn trong mạch, và biên `world` (chờ Lịch) đều theo cách P-M47 xử lý biên không xếp được. Lý do phân biệt ba trường hợp: `uncertain_boundary`, `boundary_missing`, và `world_time` (chỉ dùng ở `relations_at`, không vào `moc.v1`).
4. **Giá trị theo mốc chỉ có nghĩa trong khoảng tồn tại.** Ngoài khoảng thì không trả giá trị, hàng vẫn giữ. Trong khoảng, luật phủ, ưu tiên và bốn kết quả giống dữ kiện của hồ sơ (P-M47 Bất biến 1–5). Dùng chung mã với dữ kiện, không viết luật thứ hai.
5. **Quá số lượng thì Cần đối chiếu.** Loại có `max_count`: có `max_side` thì đếm ở đầu đó, không có (như «vợ chồng») thì đếm ở **cả hai** đầu, như M3 lúc ghi. Tại mốc tra, ở đầu bị giới hạn có nhiều quan hệ cùng loại phủ chắc chắn hơn `max_count` thì mọi quan hệ đó mang cờ `conflicting`. Tra từ phía người giữ cũng thấy cờ này. Không tự chọn thay tác giả.
6. **Ghi giá trị** dùng hai cách của P-M47: ghi từ mốc này và ghi khoảng. Mốc đầu **chắc chắn** nằm ngoài khoảng tồn tại: `input.invalid` (`start`). Quan hệ Lưu trữ, có một đầu đang Lưu trữ, hoặc không có trong ngữ cảnh: `notfound.object`, để không ghi thứ đọc lại không thấy.
7. **M7 không ghi bảng của M3.** Đổi người giữ là sửa khoảng của quan hệ, việc của M3.
8. **Công tắc.** `wiki.time` tắt: `module.off` (`wiki.time`). `rel.v1` hay `timeline.v1` trả `contract.provider_off`: `module.off` kèm khóa đang tắt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, tra ở Chương 8, 9, 12, 13, 14; mở lại kho | như Mục tiêu; Chương 13 vẫn Ông Sáu |
| 2 | Ca 1, pha `before` ở Chương 9 và `after` ở Chương 13 | Cha Hạnh; Hạnh |
| 3 | Chương 8 chia hai cảnh, tra ở cảnh thứ hai | vẫn Cha Hạnh |
| 4 | Biên cuối theo cảnh 8.1, tra ở 8.1 và 8.2 | có hiệu lực; không |
| 5 | Dời Chương 12 lên trước Chương 9 | không hàng nào bị ghi. Tra ở 8: Cha Hạnh. Ở 12: **không ai giữ**, vì khoảng của Ông Sáu bắt đầu từ 9. Ở 9, 10, 11, 13: Ông Sáu, «giấu dưới ván đò». Ở 14: Hạnh. «Cất trong áo» có đầu đứng sau cuối nên không phủ mốc nào |
| 6 | Bà ngoại cũng «đang giữ» từ cảnh 12.1 tới hết cảnh 12.2 | tra ở 12.1: Ông Sáu và Bà ngoại, cả hai `conflicting`; tra từ hồ sơ Bà ngoại cũng có cờ |
| 7 | Quan hệ có hai khoảng, Chương 1–3 và 7–9 | có hiệu lực ở 2 và 8, không ở 5 |
| 8 | Khoảng cuối `unknown`; Chương biên đang Lưu trữ; biên `world` | chưa xác định, ba lý do khác nhau |
| 9 | Quan hệ không có khoảng, loại không hướng («kết nghĩa») | có hiệu lực ở mọi mốc, từ cả hai hồ sơ |
| 10 | Ghi «giấu dưới ván đò» từ Chương 5 cho quan hệ của Ông Sáu | `input.invalid` (`start`), không ghi |
| 11 | Ghi giá trị khi khoảng tồn tại có biên `unknown` | ghi được |
| 12 | Hai giá trị khác nhau cùng phủ (ghi khoảng) | Cần đối chiếu ở giá trị, quan hệ vẫn có hiệu lực |
| 13 | Rút ngắn khoảng tồn tại sau khi đã ghi giá trị | ngoài khoảng không trả giá trị; nới lại thì có như cũ |
| 14 | Quan hệ Lưu trữ | không trả về; ghi: `notfound.object` |
| 15 | Hồ sơ đã gộp | tra bằng ID cũ ra như ID mới |
| 16 | `wiki.time`, `wiki.rel`, `tl.lin` lần lượt tắt | `module.off` kèm đúng khóa |
| 17 | Hai quan hệ «vợ chồng» của Sơn chồng nhau sau khi dời Chương | cả hai `conflicting`, tra từ hồ sơ nào cũng thấy |
| 18 | Ghi từ Chương 9, rồi ghi từ Chương 11; ghi lại từ đúng Chương 9 | khoảng đầu bị cắt ở 11; giá trị ở Chương 9 đổi tại chỗ, không thêm hàng |
| 19 | Hồ sơ không có trong Truyện | danh sách trống, như `rel.v1` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` và bộ thử của nó; `crates/lilikan-core/tests/relations_at.rs` (mới), nơi các ca dùng M3 thật. Bảng `moc_relation_states` đã có, không migration. Không sửa M3, không đổi hợp đồng `rel.v1`, `moc.v1`, không lệnh Tauri.

## Hợp đồng

- `relations_at(tx, timeline, rel, context, profile, unit, phase, type_id: Option) -> Vec<RelationAt>`; `RelationAt { relation_id, type_id, type_code, label, direction, other_id, status, conflicting, value, state_ids }`. `status` là có hiệu lực hoặc chưa xác định kèm lý do; `value` là kết quả bốn dạng như `StateAt`, vẫn trả khi `status` là chưa xác định. Xếp như `relations_of`.
- Hai hàm ghi theo khuôn dữ kiện, nhận thêm cổng `rel` và `timeline`: `record_relation_from(…, relation_id, unit, value, now)` và `record_relation_span(…, relation_id, start, end, value, now)`.
- Bên cung cấp `rel.v1` nhận qua `crate::contracts`; bộ thử trong `m07_facts` dùng bản giả (RG-01), bản thật của M3 ở `crates/lilikan-core/tests/`.
- Đếm số lượng ở Bất biến 5 gọi `relations_of` của hồ sơ ở đầu bị giới hạn, mỗi hồ sơ một lần trong một lượt tra.
- `value` là JSON như dữ kiện; `null` là tác giả chưa quyết. `line_id`, `evidence_id` để trống.
- Kiểu mới không derive `TS`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; mỗi hồ sơ tới 500 quan hệ.
- **Ngoài miền:** biên theo thời gian thế giới và sự kiện (9-4); nhiều dòng thế giới; ai biết quan hệ (WIKI-09).
- [P-M63](P-M63-giu-ban-ghi-da-go.md) sửa cùng `storage.rs`; phiếu nào có PR mở trước thì phiếu kia đợi gộp rồi lấy `main`.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Đọc khoảng tồn tại, giá trị, cờ quá số lượng
- [x] Ghi giá trị, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười chín ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Các ca của P-M47, P-M58 vẫn đạt, không sửa kỳ vọng.
- [x] `tools/check_boundaries.py` đạt.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #861, duyệt Đạt; TL gỡ xung đột với P-M63, CI xanh, gộp `5c3f91e` 25/12)

## Không làm

Gỡ giá trị đã ghi (để sau [P-M63](P-M63-giu-ban-ghi-da-go.md), cùng cách đánh dấu); lệnh chuyển người giữ trong một bước; codec (9-6); lệnh Tauri và giao diện (9-7).

## Bàn giao

- **Đã đọc 8/8 mục phiếu**, bước tiep-tuc 5/5, ma-rust 1/1, báo cáo mô phỏng #799. Ngoài mục lục: `reader.rs`, `merge.rs`, `history.rs` của M7 (chung kiểu `Fact`, `View`); `direct/reader.rs`, `direct/graph.rs`, `direct.rs` của M3 (lỗi khi tắt, cách đếm); `states.rs`, `profile_merge.rs` (khuôn bộ thử).
- **Đã xong** — `relations.rs` mới: `relations_at`, `record_relation_from`, `record_relation_span`. Luật ghi của dữ kiện tách thành `Chain` ở `storage.rs`, dữ kiện và giá trị của quan hệ cùng gọi, chỉ khác bảng. Luật phủ vẫn là `coverage_at`, thêm lý do `world_time`; `moc.v1` không đổi.
- **Kiểm** — 19 ca đỏ trên hàm rỗng, nay đạt, cùng ba ca kề bên: giá trị và biên sai, giới hạn ở đầu nguồn, mỗi hồ sơ hỏi `rel.v1` một lần. Bộ thử dùng M2, M3, M4 thật ở `tests/relations_at.rs`; riêng cảnh của Chương 8, 12 do bộ thử chia. Ca cũ của M7 không sửa kỳ vọng. Kết quả bộ đầy đủ ở thân PR.
- **Đo** — hồ sơ giữ 500 vật, phải hỏi thêm 500 hồ sơ: 0,59 giây bản debug Linux, 14 Chương.
- **Còn mở** — `now` của hai hàm ghi chưa dùng vì `moc_relation_states` không có cột giờ tạo. `storage.rs` đổi số dòng, nên Mục lục đọc của [P-M63](P-M63-giu-ban-ghi-da-go.md) cần tính lại sau khi gộp; P-M63 lấy `main` rồi mới sửa tệp này.
- **Tiêu hao** — hai phiên (phiên đầu chỉ nhận phiếu). Hạn mức và ngữ cảnh cao nhất không có số đo.
- **Câu hỏi cho chủ dự án** — Loại quan hệ đang Lưu trữ không có trong `types_list`, nên quan hệ thuộc loại đó không có cờ quá số lượng. Đã giữ như vậy vì phiếu không cho đổi `rel.v1`. Có cần cờ cho trường hợp này không?
