# P-M65 · Gộp hồ sơ chuyển cả người và đáp án trong Mệnh đề

- **Tạo lúc** 2026-12-24 22:00 (UTC+07:00)
- **Ảnh hưởng đến** `m06_prop`; lệnh gộp hồ sơ khi nối (truyền thêm một điểm nối).
- **Bản sửa của** Không có. Hàng 8C-5 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 24/12 21:31. Khung điểm nối đã có từ [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md), phiếu này thêm phần của M6.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M41](P-M41-menh-de-luot.md) đã gộp #605, [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp #731); **Mở khóa** 8C-7 (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M65`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–28 | 1–28 | 148 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 163–246 | 163–246 | 259 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 60–205 | 60–205 | 460 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 282–397 | 282–397 | 310 |
| 5 | `docs/phat-trien/sqlite/workspace/m06_prop/0002_luot_va_nguoi.sql` | dòng 84–100 | 84–100 | 117 |
| 6 | `docs/phieu/P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md` | dòng 34–42 | 34–42 | 538 |


## Mục tiêu

«Lão Lục» và «Ông lái đò» là một người. Trong mệnh đề «Ai lấy lá thư?», Ông lái đò là người tham gia, là người nghe ở một lượt, và là đáp án «Ông lái đò». Gộp Ông lái đò vào Lão Lục: Lão Lục đứng ở cả ba chỗ, chữ của đáp án vẫn là «Ông lái đò» như tác giả đã viết. Hoàn tác gộp thì cả ba chỗ trở về Ông lái đò.

Hiện nay M6 không được gọi, nên cả ba chỗ còn trỏ hồ sơ đã gộp.

## Bất biến

1. **Chuyển hết, không lọc.** Mọi nhánh, mọi mệnh đề kể cả đang Lưu trữ hay đã đóng, mọi lượt kể cả đang tắt. Không phụ thuộc công tắc `wiki.prop`, `tl.lin`.
2. **Không đổi chữ.** `answer_text` và câu hỏi giữ nguyên; mọi phiên bản của đáp án cùng đổi hồ sơ nguồn.
3. **Trùng chỗ thì hàng của đích ở lại.** Hai hồ sơ cùng vai trong một mệnh đề, hoặc cùng vai trong một lượt: xóa hàng của hồ sơ bị gộp và chép đủ hàng đó vào nhật ký. Nếu hai hàng của một lượt có phản ứng khác nhau thì ID mệnh đề vào `needs_review`. Một người vừa là `from` vừa là `to` của cùng lượt là hợp lệ, giữ cả hai.
4. **Hai đáp án cùng một hồ sơ.** Mệnh đề có đáp án của cả hai hồ sơ thì giữ cả hai đáp án, ID mệnh đề vào `needs_review`. Không tự ghép, không đổi `is_final`.
5. **Hoàn tác đúng hàng.** Chỉ so và trả các hàng có trong nhật ký; hàng tác giả thêm sau khi gộp ở lại đích. Một hàng trong nhật ký đã bị xóa, đổi phản ứng, đổi vai hay đổi hồ sơ: `conflict.state`, không đổi gì. Hàng đã xóa vì trùng được chèn lại y như cũ.
6. **`needs_review` không lặp ID** và xếp theo ID.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, gồm hoàn tác, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Hai hồ sơ cùng vai `knower` của một mệnh đề | một hàng của đích; hoàn tác thì hai hàng như trước |
| 3 | Hai hồ sơ cùng nghe một lượt, một Tin một Nghi | giữ phản ứng của đích; `needs_review` có mệnh đề |
| 4 | Như ca 3 nhưng cùng Tin | một hàng, `needs_review` trống |
| 5 | Ông lái đò nói với Lão Lục trong cùng lượt | Lão Lục có hai hàng, `from` và `to` |
| 6 | Mệnh đề có đáp án của cả hai hồ sơ, một đáp án có hai phiên bản | cả hai đáp án còn, mọi phiên bản trỏ đích, `needs_review` có mệnh đề |
| 7 | Mệnh đề Lưu trữ; lượt đang tắt; mệnh đề ở nhánh phụ | đều chuyển |
| 8 | `wiki.prop` tắt | vẫn chuyển |
| 9 | Sau gộp, tác giả đổi phản ứng của người đã chuyển rồi hoàn tác | `conflict.state`, không đổi gì |
| 10 | Sau gộp, thêm Lão Lục vào một mệnh đề khác rồi hoàn tác | hàng mới ở lại Lão Lục |
| 11 | Hồ sơ bị gộp không có trong mệnh đề nào | không ghi khóa `parts.m06_prop`, hoàn tác vẫn chạy |
| 12 | Gộp C vào B rồi B vào A; hoàn tác B, rồi C | mỗi bước đúng trạng thái trước nó |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới `merge.rs`, khai báo ở `mod.rs`) và bộ thử của nó. Không migration, không lệnh Tauri, không đổi trait.

## Hợp đồng

- `pub struct PropositionMerge;` hiện thực `ProfileMergeHook`, `part()` trả `m06_prop`. Không cần cổng Wiki: M2 đã kiểm hai hồ sơ.
- Bảng chuyển: `prop_participants`, `prop_turn_people`, `prop_answers.answer_profile_id`. Bảng khác của M6 không giữ ID hồ sơ.
- Bên gọi xếp điểm nối này sau M3 và M7. Phiếu nối lệnh gộp truyền cả ba.
- Bộ thử gọi qua `merge_profiles_with_hooks`, `undo_merge_with_hooks` của M2 thật, như bộ thử của P-M57.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; mỗi hồ sơ tới 500 lượt.
- **Ngoài miền:** hoàn tác sau khi hồ sơ đích đã xóa vĩnh viễn; tự ghép hai đáp án cùng người.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Điểm nối M6
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt; ca 1–7, 9, 12 đỏ trước khi sửa.
- [ ] Bộ thử gộp hồ sơ của M2, M3, M7 vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri; đưa `needs_review` vào Cần xử lý (chờ điểm nối chung của N2); dời bù các lượt gộp có từ trước phiếu này.

## Bàn giao
