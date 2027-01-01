# P-M47 · Dữ kiện theo mốc: ghi và tra trạng thái của hồ sơ theo Chương và cảnh

- **Tạo lúc** 2026-12-21 17:05 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu M7 sau (9-3 lịch sử và dời mốc, 9-4 mốc thế giới, 9-5 quan hệ theo mốc, 9-6 codec `m07_moc`, 9-8 `moc.v1`), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md) §1, §3 hàng 9-2.
- **Bản sửa của** Không có. Phiếu 9-2 của Kế hoạch đợt 4, viết 21/12 theo lệnh chủ dự án 16:37. Biên theo neo tách sang phiếu sau (xem Không làm) vì `timeline.v1` chưa cho vị trí bắt đầu của cảnh trong Chương để so neo với cảnh.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-M43](P-M43-ddl-du-kien-theo-moc-bo-sung.md) migration `m07_moc/0002` đã gộp 21/12 #498; [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) đã gộp); **Mở khóa** 9-3, 9-4, 9-5, 9-6, 9-8 (Kế hoạch đợt 4), mẫu Dữ kiện của [P-D07](P-D07-du-lieu-mau-dot-4.md)

## Mục lục đọc

**7 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M47`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 2. Bản ghi theo mốc | 1031–1053 | 697 |
| 2 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | 3 · Góc nhìn: sự thật khác điều người ta biết | 62–83 | 486 |
| 3 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | 6 · Thao tác và quy tắc | 111–137 | 352 |
| 4 | `docs/phat-trien/sqlite/workspace/m07_moc/0001_khoi_tao.sql` | dòng 1–42 | 1–42 | 284 |
| 5 | `docs/phieu/P-M43-ddl-du-kien-theo-moc-bo-sung.md` | Bất biến | 25–32 | 225 |
| 6 | `docs/phat-trien/hop-dong/doc/timeline.v1.toml` | dòng 1–16 | 1–16 | 137 |
| 7 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 55–70 | 55–70 | 87 |

## Mục tiêu

Tác giả (qua ca dùng lõi) ghi được trạng thái của một hồ sơ theo mốc kể và tra được giá trị tại một mốc. Ví dụ: «Nghề của cha Hạnh = chài lưới» từ Chương 1, ghi «= buôn ghe» từ cảnh 2.2 thì bản ghi cũ tự kết thúc ở cảnh 2.2; tra trong cảnh 2.1 ra «chài lưới», trong cảnh 2.2 ra «buôn ghe». Tra phân biệt bốn kết quả của A5: có giá trị, **Chưa xác định**, **Cần đối chiếu**, và ô trống (chưa có bản ghi). Đổi thứ tự Chương hay cảnh làm khoảng đi theo mà không ghi lại hàng nào.

## Bất biến

Thuật ngữ: **đơn vị** là phần tử của `timeline.v1.narrative_units` trong ngữ cảnh (cảnh, hoặc Chương chưa chia cảnh), chỉ số `index` từ 1. **Mốc tra** là một đơn vị kèm pha `before`, `during` hoặc `after`. Ví dụ dùng dãy: Ch.1 (1), cảnh 2.1 (2), cảnh 2.2 (3), Ch.3 (4), Ch.4 (5), Ch.5 (6).

1. **Biên quy về chỉ số lúc đọc, khoảng nửa mở `[đầu, cuối)`** (đúng chú thích đầu DDL `m07_moc`). Biên `chapter` C → chỉ số đơn vị đầu tiên của C; biên `scene` S → chỉ số của S; `ongoing` ở cuối → ∞. Biên cuối là chỗ trạng thái **mới** bắt đầu: trạng thái kết thúc ở Ch.4 phủ chỉ số 1–4, không phủ 5. (Khác `rel_spans` của M3, nơi biên cuối theo Chương là hết Chương đó: M7 ghi biến chuyển, trạng thái sau bắt đầu ở đâu thì trạng thái trước hết ở đó.) Không lưu chỉ số; dời cảnh hay Chương làm khoảng đổi theo mà không ghi hàng.
2. **Biên không xếp được.** Chương hay cảnh không có trong `narrative_units` (đã xóa, Lưu trữ, cảnh chưa có bản văn nên `chapter_id` trống) làm biên đó **không xếp được**. Mọi mốc mà bản ghi có thể phủ tùy theo biên ấy cho kết quả Chưa xác định, lý do `boundary_missing`. Bản ghi giữ nguyên, không mở việc (việc Cần gắn lại thuộc 9-3). Riêng Chương, cảnh đang ở **Lưu trữ** mà còn giữ chỗ thì xếp được: biên tính từ đơn vị kể kế tiếp còn lại, và bản ghi có **đầu** như vậy mang dấu «không chắc» ở mọi chỗ nó phủ. Không còn đơn vị nào sau đó thì bản ghi bắt đầu ở đó không phủ đâu cả. Ví dụ «gãy tay» từ Ch.3, cất Ch.3: từ Ch.4 là «gãy tay», không chắc (sửa 1/1, [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md)).
3. **Biên `unknown`.** Đầu `unknown`, cuối E: chỉ số < E là Chưa xác định (`uncertain_boundary`), ≥ E là không phủ. Cuối `unknown`, đầu S: chỉ số S có giá trị, chỉ số > S là Chưa xác định. Ví dụ đầu `unknown`, cuối Ch.3 (4): tra cảnh 2.1 → Chưa xác định; tra Ch.4 → không phủ.
4. **Giá trị `null` là «tác giả chưa quyết»** (A5 §3, «Nghề của cha sau đêm ấy»): bản ghi có `value = null` (JSON) phủ mốc cho kết quả Chưa xác định, lý do `author_undecided`.
5. **Tra tại mốc.** Pha đổi chỉ số đem tra: `before` → index − 1, `during` → index, `after` → index + 1 (index + 1 vượt đơn vị cuối thì chỉ bản ghi `ongoing` hoặc cuối `unknown` còn phủ). Gom các bản ghi của cùng (hồ sơ, thuộc tính) phủ chỉ số đó, rồi chọn theo thứ tự ưu tiên: **Cần đối chiếu** nếu có từ hai giá trị khác `null` khác nhau phủ chắc chắn; nếu không, **Chưa xác định** nếu có bản ghi phủ không chắc chắn hay giá trị `null`, hoặc giá trị không chắc chắn khác giá trị chắc chắn; nếu không, **có giá trị** (các bản ghi chắc chắn cùng giá trị gộp làm một); không bản ghi nào → **ô trống**. Kết quả luôn kèm `fact_id` của mọi bản ghi đã xét để giao diện hiện căn cứ. So giá trị theo JSON đã chuẩn hóa (`serde_json::Value` bằng nhau).
6. **Đơn trị ở v0.** Mỗi (hồ sơ, thuộc tính) có một giá trị tại một mốc; hai giá trị cùng đúng (sở hữu chung, người đang giữ nhiều) thuộc quan hệ theo mốc (9-5). Ví dụ: «Người đang giữ = Ông Sáu» `[Ch.3, Ch.5)` và «= Bà ngoại» `[cảnh 2.2, ongoing)` → tra Ch.4 ra Cần đối chiếu với hai `fact_id` (A5 §7 ca «Giá trị loại trừ chồng mốc»).
7. **Ghi từ mốc này** (`record_from`, A5 §6): ghi giá trị V từ đơn vị M, không truyền biên cuối. Trong một giao dịch: bản ghi của cùng (hồ sơ, thuộc tính) có đầu chắc chắn trước M và đang phủ M thì đổi biên cuối thành M (chế độ theo đơn vị M); bản ghi có đầu hay cuối `unknown` mà có thể phủ M thì hết ở đầu chắc chắn kế tiếp sau đầu của nó, muộn nhất là M, đầu `unknown` giữ nguyên; đầu `unknown` mà hết ở đó thì không còn phủ đơn vị nào thì hết ở M (sửa 1/1, [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md)); bản ghi mới có cuối là đầu chắc chắn kế tiếp sau M của cùng (hồ sơ, thuộc tính), không có thì `ongoing`. Đã có bản ghi đầu đúng M thì chỉ đổi `value` của bản ghi đó, không thêm hàng. Ví dụ ở Mục tiêu: «chài lưới» `[Ch.1, ongoing)` → ghi «buôn ghe» từ cảnh 2.2 → «chài lưới» `[Ch.1, cảnh 2.2)`, «buôn ghe» `[cảnh 2.2, ongoing)`.
8. **Ghi khoảng** (`record_span`): tác giả chọn cả hai biên; không tách bản ghi khác. Khoảng chồng giá trị khác thì tra ra Cần đối chiếu theo Bất biến 5 (đây là cách tác giả ghi hai căn cứ mâu thuẫn). Biên cuối chắc chắn trước hoặc bằng biên đầu chắc chắn → `input.invalid`, `reason_key = "end_not_after_start"`.
9. **Hồ sơ.** Kiểm phạm vi qua `objects` của N1 rồi `wiki.v1.profile_get` như P-M40 Bất biến 5 (hồ sơ của Truyện của ngữ cảnh, `presence = 'present'`, không Lưu trữ khi ghi mới); lưu ID hiện hành sau `resolve`. Tra theo ID đã gộp cũng `resolve` trước. `attribute_code` theo mẫu `^[a-z][a-z0-9_.]{0,63}$`; v0 không đối chiếu với `wiki_attribute_defs`; mọi trường đều ghi theo mốc được, không xét `time_varying` (sửa 31/12, [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md)).
10. **Chế độ biên ở phiếu này:** `chapter`, `scene`, `unknown`, `ongoing` (chỉ cuối). `anchor`, `world`, `event` bị từ chối `input.invalid`, `reason_key = "mode_not_supported"`. `basis_code` chỉ `author`; `line_id` trống (dòng chính).
11. **Bật tắt.** Tính năng `wiki.time` tắt ở Truyện → `module.off` (`detail = "wiki.time"`), không ghi gì; tra cũng trả `module.off`. `timeline.v1` trả `contract.provider_off` (Timeline tắt) → `module.off` (`detail = "tl.lin"`). Dữ liệu giữ nguyên.

## Bảng ca

Dãy đơn vị như ở Bất biến; hồ sơ «Cha Hạnh», thuộc tính `nghe` trừ khi ghi khác.

| # | Ca | Được |
|---|---|---|
| 1 | `record_from` «chài lưới» từ Ch.1; tra `during` Ch.3 | 1 hàng `[Ch.1, ongoing)`; có giá trị «chài lưới» |
| 2 | Sau ca 1, `record_from` «buôn ghe» từ cảnh 2.2; tra `during` 2.1, `during` 2.2, `before` 2.2, `after` 2.1 | hàng cũ `[Ch.1, cảnh 2.2)`; «chài lưới», «buôn ghe», «chài lưới», «buôn ghe» |
| 3 | Sau ca 2, `record_from` «lái đò» từ Ch.1 (đầu trùng) | đổi giá trị hàng cũ, không thêm hàng; tra 2.1 ra «lái đò» |
| 4 | Sau ca 2, `record_from` `null` từ Ch.4; tra Ch.4, Ch.3 | «buôn ghe» kết thúc ở Ch.4; Ch.4 Chưa xác định (`author_undecided`); Ch.3 «buôn ghe» |
| 5 | Thuộc tính `nguoi_giu`: `record_span` «Ông Sáu» `[Ch.3, Ch.5)`, «Bà ngoại» `[cảnh 2.2, ongoing)`; tra Ch.4, cảnh 2.2, Ch.5 | Cần đối chiếu (hai `fact_id`); «Bà ngoại»; «Bà ngoại» |
| 6 | Hai `record_span` cùng giá trị chồng nhau | có giá trị, kèm hai `fact_id` |
| 7 | Đầu `unknown`, cuối Ch.3; tra 2.1, Ch.3 | Chưa xác định (`uncertain_boundary`); ô trống |
| 8 | Đầu cảnh 2.1, cuối `unknown`; tra 2.1, Ch.4 | có giá trị; Chưa xác định |
| 9 | Biên đầu trỏ cảnh 2.2 rồi cảnh bị xóa; tra Ch.3 | Chưa xác định (`boundary_missing`); hàng giữ nguyên, không có việc mở |
| 10 | Sau ca 2, đổi thứ tự Chương ở N2: Ch.3 lên trước Ch.2 (dãy mới Ch.1, Ch.3, 2.1, 2.2, Ch.4, Ch.5); tra `during` Ch.3 | «chài lưới» (khoảng `[Ch.1, cảnh 2.2)` nay phủ Ch.3); số hàng và nội dung hàng `moc_fact_states` không đổi |
| 11 | Hồ sơ A gộp vào B; tra theo ID A; ghi mới theo ID A | tra ra bản ghi của B; hàng mới lưu ID B |
| 12 | `record_span` cuối = đầu (cùng Ch.3); biên `anchor`; `attribute_code = "Nghề"`; `value` không phải JSON | `end_not_after_start`; `mode_not_supported`; `input.invalid` ở `attribute_code`; `input.invalid` ở `value`; không ghi gì |
| 13 | `wiki.time` tắt; Timeline tắt; hồ sơ không có | `module.off` (`wiki.time`); `module.off` (`tl.lin`); `notfound.object` |
| 14 | `after` ở đơn vị cuối với một bản ghi `ongoing` và một bản ghi `[Ch.1, Ch.5)` | chỉ bản ghi `ongoing` phủ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` (mã mới và bộ thử). Không chạm migration (P-M43 đã thêm), `contracts/`, mô-đun khác, `src-tauri/`, `app/`.

