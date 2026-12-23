# P-M57 · Gộp hồ sơ chuyển cả quan hệ và dữ kiện theo mốc, hoàn tác được

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** WIKI-15, màn gộp hồ sơ ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md)) khi nối lệnh thật (P-B47, dự kiến), 8C-5.
- **Bản sửa của** Không có. Hàng 8A-9 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), mở rộng sang M7; chủ dự án đồng ý 23/12 09:24. TL thấy khi kiểm 23/12: M7 tra theo ID hiện hành, nên sau khi gộp, dữ kiện cũ của hồ sơ bị gộp không còn đọc ra. Sửa 23/12 (TL, chủ dự án đồng ý 14:01): Hạng Cơ chế, nhóm ca biên, dòng Ngoài miền để qua cổng nhận việc; luật trùng mốc của cấp bậc và kỹ năng.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10, N0) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md), [P-M47](P-M47-trang-thai-theo-moc.md), [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md) đã gộp); **Mở khóa** 8C-5 (Kế hoạch đợt 4)

## Mục lục đọc

**8 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M57`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 22–198 | 22–198 | 594 |
| 2 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | 4. Gộp hồ sơ trùng (F7) | 82–96 | 326 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 224–279 | 224–279 | 195 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 119–150 | 119–150 | 130 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 15–43 | 15–43 | 91 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 168–212 | 168–212 | 166 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 12–78 | 12–78 | 269 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 66–77 | 66–77 | 33 |

## Mục tiêu

«Lão Lục» và «Ông lái đò» là một người. Ông lái đò có quan hệ «sư phụ của Hạnh», «kính trọng Hạnh» và dữ kiện «Nghề = chèo đò» từ Chương 3. Gộp Ông lái đò vào Lão Lục, người đã có «kính trọng Hạnh» và «Nghề = buôn ghe» từ Chương 8. Sau khi gộp: Lão Lục là sư phụ của Hạnh, một quan hệ «kính trọng», nghề là chèo đò ở Chương 5 và buôn ghe ở Chương 9. Hoàn tác thì cả hai hồ sơ về đúng như trước.

## Bất biến

1. **Một giao dịch.** M2 gọi lần lượt các điểm nối do bên gọi truyền vào; lỗi ở đâu cũng quay lui cả lượt gộp. Mô-đun không import nhau: trait nằm ở `contracts`.
2. **Mỗi phần tự ghi nhật ký của mình.** Kết quả của từng điểm nối lưu ở `wiki_merges.moved_links` dưới khóa `parts.<mã phần>`; M2 không đọc nội dung đó. Nhật ký cũ không có `parts` vẫn hoàn tác được.
3. **Quan hệ (M3).** Đầu trỏ hồ sơ bị gộp chuyển sang đích, ở mọi nhánh, kể cả quan hệ đang Lưu trữ. Sau khi chuyển: quan hệ tự trỏ chính nó thì Lưu trữ; trùng loại, trùng hai đầu và **trùng khoảng** thì Lưu trữ bản chuyển tới. Trùng loại, hai đầu nhưng khác khoảng thì giữ cả hai.
4. **Vượt tối đa hoặc khép vòng không chặn gộp.** Quan hệ đó vẫn chuyển và vẫn dùng, ID nằm ở `needs_review` của kết quả và của nhật ký.
5. **Dữ kiện (M7).** Bản ghi chuyển sang đích. Cùng thuộc tính ở hai hồ sơ: bản ghi còn tiếp diễn (`ongoing`) của bên này mà bên kia có bản ghi bắt đầu **sau** nó thì kết thúc ở mốc bắt đầu gần nhất đó, thành một chuỗi (F7). Cùng mốc bắt đầu mà khác giá trị thì giữ cả hai, tra ra Cần đối chiếu. Timeline tắt thì chỉ chuyển, không cắt.
6. **Hoàn tác đúng từng hàng.** Trả đầu quan hệ, biên cuối và trạng thái Lưu trữ như nhật ký. Hàng nào đã bị sửa, xóa hoặc đổi trạng thái sau khi gộp: `conflict.state`, không đổi gì. Hàng mới thêm vào đích sau khi gộp ở lại đích.
7. **Không phụ thuộc công tắc.** `wiki.rel`, `wiki.time` tắt thì dữ liệu vẫn chuyển, để bật lại không mất.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, gồm hoàn tác, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Hai hồ sơ có quan hệ «là một với» nhau | quan hệ vào Lưu trữ; hoàn tác thì trở lại |
| 3 | Mỗi bên một sư phụ, loại tối đa 1 | cả hai còn dùng, `needs_review` có 1 ID |
| 4 | Cùng loại, hai đầu, khoảng Chương 1–3 và 5–7 | giữ cả hai |
| 5 | Cùng thuộc tính, cùng Chương 3, khác giá trị | hai bản ghi, tra ra Cần đối chiếu |
| 6 | Gộp C vào B rồi B vào A; hoàn tác B, rồi C | mỗi bước đúng trạng thái trước nó |
| 7 | Sau khi gộp, sửa khoảng của quan hệ đã chuyển rồi hoàn tác | `conflict.state`, không đổi gì |
| 8 | Sau khi gộp, thêm quan hệ mới cho đích rồi hoàn tác | quan hệ mới ở lại đích |
| 9 | Lỗi giữa chừng ở điểm nối thứ hai | không hàng nào đổi, không có nhật ký gộp |
| 10 | Nhật ký gộp từ trước phiếu này | hoàn tác như cũ |
| 11 | Sao lưu rồi phục hồi Truyện chỉ có Wiki, có lượt gộp mang `parts` rỗng | đạt; `parts` còn nguyên |
| 12 | Timeline tắt | dữ kiện chuyển, không cắt biên |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/` (trait mới, ngoại lệ làn TL), `modules/m02_wiki/lifecycle.rs`, `modules/m03_rel/`, `modules/m07_facts/` và bộ thử của ba mô-đun. Không migration, không lệnh Tauri.

