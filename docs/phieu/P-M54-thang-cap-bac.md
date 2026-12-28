# P-M54 · Thang cấp bậc lớn và bậc của hồ sơ theo mốc

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** mục Thang bậc của Wiki, cách xem Cấp bậc (8A-8), codec `m03_rel` (8A-6), [P-M55](P-M55-cay-ky-nang.md).
- **Bản sửa của** Không có. Phần thang bậc của hàng 8A-4, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Sửa 23/12 (TL) theo báo cáo định kì 10:30, 13:30, chủ dự án đồng ý 14:01: mốc không còn vị trí, điểm nối gộp hồ sơ. Sửa 23/12 (TL) theo mô phỏng #693, chủ dự án đồng ý 22:07: khóa ngoại riêng cho hệ, chữ ký hàm đọc, hệ đang Lưu trữ, gửi lại, cảnh chưa có bản văn, tệp thử đúng. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: ghi vào mốc đang Lưu trữ, tra tại cảnh khi Timeline tắt; hai hàng cùng vị trí (mô phỏng #715).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #693 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md), [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) đã gộp); **Mở khóa** P-M55, 8A-7 (Kế hoạch đợt 4)

## Mục lục đọc

**11 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M54`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.5. Hệ cấp bậc và cây kỹ năng | 272–279 | 181 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 104–142 | 104–142 | 230 |
| 3 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 52–86 | 52–86 | 155 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/mod.rs` | dòng 73–88 | 73–88 | 55 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 52–104 | 52–104 | 157 |
| 6 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 60–164 | 60–164 | 523 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 80–103 | 80–103 | 90 |
| 8 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 20–32 | 20–32 | 93 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 174–200 | 174–200 | 139 |
| 10 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 148–172 | 148–172 | 112 |
| 11 | `crates/lilikan-core/src/modules/m03_rel/tests/migration.rs` | dòng 400–490 | 400–490 | 262 |

## Mục tiêu

Tác giả tạo hệ «Cảnh giới tu luyện» cho Nhân vật với ba bậc Luyện Khí, Trúc Cơ, Kim Đan. Hạnh lên Luyện Khí ở Chương 2, Trúc Cơ ở Chương 5, bị phế ở Chương 9. Tra tại Chương 7 ra Trúc Cơ; Chương 10 ra không có bậc; Chương 1 chưa có gì.

## Bất biến