## Hợp đồng

- **Ca dùng lõi** (không có lệnh Tauri), nhận giao dịch và provider qua tham số (`&dyn TimelineProvider<Transaction<'_>>`, provider `wiki.v1`) theo cách mô-đun đầu tiên đọc `wiki.v1` đã gộp (P-M40, TL điền Điểm nối khi chuyển `san_sang`):
  - `record_from(context_id, profile_id, attribute_code, value, start: Bound, now) -> fact_id`
  - `record_span(context_id, profile_id, attribute_code, value, start: Bound, end: Bound, now) -> fact_id`
  - `delete_fact(fact_id)` (xóa hàng; khoảng khác không tự nối dài)
  - `state_at(context_id, profile_id, attribute_code, unit_ref, phase) -> StateAt { status: value | undetermined | conflict | empty, value?, reason?, fact_ids[] }`
  - `Bound` là `chapter(id) | scene(id) | unknown | ongoing`; `unit_ref` là `chapter(id) | scene(id)`.
- Bảng ghi: `moc_fact_states` (đã có, chủ `m07_moc`). Lỗi: `module.off`, `input.invalid` (`reason_key` ở Bất biến 8–10), `notfound.object`. Không thêm mã, sự kiện hay lệnh; không đổi hợp đồng đọc.

