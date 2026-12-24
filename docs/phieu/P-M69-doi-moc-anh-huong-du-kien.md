# P-M69 · Dời Chương, cảnh thì báo dữ kiện theo mốc bị ảnh hưởng

- **Tạo lúc** 2026-12-24 22:00 (UTC+07:00)
- **Ảnh hưởng đến** `m07_moc`, việc Cần xử lý `moc_shift_impact`; khung Tại mốc của A5 (9-7).
- **Bản sửa của** Không có. Phần còn lại của hàng 9-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); phần lịch sử đã xong ở [P-M58](P-M58-lich-su-thay-doi-du-kien.md). Chủ dự án đồng ý 24/12 21:31.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M66](P-M66-timeline-bao-canh-doi-cho.md) (điểm báo của cảnh), [P-M63](P-M63-giu-ban-ghi-da-go.md) (bản ghi đã gỡ, cùng tệp); [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đã gộp #684; **Mở khóa** 9-7 (Kế hoạch đợt 4)

## Mục lục đọc

**7 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M69`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/history.rs` | dòng 1–98 | 1–98 | 305 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 83–170 | 83–170 | 267 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 122–243 | 122–243 | 387 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 163–246 | 163–246 | 259 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 34–66 | 34–66 | 127 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–48 | 1–48 | 199 |
| 7 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 30–36 | 30–36 | 479 |

TL tính lại Mục lục và thêm `contracts/scene_change.rs` khi P-M63, P-M66 gộp.


## Mục tiêu

Nơi ở của Hạnh: «Nhà ven sông» từ Chương 5 đến Chương 12, rồi «Chợ Đêm» từ Chương 12. Tác giả dời Chương 5 ra sau Chương 14. Khoảng của «Nhà ven sông» thành bắt đầu sau khi đã kết thúc, tra ở đâu cũng không ra. App mở một việc trong Cần xử lý: «Dời mốc ảnh hưởng dữ kiện», trỏ hồ sơ Hạnh, nêu bản ghi nào và vì sao. Dời Chương 5 về chỗ cũ thì việc tự đóng. Dời Chương mà các khoảng vẫn đúng thứ tự thì không báo gì.

## Bất biến

1. **Không sửa dữ kiện.** Lượt dời chỉ mở hoặc đóng việc Cần xử lý. Biên giữ ID Chương, cảnh như tác giả đã ghi.
2. **Chỉ xét bản ghi bị động tới**: có biên đầu hoặc cuối trỏ Chương hay cảnh nằm trong lượt báo. Với Chương, gồm cả biên trỏ cảnh của Chương đó. Bản ghi khác không bị xét, dù khoảng của nó nay phủ thêm hay bớt một Chương.
3. **Ba lý do**, xét theo thứ tự, mỗi bản ghi tối đa một việc:
   - `boundary_missing`: biên trỏ Chương hay cảnh không còn trong mạch (Lưu trữ, `cut`).
   - `empty_range`: cả hai biên xếp được mà đầu không đứng trước cuối.
   - `conflict`: bản ghi phủ chắc chắn cùng chỗ với bản ghi khác giá trị của cùng hồ sơ, thuộc tính (đúng cách tính `conflicting` của P-M58).
4. **Tính từ hiện trạng, không cộng dồn.** Sau mỗi lượt, việc của bản ghi được xét đúng bằng kết quả tính lại: hết lý do thì đóng (`done`), đổi lý do thì cập nhật và mở lại.
5. **Tác giả đã bỏ qua thì thôi.** Việc ở trạng thái `dismissed` không mở lại khi lý do giữ nguyên.
6. **Tác giả sửa dữ kiện thì việc theo kịp.** Mọi ca dùng ghi, gỡ, lấy lại dữ kiện tính lại các việc **đang có** của cùng hồ sơ và thuộc tính; không mở việc mới vì tác giả tự ghi hai giá trị mâu thuẫn.
7. **Gộp hồ sơ.** Việc đang mở của bản ghi chuyển sang hồ sơ đích thì trỏ hồ sơ đích; hoàn tác thì trỏ lại hồ sơ cũ.
8. **Cùng giao dịch.** Lỗi khi mở việc quay lui cả lượt dời. `wiki.time` tắt ở Truyện: không mở, không đóng việc nào, lượt dời vẫn chạy.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu; hàng dữ kiện giống hệt trước |
| 2 | Dời Chương 5 lên trước Chương 4 | không việc nào |
| 3 | Lưu trữ Chương 12 rồi khôi phục | hai việc `boundary_missing` (cuối của bản ghi đầu, đầu của bản ghi sau), rồi cả hai đóng |
| 4 | Biên trỏ cảnh 12.2; Lưu trữ cảnh; Lưu trữ cả Chương 12 | mỗi trường hợp một việc cho bản ghi đó |
| 5 | Dời cảnh sang Chương khác làm hai khoảng khác giá trị chồng nhau | `conflict` ở bản ghi có biên bị động tới |
| 6 | Hai bản ghi mâu thuẫn sẵn, dời một Chương không liên quan | không việc nào |
| 7 | Tác giả bỏ qua việc của ca 1, rồi dời Chương 5 thêm một chỗ nữa, vẫn sau Chương 12 | việc vẫn ở trạng thái bỏ qua |
| 8 | Tiếp ca 7, Lưu trữ Chương 5 | việc mở lại với `boundary_missing` |
| 9 | Đang có việc `empty_range`, tác giả ghi khoảng mới thay và gỡ bản ghi cũ | việc đóng |
| 10 | Biên cuối `ongoing`, đầu bị dời | không việc nào nếu không chồng giá trị khác |
| 11 | Bản ghi đã gỡ (P-M63) có biên bị dời | không việc nào |
| 12 | Gộp hồ sơ khi đang có việc, rồi hoàn tác | việc trỏ hồ sơ đích, rồi trỏ lại |
| 13 | `wiki.time` tắt | không việc; dời thành công |
| 14 | N2 trả lỗi khi mở việc (bộ thử giả) | Chương không dời |
| 15 | Hai ngữ cảnh (nhánh chính, nhánh phụ), dời ở một nhánh | chỉ việc của nhánh đó |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs`: hàm mở, đóng, đổi đích việc `moc_shift_impact` (ngoài làn D, vì N2 là chủ ghi `review_queue`, phiếu cho phép, ghi lý do trong PR). Không migration, không lệnh Tauri.

## Hợp đồng

- Một kiểu, ví dụ `FactsShift`, hiện thực cả `NarrativeChangeHook` của N2 và `SceneChangeHook` của P-M66. Nhận cổng `TimelineProvider` như `FactsMerge`.
- Việc: `source_part = 'm07_moc'`, `item_kind = 'moc_shift_impact'`, `dedupe_key = 'shift:<fact_id>'`, `target_kind = 'wiki_profile'`, `payload = {"fact_id", "attribute_code", "reason"}`. Các mã đã có trong danh mục; ba lý do ở `payload` là của M7, không thêm danh mục.
- Thứ tự kể đọc **một** lần mỗi lượt báo. Tìm bản ghi bị động tới bằng SQL theo cột biên, không nạp mọi dữ kiện của Truyện.
- Timeline tắt (`tl.lin`): không xếp được thứ tự, chỉ xét `boundary_missing` của Chương.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương, 5.000 dữ kiện.
- **Ngoài miền:** xem trước ảnh hưởng khi đang kéo, mốc đang thử và mốc đã chốt (TM-02); biên theo sự kiện, thời gian thế giới; bù việc cho các lượt dời trong lúc `wiki.time` tắt.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Hàm việc ở N2, điểm nối M7
- [ ] Tính lại khi ghi và khi gộp hồ sơ
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười lăm ca của Bảng ca đạt; ca 1, 3–5, 7–9, 12, 14, 15 đỏ trước khi sửa.
- [ ] Các ca của P-M47, P-M57, P-M58, P-M63 vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

`moc_relation_states` (thêm sau khi [P-M68](P-M68-quan-he-tai-moc.md) gộp); việc `moc_unresolved`; nối vào lệnh Tauri và giao diện (9-7).

## Bàn giao