## Hợp đồng

- `ProfileMergeHook { fn part(&self) -> &'static str; fn merge(&self, tx, &ProfileMerge) -> Result<Value, AppError>; fn undo(&self, tx, &ProfileMerge, &Value) -> Result<(), AppError> }`; `ProfileMerge` có `op_id`, `scope_id`, `source`, `destination`, `now`.
- `merge_profiles_with_hooks(…, hooks) -> MergeOutcome { merge_id, needs_review }`, `undo_merge_with_hooks(…, hooks)`. Nhật ký có phần mà bên gọi không truyền điểm nối tương ứng: `undo` trả `conflict.state`. Hai hàm cũ giữ cho bộ thử, bằng danh sách rỗng.
- Lưu trữ quan hệ trong lượt gộp đi qua N1 với một `op_id` sinh xác định từ `merge_id`.
- Bảng `rel_rank_holdings`, `rel_skill_learned`: P-M54, P-M55 thêm vào điểm nối của M3 nếu gộp sau; phiếu này thêm nếu hai phiếu đó gộp trước. **Hai bên cùng giữ một hệ, hay cùng học một kỹ năng, ở cùng mốc** (chủ dự án chốt 23/12 14:01): hàng của đích ở lại; hàng của bên bị gộp không chuyển, ID nằm ở `needs_review` và nhật ký; hoàn tác thì hàng đó vẫn nguyên ở hồ sơ cũ.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Mỗi hồ sơ tới 500 quan hệ, 500 dữ kiện. Ngoài miền: gộp quá hai hồ sơ một lượt; hoàn tác sau khi hồ sơ đích đã xóa vĩnh viễn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Trait và M2
- [ ] Điểm nối M3, M7; Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt; ca 1–8 đỏ trước khi sửa.
- [ ] `tools/check_boundaries.py` đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mệnh đề (8C-5), cảnh có mặt, ý tưởng; chọn trường mâu thuẫn của Wiki; điểm độ khớp; việc trong Cần xử lý (chờ điểm nối chung của N2).

## Bàn giao
