# P-M69 · Dời Chương, cảnh thì báo dữ kiện theo mốc bị ảnh hưởng

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** `m07_moc`, việc Cần xử lý `moc_shift_impact`; khung Tại mốc của A5 (9-7).
- **Bản sửa của** Không có. Phần còn lại của hàng 9-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); phần lịch sử đã xong ở [P-M58](P-M58-lich-su-thay-doi-du-kien.md). Chủ dự án đồng ý 24/12 21:31. Sửa 25/12 (TL) theo mô phỏng #820, chủ dự án đồng ý 08:26: cách biết cảnh nào thuộc Chương vừa Lưu trữ, việc đã bỏ qua mà hết lý do, cách xử lý khi Timeline tắt, việc nào đi theo khi gộp hồ sơ. Sửa 25/12 (TL) theo mô phỏng #895, chủ dự án đồng ý 21:22: lọc dữ kiện bị động tới trước khi đọc mạch kể, lô 500 Chương, nhật ký gộp giữ dạng mảng, Timeline tắt.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #895 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-M66](P-M66-timeline-bao-canh-doi-cho.md) (điểm báo của cảnh) đã gộp #836, [P-M63](P-M63-giu-ban-ghi-da-go.md) (bản ghi đã gỡ, cùng tệp) đã gộp #882; [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đã gộp #684); **Mở khóa** 9-7 (Kế hoạch đợt 4)

## Mục lục đọc

**15 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M69`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/history.rs` | dòng 1–110 | 1–110 | 343 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 84–187 | 84–187 | 394 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 134–399 | 134–399 | 840 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 167–262 | 167–262 | 312 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 34–66 | 34–66 | 135 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–48 | 1–48 | 199 |
| 7 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 30–36 | 30–36 | 479 |
| 8 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 188–294 | 188–294 | 291 |
| 9 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 140–165 | 140–165 | 169 |
| 10 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 117–154 | 117–154 | 227 |
| 11 | `crates/lilikan-core/src/contracts/scene_change.rs` | dòng 1–64 | 1–64 | 294 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 22–41 | 22–41 | 50 |
| 13 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 226–240 | 226–240 | 130 |
| 14 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 508–516 | 508–516 | 92 |
| 15 | `crates/lilikan-core/tests/profile_merge.rs` | dòng 920–941 | 920–941 | 57 |


## Mục tiêu

Nơi ở của Hạnh: «Nhà ven sông» từ Chương 5 đến Chương 12, rồi «Chợ Đêm» từ Chương 12. Tác giả dời Chương 5 ra sau Chương 14. Khoảng của «Nhà ven sông» thành bắt đầu sau khi đã kết thúc, tra ở đâu cũng không ra. App mở một việc trong Cần xử lý: «Dời mốc ảnh hưởng dữ kiện», trỏ hồ sơ Hạnh, nêu bản ghi nào và vì sao. Dời Chương 5 về chỗ cũ thì việc tự đóng. Dời Chương mà các khoảng vẫn đúng thứ tự thì không báo gì.

## Bất biến

1. **Không sửa dữ kiện.** Lượt dời chỉ mở hoặc đóng việc Cần xử lý. Biên giữ ID Chương, cảnh như tác giả đã ghi.
2. **Chỉ xét bản ghi bị động tới**: có biên đầu hoặc cuối trỏ Chương hay cảnh nằm trong lượt báo. Với Chương, gồm cả biên trỏ cảnh của Chương đó. Bản ghi khác không bị xét, dù khoảng của nó nay phủ thêm hay bớt một Chương.
3. **Ba lý do**, xét theo thứ tự, mỗi bản ghi tối đa một việc:
   - `boundary_missing`: biên trỏ Chương hay cảnh không còn trong mạch (Lưu trữ, `cut`).
   - `empty_range`: cả hai biên xếp được mà đầu không đứng trước cuối.
   - `conflict`: bản ghi phủ chắc chắn cùng chỗ với bản ghi khác giá trị của cùng hồ sơ, thuộc tính (đúng cách tính `conflicting` của P-M58).
