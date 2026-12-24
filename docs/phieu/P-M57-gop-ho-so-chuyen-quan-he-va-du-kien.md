# P-M57 · Gộp hồ sơ chuyển cả quan hệ và dữ kiện theo mốc, hoàn tác được

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** WIKI-15, màn gộp hồ sơ ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md)) khi nối lệnh thật (P-B47, dự kiến), 8C-5.
- **Bản sửa của** Không có. Hàng 8A-9 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), mở rộng sang M7; chủ dự án đồng ý 23/12 09:24. TL thấy khi kiểm 23/12: M7 tra theo ID hiện hành, nên sau khi gộp, dữ kiện cũ của hồ sơ bị gộp không còn đọc ra. Sửa 23/12 (TL, chủ dự án đồng ý 14:01): Hạng Cơ chế, nhóm ca biên, dòng Ngoài miền để qua cổng nhận việc; luật trùng mốc của cấp bậc và kỹ năng. Sửa 23/12 (TL) theo mô phỏng [#667](https://github.com/nguyenvanhoang0/Lilikan/pull/667), chủ dự án đồng ý 19:04: kiểu trả về của điểm nối, `op_id` cho từng quan hệ, nghĩa của trùng khoảng và dữ kiện trùng, cách nhận biết hàng đã sửa, sáu ca mới.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10, N0) · **Mô phỏng** #667 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md), [P-M47](P-M47-trang-thai-theo-moc.md), [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md) đã gộp); **Mở khóa** 8C-5 (Kế hoạch đợt 4)

## Mục lục đọc

**12 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M57`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 24–373 | 24–373 | 1.173 |
| 2 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | 4. Gộp hồ sơ trùng (F7) | 82–96 | 326 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 226–281 | 226–281 | 195 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 119–197 | 119–197 | 306 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 15–43 | 15–43 | 91 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 168–212 | 168–212 | 166 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 12–78 | 12–78 | 269 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 66–77 | 66–77 | 33 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 13–120 | 13–120 | 461 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 272–297 | 272–297 | 73 |
| 11 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 87–218 | 87–218 | 395 |
| 12 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 85–124 | 85–124 | 130 |

## Mục tiêu

«Lão Lục» và «Ông lái đò» là một người. Ông lái đò có quan hệ «sư phụ của Hạnh», «kính trọng Hạnh» và dữ kiện «Nghề = chèo đò» từ Chương 3. Gộp Ông lái đò vào Lão Lục, người đã có «kính trọng Hạnh» và «Nghề = buôn ghe» từ Chương 8. Sau khi gộp: Lão Lục là sư phụ của Hạnh, một quan hệ «kính trọng», nghề là chèo đò ở Chương 5 và buôn ghe ở Chương 9. Hoàn tác thì cả hai hồ sơ về đúng như trước.

## Bất biến

1. **Một giao dịch.** M2 gọi lần lượt các điểm nối do bên gọi truyền vào; lỗi ở đâu cũng quay lui cả lượt gộp. Mô-đun không import nhau: trait nằm ở `contracts`.
2. **Mỗi phần tự ghi nhật ký của mình.** Kết quả của từng điểm nối lưu ở `wiki_merges.moved_links` dưới khóa `parts.<mã phần>`; M2 không đọc nội dung đó. Nhật ký cũ không có `parts` vẫn hoàn tác được.
3. **Quan hệ (M3).** Đầu trỏ hồ sơ bị gộp chuyển sang đích, ở mọi nhánh, kể cả quan hệ đang Lưu trữ. Sau khi chuyển: quan hệ tự trỏ chính nó thì Lưu trữ; trùng loại, trùng hai đầu và **trùng khoảng** thì Lưu trữ bản chuyển tới. Trùng loại, hai đầu nhưng khác khoảng thì giữ cả hai. **Trùng khoảng** là hai tập (đầu, cuối) bằng nhau, bỏ qua `span_id` và `note`; tập rỗng là suốt Truyện. Chỉ so với quan hệ đang dùng; quan hệ đang Lưu trữ chỉ chuyển đầu. `variant`, `scope_note`, `important` không tính khi xét trùng. Loại nửa cạnh (họ 7) và loại vô hướng không cho hai cạnh đang dùng cùng hai đầu, bất kể khoảng (`graph.rs:159-164`): khác khoảng vẫn giữ cả hai, bản chuyển tới vào `needs_review`.
4. **Vượt tối đa, khép vòng hoặc hồ sơ đích khác nhãn loại cho phép không chặn gộp.** Quan hệ đó vẫn chuyển và vẫn dùng, ID nằm ở `needs_review` của kết quả và của nhật ký.
5. **Dữ kiện (M7).** Bản ghi chuyển sang đích. Cùng thuộc tính ở hai hồ sơ: bản ghi còn tiếp diễn (`ongoing`) của bên này mà bên kia có bản ghi bắt đầu **sau** nó thì kết thúc ở mốc bắt đầu gần nhất đó, thành một chuỗi (F7). Cùng mốc bắt đầu mà khác giá trị thì giữ cả hai, tra ra Cần đối chiếu; ghi thêm ở đúng mốc đó trả `input.invalid` cho tới khi tác giả xóa một hàng, chấp nhận. **Hai dữ kiện trùng hệt** (cùng giá trị, cùng mốc đầu, cùng mốc cuối sau khi nối chuỗi) thì giữ hàng của đích; hàng của bên bị gộp không chuyển, ở lại hồ sơ cũ, không vào `needs_review`. Cùng mốc so theo chỉ số đơn vị kể (Chương 3 và cảnh đầu Chương 3 là một mốc). Timeline tắt (`tl.lin` tắt, không có thứ tự kể) thì chỉ chuyển, không cắt, và trùng hệt so theo cột biên; `wiki.time` tắt mà `tl.lin` bật thì vẫn cắt.
6. **Hoàn tác đúng từng hàng.** Trả đầu quan hệ, biên cuối và trạng thái Lưu trữ như nhật ký. Hàng nào đã bị sửa, xóa hoặc đổi trạng thái sau khi gộp: `conflict.state`, không đổi gì. Nhận biết bằng ảnh chụp đủ hàng ngay sau khi gộp, lưu trong `parts` (M3: hai đầu, loại, `variant`, `scope_note`, `important`, tập khoảng, vòng đời; M7: hồ sơ, giá trị, mọi cột biên, `line_id`); sửa rồi trả về y hệt thì vẫn hoàn tác được, chấp nhận. Hoàn tác các điểm nối theo thứ tự ngược lúc gộp. Hàng mới thêm vào đích sau khi gộp ở lại đích.
7. **Không phụ thuộc công tắc.** `wiki.rel`, `wiki.time` tắt thì dữ liệu vẫn chuyển, để bật lại không mất.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, gồm hoàn tác, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Hai hồ sơ có quan hệ «là một với» nhau | quan hệ vào Lưu trữ; hoàn tác thì trở lại |
| 3 | X là sư phụ của Ông lái đò, Y là sư phụ của Lão Lục, loại tối đa 1 | cả hai còn dùng, `needs_review` có 1 ID |
| 4 | Cùng loại có hướng, không nửa cạnh («trung thành với»), cùng hai đầu, khoảng Chương 1–3 và 5–7 | giữ cả hai |
| 5 | Cùng thuộc tính, cùng Chương 3, khác giá trị | hai bản ghi, tra ra Cần đối chiếu |
| 6 | Gộp C vào B rồi B vào A; hoàn tác B, rồi C | mỗi bước đúng trạng thái trước nó |
| 7 | Sau khi gộp, sửa khoảng của quan hệ đã chuyển rồi hoàn tác | `conflict.state`, không đổi gì |
| 8 | Sau khi gộp, thêm quan hệ mới cho đích rồi hoàn tác | quan hệ mới ở lại đích |
| 9 | Lỗi giữa chừng ở điểm nối thứ hai | không hàng nào đổi, không có nhật ký gộp |
| 10 | Nhật ký gộp từ trước phiếu này | hoàn tác như cũ |
| 11 | Sao lưu rồi phục hồi Truyện chỉ có Wiki, có lượt gộp mang `parts` rỗng | đạt; `parts` còn nguyên |
| 12 | `tl.lin` tắt | dữ kiện chuyển, không cắt biên |
| 13 | `wiki.rel` và `wiki.time` tắt | quan hệ, dữ kiện vẫn chuyển; không trả `module.off` |
| 14 | Gộp làm «sư phụ của» khép vòng | cả hai còn dùng, `needs_review` có ID quan hệ chuyển tới |
| 15 | Gửi lại cùng `op_id` gộp | cùng `merge_id`, cùng `needs_review`; không thêm lượt Lưu trữ |
| 16 | Dữ kiện còn tiếp diễn của **đích** từ Chương 3; bên bị gộp có hai mốc sau, Chương 5 và 8 | hàng của đích kết thúc ở Chương 5 |
| 17 | Hai bên cùng «Nghề = chèo đò» từ Chương 3, còn tiếp diễn | Lão Lục một hàng; hoàn tác thì mỗi bên một hàng như trước |
| 18 | «Kính trọng Hạnh» ở hai bên, khoảng Chương 1–3 và 5–7 | giữ cả hai, `needs_review` có ID quan hệ chuyển tới |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/` (trait mới, ngoại lệ làn TL), `modules/m02_wiki/lifecycle.rs`, `modules/m03_rel/`, `modules/m07_facts/` và bộ thử của ba mô-đun. Không migration, không lệnh Tauri.

## Hợp đồng

- `ProfileMergeHook { fn part(&self) -> &'static str; fn merge(&self, tx, &ProfileMerge) -> Result<MergePart, AppError>; fn undo(&self, tx, &ProfileMerge, &Value) -> Result<(), AppError> }`; `ProfileMerge` có `op_id`, `scope_id`, `source`, `destination`, `now`; `MergePart { log: Value, needs_review: Vec<Uuid> }`. M2 ghi `log` vào `parts.<mã phần>`, gom `needs_review` của mọi phần vào `moved_links.needs_review` và đọc lại từ đó khi gửi lại cùng `op_id`.
- Điểm nối không đổi hàng nào thì không ghi khóa `parts`; hoàn tác nhật ký đó không cần điểm nối. Sau khi phục hồi, hàng của M3, M7 không còn (chưa có codec): hoàn tác lượt gộp có `parts` khác rỗng trả `conflict.state`.
- `merge_profiles_with_hooks(…, hooks) -> MergeOutcome { merge_id, needs_review }`, `undo_merge_with_hooks(…, hooks)`. Nhật ký có phần mà bên gọi không truyền điểm nối tương ứng: `undo` trả `conflict.state`. Hai hàm cũ giữ cho bộ thử, bằng danh sách rỗng.
- Lưu trữ, khôi phục quan hệ trong lượt gộp đi qua N1. N1 gắn mỗi `op_id` với đúng một gốc và một loại thao tác, nên **mỗi quan hệ, mỗi thao tác một `op_id`**: 16 byte đầu của SHA-256(`merge_id` ‖ `archive` hoặc `restore` ‖ `relation_id`), dùng `sha2` đã có. Điểm nối không đi qua cổng tính năng của M3, M7 (Bất biến 7).
- Bảng `rel_rank_holdings`, `rel_skill_learned`: P-M54, P-M55 thêm vào điểm nối của M3 nếu gộp sau; phiếu này thêm nếu hai phiếu đó gộp trước. **Hai bên cùng giữ một hệ, hay cùng học một kỹ năng, ở cùng mốc** (chủ dự án chốt 23/12 14:01): hàng của đích ở lại; hàng của bên bị gộp không chuyển, ID nằm ở `needs_review` và nhật ký; hoàn tác thì hàng đó vẫn nguyên ở hồ sơ cũ.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Mỗi hồ sơ tới 500 quan hệ, 500 dữ kiện. Ngoài miền: gộp quá hai hồ sơ một lượt; hoàn tác sau khi hồ sơ đích đã xóa vĩnh viễn.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Trait và M2
- [x] Điểm nối M3, M7; Bàn giao

## Nghiệm thu

- [x] Mười tám ca của Bảng ca đạt; ca 1–8, 13, 14, 16–18 đỏ trước khi sửa.
- [x] Ca cũ `wiki_merge_works_with_m7_off` vẫn đạt, vì gọi hàm cũ không có điểm nối.
- [x] `tools/check_boundaries.py` đạt.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #731, duyệt vòng 1 Đạt, CI xanh trừ job Tauri Windows chỉ đỏ `b17` sau một lần chạy lại, theo quy tắc tạm `duyet-pr.md` §1, gộp `478483a` 24/12)
  Đã kiểm cục bộ. Xem CI của commit cuối trên PR #731, không tạo commit riêng để ghi CI.

## Không làm

Dời bù quan hệ, dữ kiện của lượt gộp có từ trước phiếu này (dữ liệu bản phát triển); `moc_knowledge`, `moc_claims`, `rel_goals`, `rel_adjacency` (chưa có mã ghi). Mệnh đề (8C-5), cảnh có mặt, ý tưởng; chọn trường mâu thuẫn của Wiki; điểm độ khớp; việc trong Cần xử lý (chờ điểm nối chung của N2).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục (đã có trong bước bắt đầu), 12/12 mục phiếu, 1/1 Rust. Đọc thêm mẫu PR, SO_HUU, danh mục, DDL M2/M3/M7, trạng thái P-M54/P-M55 để kiểm phạm vi và cột ảnh. Tra chữ ký và bộ thử N2, M2–M4, M7, đoạn tạo Chương và cạnh, đọc khoảng và thứ tự kể để dựng kho thật, tránh dùng lại Chương trống. Tra setup_env, quick_check, check_boundaries và check_phieu_doc để xử lý môi trường và cập nhật riêng mục lục phiếu.
- **Đã xong** cả ba điều kiện ở [xác nhận kế hoạch](https://github.com/nguyenvanhoang0/Lilikan/pull/731#issuecomment-8018583819).
  1. M3 chuyển đầu mọi nhánh. A–B thành B–B rồi Lưu trữ qua N1. So tập biên, tách trùng khỏi vi phạm cần đối chiếu, giữ lượt Lưu trữ cũ.
  2. M2 ghi thứ tự và ảnh từng phần. Đã thử lỗi sau hai lần ghi, hoàn tác M7 trước M3, từ chối khi hàng đổi hoặc thiếu, gửi lại, phục hồi và nhật ký cũ.
  3. M7 cắt cả hai phía theo mốc sau gần nhất, so trùng sau nối, giữ nguyên hàng nguồn trùng. Ca Chương và cảnh đầu dùng thứ tự thật với cảnh do bộ thử đặt vào cùng đơn vị. Phân biệt tắt Timeline và tắt tra cứu.
- **Kiểm** 18/18 ô, 22 ca tích hợp và ca phục hồi. Tắt khử trùng hoặc bỏ qua lỗi điểm nối trong bản sao thử làm đỏ đúng ca 17 và 9. Đã chạy lại 21 ca vòng đời Wiki sau khi cập nhật kỳ vọng JSON P-M12 và chạy tiếp các bộ còn lại. Rust, SQLite, hợp đồng, tools/check_*.py và ba lệnh pnpm đạt.
- **Còn mở** Đối chiếu CI trên PR #731. P-M54/P-M55 chưa gộp, phần cấp bậc và kỹ năng do hai phiếu đó nối sau.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo. 2 phiên.
- **Câu hỏi cho chủ dự án** Không còn câu hỏi.