## Điểm nối

TL điền khi chuyển `san_sang` (sau khi P-M43 gộp): hàm kiểm tính năng (khuôn `m09_pub/mod.rs`), cách nhận provider `timeline.v1` và `wiki.v1` theo phiếu mô-đun đã gộp, kiểm phạm vi hồ sơ qua `objects` (khuôn `m02_wiki/mod.rs`).

## Dữ liệu

Không có migration. Bộ thử dựng Truyện có dãy đơn vị như Bảng ca bằng ca dùng của N2, M4 (hoặc chèn SQL trực tiếp) và đọc qua provider `timeline.v1` thật hoặc bản giả của `contracts`.

## Miền hỗ trợ

- Trong miền: MHT-01, MHT-02, MHT-05; Truyện vài trăm đơn vị, mỗi (hồ sơ, thuộc tính) vài chục bản ghi.
- Ngoài miền: biên theo neo, thời gian thế giới và sự kiện (phiếu sau); nhiều dòng thế giới; thuộc tính nhiều giá trị; dời mốc có cảnh báo và việc Cần gắn lại (9-3).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch: nói lại Bất biến 1, 5, 7 bằng ví dụ số của mình, ca đỏ ứng với Bảng ca)
- [x] Ca đỏ theo Bảng ca
- [x] Quy biên về chỉ số, tra tại mốc
- [x] Ghi từ mốc, ghi khoảng, xóa
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #552, Hà Đạt vòng 2, CI 5/5, gộp `be5fcfc` 22/12).