4. **Tính từ hiện trạng, không cộng dồn.** Sau mỗi lượt, việc của bản ghi được xét đúng bằng kết quả tính lại: hết lý do thì đóng (`done`), cả việc đang `dismissed`; đổi lý do thì cập nhật và mở lại. Việc đã `done` mà lý do trở lại, dù trùng lý do cũ, thì mở lại.
5. **Tác giả đã bỏ qua thì thôi.** Việc ở trạng thái `dismissed` không mở lại khi lý do giữ nguyên qua các lượt dời liên tiếp.
6. **Tác giả sửa dữ kiện thì việc theo kịp.** Mọi ca dùng ghi, gỡ, lấy lại dữ kiện tính lại các việc **đang có** của cùng hồ sơ và thuộc tính; không mở việc mới vì tác giả tự ghi hai giá trị mâu thuẫn. Gỡ bản ghi đã đóng việc, rồi lấy lại khi biên vẫn mất: việc giữ `done`, lượt dời sau mới xét lại.
7. **Gộp hồ sơ.** Việc đang mở **hoặc đã bỏ qua** của bản ghi chuyển sang hồ sơ đích thì trỏ hồ sơ đích; hoàn tác thì trỏ lại hồ sơ cũ, đúng danh sách việc đã chuyển ghi trong nhật ký (trường mới có giá trị mặc định, nhật ký cũ vẫn hoàn tác được; phần của M7 giữ dạng mảng). Tác giả đã bỏ qua hay đóng việc sau khi gộp không cản hoàn tác.
8. **Cùng giao dịch.** Lỗi khi mở việc quay lui cả lượt dời. `wiki.time` tắt ở Truyện: không mở, không đóng việc nào, lượt dời vẫn chạy.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu; hàng dữ kiện giống hệt trước |
| 2 | Dời Chương 5 lên trước Chương 4 | không việc nào |
| 3 | Lưu trữ Chương 12 rồi khôi phục | hai việc `boundary_missing` (cuối của bản ghi đầu, đầu của bản ghi sau), rồi cả hai đóng |
| 4 | Biên trỏ cảnh 12.2; Lưu trữ cảnh; Lưu trữ cả Chương 12 | mỗi trường hợp một việc cho bản ghi đó |
| 5 | Dời cảnh sang Chương khác làm hai khoảng khác giá trị chồng nhau | `conflict` ở bản ghi có biên bị động tới, không mở cho bản ghi kia |
| 6 | Hai bản ghi mâu thuẫn sẵn, dời một Chương không liên quan | không việc nào |
| 7 | Tác giả bỏ qua việc của ca 1, rồi dời Chương 5 thêm một chỗ nữa, vẫn sau Chương 12 | việc vẫn ở trạng thái bỏ qua |
| 8 | Tiếp ca 7, Lưu trữ Chương 5 | việc mở lại với `boundary_missing` |
| 9 | Đang có việc `empty_range`, tác giả ghi khoảng mới thay và gỡ bản ghi cũ | việc đóng |
| 10 | Biên cuối `ongoing`, đầu bị dời | không việc nào nếu không chồng giá trị khác |
| 11 | Bản ghi đã gỡ (P-M63) có biên bị dời | không việc nào |
| 12 | Gộp hồ sơ khi đang có việc, rồi hoàn tác | việc trỏ hồ sơ đích, rồi trỏ lại |
| 13 | `wiki.time` tắt | không việc; dời thành công |
| 14 | N2 trả lỗi khi mở việc (trigger `BEFORE INSERT ON review_queue`) | Chương không dời |
| 15 | Hai ngữ cảnh (nhánh chính, nhánh phụ), dời ở một nhánh | chỉ việc của nhánh đó |
| 16 | Bỏ qua việc của ca 1, dời Chương 5 về chỗ cũ, rồi lại dời ra sau Chương 14 | việc đóng, rồi mở lại |
| 17 | `tl.lin` tắt: dời Chương; Lưu trữ Chương 12; đang có sẵn việc do biên cảnh | không việc; hai việc `boundary_missing`; việc của biên cảnh giữ nguyên |
| 18 | Doc ở Chương 150 hỏng; Lưu trữ cảnh 20.3, không dữ kiện nào trỏ cảnh hay Chương đó | thành công; đếm thấy không đọc mạch kể |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs`: hàm mở, đóng, đổi đích việc `moc_shift_impact` (ngoài làn D, vì N2 là chủ ghi `review_queue`, phiếu cho phép, ghi lý do trong PR); `contracts/timeline.rs` và `m04_tl/reader.rs`: thêm **một** hàm đọc `scenes_of_chapters` (ngoại lệ làn TL, phiếu cho phép), kèm sáu bản giả đang hiện thực cổng này (`contracts/fixture.rs`, `m07_facts/tests/states.rs`, `m06_prop/tests.rs`, `m06_prop/tests/turns.rs`, hai bản ở `tests/profile_merge.rs`). Không migration, không lệnh Tauri.

## Hợp đồng

- Một kiểu, ví dụ `FactsShift`, hiện thực cả `NarrativeChangeHook` của N2 và `SceneChangeHook` của P-M66. Nhận cổng `TimelineProvider` như `FactsMerge`.
- Việc: `source_part = 'm07_moc'`, `item_kind = 'moc_shift_impact'`, `dedupe_key = 'shift:<fact_id>'`, `target_kind = 'wiki_profile'`, `payload = {"fact_id", "attribute_code", "reason"}`. Các mã đã có trong danh mục; ba lý do ở `payload` là của M7, không thêm danh mục.
- **Thứ tự bắt buộc:** kiểm `wiki.time` → gom Chương, cảnh của lượt báo → tìm bản ghi bị động tới bằng SQL theo cột biên → **không có thì dừng, không đọc mạch kể**. Nếu không, mỗi lượt Lưu trữ cảnh lại đọc chữ của cả 3.000 Chương và một Doc hỏng ở Chương khác cản cả thao tác, trái với P-M78.
- Thứ tự kể đọc **một** lần mỗi lượt báo, qua cổng Timeline; không lấy từ `SceneChange`, vì từ [P-M78](P-M78-bao-canh-chi-doc-chuong-bi-dong-toi.md) lời báo chỉ mang Chương bị động tới. Không nạp mọi dữ kiện của Truyện.
- **Cảnh của Chương bị Lưu trữ:** lời báo của N2 chỉ mang ID Chương, và Chương đã Lưu trữ không còn trong mạch kể. Cổng Timeline thêm `scenes_of_chapters(tx, context_id, &[ChapterId]) -> Vec<Uuid>`: cảnh có phần bản văn đầu tiên ở các Chương đó, kể cả khi Chương hay cảnh ở Lưu trữ, cả cảnh `cut`. Chỉ là hàm Rust, không vào `timeline.v1.toml`. Lưu trữ một Quyển có thể hơn 500 Chương: chia lô bên trong, không trả lỗi.
- Timeline tắt (`tl.lin`): không xếp được thứ tự, chỉ xét `boundary_missing` của biên **Chương** (theo bảng Chương của N2); không mở, không đóng việc của biên cảnh, không coi mạch kể là rỗng. Bản ghi có một biên là cảnh thì không đóng việc của nó khi Timeline tắt, vì chưa biết cảnh còn không.
- `scope_id` của việc lấy từ `contexts` khi lời báo là `SceneChange`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương, 5.000 dữ kiện.
- **Ngoài miền:** xem trước ảnh hưởng khi đang kéo, mốc đang thử và mốc đã chốt (TM-02); biên theo sự kiện, thời gian thế giới; bù việc cho các lượt dời trong lúc `wiki.time` tắt.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Hàm việc ở N2, điểm nối M7
- [x] Tính lại khi ghi và khi gộp hồ sơ
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười tám ca của Bảng ca đạt; ca 1, 3–5, 7–9, 12, 14–17 đỏ trước khi sửa.
- [x] Các ca của P-M47, P-M57, P-M58, P-M63 vẫn đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #924, duyệt vòng 2 Đạt, CI xanh, gộp `80c43175` 26/12)

## Không làm

`moc_relation_states` (phiếu sau; [P-M68](P-M68-quan-he-tai-moc.md) đã gộp #861, đường ghi dùng chung `Chain` với dữ kiện nên chỉ gắn việc ở `Facts`); việc `moc_unresolved`; nối vào lệnh Tauri và giao diện (9-7).

## Bàn giao

- **Đã đọc 6/6 mục bước + 15/15 mục phiếu** khi sửa góp ý, 12/12 bước bắt đầu và 1/1 Rust khi nhận. Ngoài mục lục đã đối chiếu quyết định và phạm vi P-M69, #895, SO_HUU, danh mục và mẫu PR. Đọc thêm bộ thử profile_merge, m04_tl, DDL neo, Doc, cảnh để dựng kho thử, chữ ký N2 và archive_scene_with_hooks để kiểm điểm báo, đầu storage.rs để lọc dòng chính. Xem chapters_only trong shift.rs và bản giả Order để kiểm lỗi biên hỗn hợp.
- **Đã xong** M7 lọc biên trước khi đọc mạch kể, dùng chung phép đối chiếu lịch sử. N2 giữ một việc mỗi bản ghi. Ghi, gỡ, lấy lại chỉ xét việc mở hoặc đã bỏ qua. Gộp lưu ID việc để hoàn tác. M4 tìm cảnh theo phần bản văn đầu, chia lô 500 Chương.
- Khi Timeline tắt, N2 xác nhận mất Chương ở đầu hoặc cuối thì báo boundary_missing. Nếu Chương còn mà chưa kiểm được cảnh, giữ nguyên việc. Bản giả Order khai báo scenes_of_chapters, trả danh sách rỗng khi không khớp. Giữ mặc định ngoài đường dời mốc theo quyết định TL.
- **Kiểm** `cargo test -p lilikan-core --test profile_merge mixed_boundary` đỏ cả hai chiều trên 8bb4952a (Query returned no rows), sau sửa đạt 4/4. profile_merge đạt 55/55 gồm 18 ca phiếu, kiểm ngay sau dời ở ca 17 và empty_range khi chỉ dời Chương. Ca 18 dùng kho nhỏ và đếm lượt đọc của M7. Kiểm toàn bộ bằng cargo fmt, clippy, test, SQLite, hợp đồng, tools/check_*.py, pnpm check, lint, format:check. Kết quả tổng hợp ở [PR #924](https://github.com/nguyenvanhoang0/Lilikan/pull/924).
- **Còn mở** Nối lệnh và giao diện thuộc 9-7.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn.
