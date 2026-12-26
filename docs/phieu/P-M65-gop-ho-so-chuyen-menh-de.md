# P-M65 · Gộp hồ sơ chuyển cả người và đáp án trong Mệnh đề

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** `m06_prop`; lệnh gộp hồ sơ khi nối (truyền thêm một điểm nối).
- **Bản sửa của** Không có. Hàng 8C-5 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 24/12 21:31. Khung điểm nối đã có từ [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md), phiếu này thêm phần của M6. Sửa 25/12 (TL) theo mô phỏng #798, chủ dự án đồng ý 08:26: đáp án hoàn tác theo cả mọi phiên bản, chuyển cả phần ghim, hàng của đích giữ lại vì trùng cũng phải còn nguyên, chỗ đặt bộ thử.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #798 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M41](P-M41-menh-de-luot.md) đã gộp #605, [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp #731); **Mở khóa** 8C-7 (Kế hoạch đợt 4)

## Mục lục đọc

**8 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M65`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–28 | 1–28 | 148 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 163–246 | 163–246 | 259 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 60–205 | 60–205 | 460 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 282–397 | 282–397 | 310 |
| 5 | `docs/phat-trien/sqlite/workspace/m06_prop/0002_luot_va_nguoi.sql` | dòng 84–100 | 84–100 | 117 |
| 6 | `docs/phieu/P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md` | dòng 34–42 | 34–42 | 538 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 285–365 | 285–365 | 249 |
| 8 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 86–109 | 86–109 | 145 |


## Mục tiêu

«Lão Lục» và «Ông lái đò» là một người. Trong mệnh đề «Ai lấy lá thư?», Ông lái đò là người tham gia, là người nghe ở một lượt, và là đáp án «Ông lái đò». Gộp Ông lái đò vào Lão Lục: Lão Lục đứng ở cả ba chỗ, chữ của đáp án vẫn là «Ông lái đò» như tác giả đã viết. Hoàn tác gộp thì cả ba chỗ trở về Ông lái đò.

Hiện nay M6 không được gọi, nên cả ba chỗ còn trỏ hồ sơ đã gộp.

## Bất biến

1. **Chuyển hết, không lọc.** Mọi nhánh, mọi mệnh đề kể cả đang Lưu trữ hay đã đóng, mọi lượt kể cả đang tắt. Không phụ thuộc công tắc `wiki.prop`, `tl.lin`.
2. **Không đổi chữ.** `answer_text` và câu hỏi giữ nguyên; mọi phiên bản của đáp án cùng đổi hồ sơ nguồn.
3. **Trùng chỗ thì hàng của đích ở lại.** Hai hồ sơ cùng vai trong một mệnh đề, hoặc cùng vai trong một lượt: xóa hàng của hồ sơ bị gộp và chép đủ hàng đó vào nhật ký. Nếu hai hàng của một lượt có phản ứng khác nhau (một bên trống cũng là khác) thì ID mệnh đề vào `needs_review`. Một người vừa là `from` vừa là `to` của cùng lượt là hợp lệ, giữ cả hai.
4. **Hai đáp án cùng một hồ sơ.** Mệnh đề có đáp án của cả hai hồ sơ thì giữ cả hai đáp án, ID mệnh đề vào `needs_review`. Không tự ghép, không đổi `is_final`.
5. **Hoàn tác đúng hàng.** Chỉ so và trả các hàng có trong nhật ký; hàng tác giả thêm sau khi gộp ở lại đích. Một hàng trong nhật ký đã bị xóa, đổi phản ứng, đổi vai hay đổi hồ sơ: `conflict.state`, không đổi gì. Hàng đã xóa vì trùng được chèn lại y như cũ.
   - **Đáp án** ghi nhật ký theo `answer_id`: hoàn tác trả **mọi** phiên bản đang có, kể cả phiên bản tác giả sửa chữ sau khi gộp. Đổi chữ hay `is_final` không cản hoàn tác.
   - Hàng của **đích** được giữ lại vì trùng cũng vào nhật ký; hàng đó đã đổi hoặc bị xóa thì `conflict.state`, để không chèn lại phản ứng vào loại lượt nay cấm phản ứng.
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
| 13 | Gộp, sửa chữ đáp án (sinh phiên bản 2), hoàn tác | cả hai phiên bản về Ông lái đò, chữ mới còn |
| 14 | Lượt «Nói» có một Tin một Nghi, gộp, đổi lượt thành «Giả vờ», hoàn tác | `conflict.state`, không đổi gì |
| 15 | Cả hai hồ sơ đều được ghim ở một mệnh đề; chỉ hồ sơ nguồn được ghim | giữ ghim của đích; ghim chuyển sang đích. Không vào `needs_review`; hoàn tác trả đủ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới `merge.rs`, khai báo ở `mod.rs`) và bộ thử của nó; `crates/lilikan-core/tests/profile_merge_propositions.rs` (mới): bộ thử gọi M2 thật đặt ở đây, vì trong `m06_prop` không được dùng M2 (RG-01). Không migration, không lệnh Tauri, không đổi trait.

## Hợp đồng

- `pub struct PropositionMerge;` hiện thực `ProfileMergeHook`, `part()` trả `m06_prop`. Không cần cổng Wiki: M2 đã kiểm hai hồ sơ.
- Bảng chuyển: `prop_participants`, `prop_turn_people`, `prop_answers.answer_profile_id`, `prop_pins.profile_id`.
- Bên gọi xếp điểm nối này sau M3 và M7. Phiếu nối lệnh gộp truyền cả ba.
- Bộ thử gọi qua `merge_profiles_with_hooks`, `undo_merge_with_hooks` của M2 thật, như bộ thử của P-M57.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; mỗi hồ sơ tới 500 lượt.
- **Ngoài miền:** hoàn tác sau khi hồ sơ đích đã xóa vĩnh viễn; tự ghép hai đáp án cùng người.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Điểm nối M6
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười lăm ca của Bảng ca đạt; ca 1–9, 12–15 đỏ trước khi sửa.
- [x] Bộ thử gộp hồ sơ của M2, M3, M7 vẫn đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #860, duyệt Đạt; CI xanh, gộp `b005a13` 25/12)

## Không làm

Lệnh Tauri; đưa `needs_review` vào Cần xử lý (chờ điểm nối chung của N2); dời bù các lượt gộp có từ trước phiếu này.

## Bàn giao

- **Đã đọc:** 8/8. Đọc thêm: phần còn lại của `m07_facts/merge.rs`, `m02_wiki/lifecycle.rs` (cách M2 gọi hoàn tác), kiểu và ca tạo lượt của `m06_prop`, `tests/profile_merge.rs` (mẫu bộ thử của P-M57), hai migration M6 (đủ cột để chép hàng).
- **Đã xong:** `PropositionMerge` ở `m06_prop/merge.rs` chuyển người tham gia, người trong lượt, đáp án (mọi phiên bản) và ghim sang hồ sơ đích, không lọc nhánh, vòng đời hay công tắc. Hàng trùng của đích ở lại. Hoàn tác so lại từng hàng trong nhật ký, lệch thì `conflict.state` và không đổi gì. Chưa lệnh nào gọi điểm nối này: phiếu nối lệnh gộp truyền nó sau M3, M7.
- **Hai điều kiểm chặt hơn câu chữ của Bất biến 5:**
  - Hàng của đích còn y nguyên nhưng loại lượt mới không nhận phản ứng sắp chèn lại thì cũng `conflict.state`. Ví dụ «Tuyên truyền» có đích để trống phản ứng và nguồn Tin, gộp, đổi lượt thành «Giả vờ».
  - Một phiên bản của đáp án đã trỏ hồ sơ khác thì không trả riêng các phiên bản còn lại.
- **Đổi thứ tự ghim** (`sort`) không cản hoàn tác, vì Bất biến 5 chỉ kể xóa, phản ứng, vai và hồ sơ.
- **Kiểm:** 16 bộ thử mới đạt; trên điểm nối rỗng 14 đỏ, 2 xanh (ca 10, 11, hồi quy). `fmt`, `clippy`, kiểm DDL 2392/0, hợp đồng 520/0, `tools/check_*.py`, `pnpm run check`, `lint`, `format:check` đạt. Bộ thử Rust đủ, chạy thành ba phần: chỉ 3 ca `rebuild_faults::p_c13_round_*` đỏ vì máy chạy bằng root, nhóm `p_c13` chạy bằng người dùng thường 21/21. Bộ thử gộp của M2, M3, M7 không sửa. Không chạy Playwright: không đổi giao diện. Ô CI để trống, xem trên PR.
- **Còn mở:** 8C-7 và phiếu nối lệnh gộp.
- **Tiêu hao:** 1 phiên làm mã (phiên trước chỉ nhận phiếu); không đo được % hạn mức.

**Câu hỏi cho TL:** gộp C vào B, rồi D vào B, cả ba cùng vai trong một mệnh đề có C và D (B chưa có). Hoàn tác C trước thì hàng của B về C; sau đó hoàn tác D luôn bị `conflict.state`, vì hàng của B mà D dựa vào đã không còn. Hoàn tác theo thứ tự ngược (D rồi C) thì đúng. Đã chọn làm đúng câu chữ Bất biến 5; có cần cho hoàn tác lệch thứ tự không?