## Không làm

Biên theo neo (phiếu sau, cần `timeline.v1` cho vị trí bắt đầu của cảnh, cùng nhu cầu của 8C-8); lịch sử thay đổi, cảnh báo dời mốc, Cần gắn lại (9-3); mốc thế giới và sự kiện (9-4); quan hệ theo mốc (9-5); codec gói (9-6); lệnh Tauri và giao diện A5 (9-7); `moc.v1` (9-8); góc nhìn nhân vật, độc giả (bước 2 của M7).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 6/6 mục sửa góp ý, 7/7 mục phiếu, 1/1 mục Rust. Ngoài mục lục đã tra mẫu PR, SO_HUU, danh mục, DDL nền và chữ ký API để kiểm phạm vi, mã và khóa. Đọc phần đọc tính năng N6 vì Điểm nối chưa nêu cách xác định phạm vi. Xem bộ thử P-M40 để dựng provider, phần tạo Chương N2 vì ca 10 gặp hai ID trùng. Đọc thêm gia_tri.schema.json, các tham chiếu chung, moc và bộ thử M10 để dùng đúng schema ngoại tuyến theo quyết định TL.
- **Đã xong** Tra và ghi trạng thái theo thứ tự kể. Sau đơn vị cuối chỉ xét cuối ongoing hoặc unknown. Trong dãy giữ căn cứ mất biên. Ghi trùng một đầu giữ ID và cuối, cắt các hàng trước chắc chắn phủ mốc. Nhiều đầu trùng trả input.invalid tại start trước khi ghi. Giữ khoảng chưa chắc phủ. JSON null là tác giả chưa quyết, giá trị khác theo schema chung.
- **Kiểm** `cargo test -p lilikan-core --lib m07_facts::tests::states` trên mã 51d01519 với ca mới đỏ 3 ca (removed_end_after_last thừa ID và trả boundary_missing, replace_and_cut còn xung đột, reject_invalid_shapes nhận đối tượng thiếu nhãn), 19 xanh. Sau sửa 22/22 xanh, gồm 14 ca bảng. Kho thật, provider giả. quick_check.py đạt 6/6 (fmt, Clippy, cargo test và mọi tools/check_*.py). Kiểm SQLite, hợp đồng và ba lệnh pnpm đạt.
- **Còn mở** CI trên PR. TL tách schema riêng cho moc_fact_states.value trước P-D07. Giữ nguyên DDL và schema chung. MHT-01, MHT-02, MHT-05.
- **Tiêu hao** 3 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn. Áp dụng [quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/552#issuecomment-7941655625).