1. **Mốc là Chương hoặc cảnh.** Vị trí lấy từ `timeline.v1.narrative_units`: Chương là đơn vị đầu tiên của nó, cảnh là chính nó. Timeline tắt thì xếp theo Chương của N2 và bỏ qua hàng gắn cảnh, kết quả ghi `uncertain = true` nếu có hàng bị bỏ. Cảnh chưa có bản văn (`chapter_id` trống) coi là chưa có vị trí, như M7. Biên `world` bị từ chối `input.invalid`, khóa `mode_not_supported` như P-M47. Tra tại `unknown`: `input.invalid`. Tra tại **cảnh** khi Timeline tắt: `module.off` (`detail = "tl.lin"`). Ghi hoặc sửa lần giữ có mốc là Chương, cảnh đang Lưu trữ: `notfound.archived`; không có: `notfound.object`; `detail` là `from`. Lần giữ có mốc **không còn vị trí** (Chương, cảnh đã Lưu trữ hay đã mất) không dùng để tính bậc, kết quả ghi `uncertain = true`; `rank_history` vẫn trả hàng đó, vị trí trống, xếp cuối theo riêng holding_id, không ưu tiên cảnh. Tra tại Chương hoặc cảnh không có vị trí (Lưu trữ, không tồn tại, Chương rời mạch, cảnh chưa có bản văn) trả `notfound.object`, trừ tra cảnh khi Timeline tắt như trên. Cho ghi mốc đang hoạt động chưa có vị trí, kể cả Chương rời mạch và cảnh dự kiến chưa có bản văn. Khi có vị trí, tính lại theo thứ tự kể.
2. **Bậc tại mốc** là lần giữ có mốc bắt đầu muộn nhất không sau mốc tra, trong cùng hệ (09 M3 §2). Hàng `unknown` xếp trước mọi mốc đã biết. Hai hàng khác mốc mà **cùng vị trí** (Chương 3 và cảnh đầu của Chương 3) đều được ghi; khi đọc, hàng gắn cảnh thắng vì cụ thể hơn. Lần giữ có `rank_id` trống nghĩa là rời hệ: từ đó không có bậc, khác với chưa từng có hàng nào.
3. **Một mốc một lần giữ.** Cùng ngữ cảnh, hệ, hồ sơ và mốc bắt đầu chỉ có một hàng; ghi lần hai trả `conflict.state`, muốn đổi thì sửa hàng. Chỉ mục duy nhất theo biểu thức chặn cả giá trị trống (Kế hoạch đợt 4, 8A-4).
4. **Chỉ so trong cùng hệ.** So hai bậc khác hệ trả `CrossSystem`, không đoán. Trong hệ, thứ tự là `sort` của bậc.
5. **Hồ sơ đúng loại.** Hệ áp cho một nhãn (`applies_to`); hồ sơ không mang nhãn đó: `profile_type_mismatch`. Hồ sơ đã gộp thì lưu ID hiện hành. `rank_at` và `rank_history` tra ID hiện hành. `ranks_at` bỏ hồ sơ đã chuyển hướng dù còn active.
6. **Bậc đang dùng không mất lặng lẽ.** Bỏ một bậc còn lần giữ nào trỏ tới: `conflict.state`, không ghi. Đổi tên, đổi thứ tự giữ `rank_id`. Mã bậc mới là UUID do bên gọi cấp, vẫn đọc được mã chữ cũ.
7. **Hệ là đối tượng** (`rel_rank_system`), Lưu trữ và khôi phục qua N1; hệ đang Lưu trữ không nhận lượt ghi nào ngoài khôi phục (`notfound.archived`), lần giữ cũ còn nguyên và vẫn đọc được. Tạo hệ với cùng op_id và nội dung trả cùng ID, đổi nội dung trả `conflict.state`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Ghi hai lần Trúc Cơ ở Chương 5, khác `op_id` | lần sau `conflict.state` |
| 3 | Hai hàng `unknown` cho cùng hồ sơ, hệ | lần sau `conflict.state` |
| 4 | Dời Chương 5 lên trước Chương 2 | tra tại Chương 2 ra Luyện Khí, tại Chương 5 ra Trúc Cơ; không hàng nào đổi |
| 5 | Lên bậc ở cảnh 3.2; tra cảnh 3.1, 3.2 | bậc cũ; bậc mới |
| 6 | Như ca 5, Timeline tắt, tra Chương 4 | theo các hàng Chương, `uncertain = true` |
| 7 | Bỏ Trúc Cơ khi Hạnh đang có hàng | `conflict.state`; đổi tên và đổi thứ tự thì được |
| 8 | Giữ bậc cho hồ sơ Vật phẩm ở hệ của Nhân vật | `profile_type_mismatch` |
| 9 | So Kim Đan với «Đan dược tứ phẩm» của hệ khác | `CrossSystem` |
| 10 | Ai ở bậc nào tại Chương 7 | mỗi bậc một danh sách, cả người vừa rời hệ không hiện |
| 11 | Migration trên kho có hàng cũ ở `rel_rank_holdings` | hàng, khóa ngoại, chỉ mục giữ nguyên; `rank_id` nhận trống |
| 12 | `wiki.stat` tắt | ghi `module.off` (`detail = "wiki.stat"`); đọc vẫn chạy |
| 13 | Trúc Cơ ở Chương 5, Lưu trữ Chương 5, tra Chương 7 | Luyện Khí, `uncertain = true`; khôi phục Chương thì ra Trúc Cơ. Tắt Timeline rồi tra lại: như vậy |
| 14 | `hold_rank` gửi lại cùng `op_id`: cùng nội dung; khác nội dung | trả `holding_id` cũ; `conflict.state` |
| 15 | Hệ đang Lưu trữ: giữ bậc mới, đổi tên, đổi bậc | `notfound.archived`, không ghi; `rank_at` vẫn đọc được |
| 16 | Giữ bậc với biên `world`; với Chương đang Lưu trữ | `input.invalid` (`from`, `mode_not_supported`); `notfound.archived` (`detail = "from"`) |
| 17 | Chèn thẳng hàng `rank_id` trống với `system_id` không có | SQLite từ chối (khóa ngoại riêng) |
| 18 | Timeline tắt, tra tại cảnh 3.2 | `module.off` (`tl.lin`) |
| 19 | Trúc Cơ ở Chương 3, Kim Đan ở cảnh đầu Chương 3; tra Chương 3 với cả hai thứ tự holding_id | ghi được cả hai; ra Kim Đan |
| 20 | «Sáu lái đò» có lần giữ rồi gộp vào «Ông Sáu» | Chỉ hiện «Ông Sáu» trong danh sách, tra bậc và lịch sử bằng ID cũ ra dữ liệu đích |
| 21 | Tra tại Chương đang Lưu trữ hoặc cảnh chưa có bản văn | `notfound.object` |
| 22 | Giữ bậc ở cảnh dự kiến chưa có bản văn, rồi gắn cảnh vào Chương 5 | Ghi được, ban đầu uncertain, sau khi gắn tra Chương 7 ra bậc đó |
| 23 | Tạo hệ gửi lại cùng và khác nội dung, đặt danh sách trùng ID hoặc tên trống | Cùng ID hoặc `conflict.state` khi đổi nội dung, danh sách lỗi trả `input.invalid` ở `ranks` |
| 24 (#731 đã gộp) | Gộp hồ sơ chỉ có lần giữ, không có quan hệ nào | Lần giữ sang đích, hoàn tác trả lại |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/`, một migration mới của `m03_rel` (số kế tiếp). `m03_rel/tests/migration.rs` đang ghi cứng `applied_sequence == 3` và so khóa ngoại, chỉ mục với bản cũ: giữ ca `0002 → 0003` bằng cách chỉ mở tới số 3, viết ca riêng cho bước mới. Không lệnh Tauri.

## Hợp đồng

- Migration dựng lại `rel_rank_holdings`: `rank_id` được trống; chỉ mục duy nhất `(context_id, system_id, holder_id, from_mode, ifnull(from_chapter_id, x''), ifnull(from_scene_id, x''), ifnull(from_world_min, -1))`. `system_id` có khóa ngoại riêng tới `rel_rank_systems`, vì khóa ngoại kép bị SQLite bỏ qua khi `rank_id` trống; thêm `CHECK` khớp `from_mode` với ba cột biên như `rel_spans` ở `0003` dòng 24–29. Không sửa migration cũ.
- **Gộp hồ sơ:** [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp thì thêm `rel_rank_holdings` vào điểm nối M3, kể cả khi không có quan hệ. Nếu đổi nhật ký M3, vẫn đọc và hoàn tác được nhật ký cũ. Ca: gộp người giữ vào hồ sơ khác, tra ở đích thấy lần giữ; hai bên cùng hệ, cùng mốc (so đúng Chương hoặc đúng cảnh, không so vị trí) thì hàng của đích ở lại, hàng kia vào `needs_review`; hoàn tác trả lại.
- Hệ: `create_rank_system` nhận `op_id` làm `system_id`, `rename_rank_system`, `set_ranks(system, &[RankInput { rank_id, name }])` (thay cả danh sách, thứ tự là `sort`, bên gọi cấp UUID cho bậc mới, ID trùng hoặc tên trống trả `input.invalid` ở `ranks`), `set_rank_system_archived`, `list_rank_systems` (gồm hệ đang Lưu trữ, có cờ).
- Lần giữ: `hold_rank(op_id, context, system, holder, rank_id: Option, from)`, `op_id` là `holding_id`; `edit_holding` (đổi được `rank_id` và `from`), `delete_holding`.
- Đọc: `rank_at(context, system, holder, unit) -> { rank_id, holding_id, uncertain }`, `rank_history(context, holder)` (mọi hệ, mỗi hàng có vị trí hoặc trống; unknown đứng đầu, mốc mất vị trí xếp cuối chỉ theo `holding_id`), `ranks_at(context, system, unit)` (bỏ hồ sơ đang Lưu trữ hoặc đã chuyển hướng, trong bậc xếp theo tên bỏ dấu, có `uncertain` chung), `compare_ranks(a: RankRef, b: RankRef) -> RankOrder` với `RankRef { system_id, rank_id }`, `RankOrder` là `Less`, `Equal`, `Greater`, `CrossSystem`; bậc không có thì `notfound.object`.
- **Không dùng lại:** `scope_for`, `require_features` kiểm `wiki.rel`, không kiểm `wiki.stat`; truy vấn thứ tự Chương ở `direct/graph.rs` không lọc Chương đã Lưu trữ. Timeline tắt thì đọc thứ tự Chương với đủ điều kiện lọc của `m04_tl/reader.rs` dòng 176–184.
- Ghi kiểm `wiki.prof` và `wiki.stat` (mức Cơ bản, chủ dự án chốt 23/12). Lõi kiểm công tắc, không kiểm mức. Phiếu sau làm bậc con và luật nối thì kiểm thêm `wiki.relx`. Chỉ dùng khóa lý do đã có.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Hệ tới 100 bậc, hồ sơ tới 200 lần giữ (mức chạy tốt, lõi không chặn khi vượt). Ngoài miền: bậc con (`sub_no`, `sub_spec`), tên theo bối cảnh, luật nối hai hệ, chức vụ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [x] Migration, hệ và bậc
- [x] Lần giữ, hàm đọc, Bàn giao

## Nghiệm thu

- [ ] Hai mươi bốn ca của Bảng ca và ca gộp ở Hợp đồng đạt, đỏ trước khi sửa.
  Chủ dự án chốt gộp 28/12 15:43: PR #752 đã duyệt Đạt, CI xanh, bằng chứng ở Bàn giao và báo cáo duyệt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp 28/12 15:43: PR #752 đã duyệt Đạt, CI xanh, bằng chứng ở Bàn giao và báo cáo duyệt.

## Không làm

Cây kỹ năng (P-M55); codec gói (8A-6); giao diện.

## Bàn giao

- Đã đọc 5/5 mục bước tiếp tục + 11/11 mục phiếu. Đọc thêm yêu cầu TL 24–28/12, P-M57 bất biến 2–4, 6 và hợp đồng nhật ký, profile_merge.rs, đoạn gọi và hoàn tác điểm nối của M2 trong lifecycle.rs để kiểm cách lưu và trả lỗi. Đọc direct/merge.rs và tests/migration.rs của M3 để sửa sau rebase.
- Đã xong ở e5d963cb trên main 27f61aea, giữ kết quả duplicates của P-M82. Giữ đủ mô-đun thử hai bên. Migration 0005 nâng từ 0004, giữ hàng cũ, khóa và chỉ mục. Sổ chủ sinh lại không đổi. Khi gộp, chuyển cả lần giữ và lần rời hệ dù không có quan hệ. Trùng đúng mốc thì giữ hàng đích, hàng nguồn ở lại và vào needs_review. Hoàn tác kiểm ảnh sau gộp, giữ hàng mới ở đích và đọc được nhật ký mảng cũ.
- Kiểm đỏ thực thi ca 24 tại 18ad9f12 trước rebase (nay là 2b997a95) bằng `cargo test -p lilikan-core --lib direct::ranks::merge`. Ba ca đỏ vì đích thiếu hàng, needs_review rỗng và không có nhật ký. Nhật ký cũ xanh. Sau sửa 156/156 ca M3 đạt, gồm cả bốn ca gộp và nâng 0004 → 0005.
- Bằng chứng đỏ trước đó gồm ràng buộc SQLite (2, 3, 11, 17), gửi lại (14, 23), thứ tự mốc mất vị trí (B1), ID trùng, tên trống và ID sai (23). Giữ trống ô yêu cầu đỏ toàn bảng vì các ca chỉ lỗi biên dịch do thiếu API chưa chứng minh đỏ thực thi.
- Kiểm trước khi cập nhật P-M82 đạt fmt, Clippy, cargo test (3.031 đạt, 7 bỏ qua) và ba lệnh pnpm. Kiểm sau rebase trên PR. Đạt kiem_tra.py, kiem_hop_dong.py và mọi tools/check_*.py.
- Còn mở duyệt lại phần gộp và migration theo TL. Tự kiểm đã rà quyết định, sửa ở điểm nối và khóa duy nhất dùng chung, chưa thấy thiếu hành vi đã chốt.
- Tiêu hao 3 phiên. Không có số đo hạn mức 5 giờ và ngữ cảnh đỉnh.

**Câu hỏi cho chủ dự án**

Không có câu hỏi mới.

**Đóng phiếu (TL, 28/12):** PR #752 đã gộp vào `main`, chủ dự án cho gộp 28/12 15:43.
