# P-M63 · Bản ghi theo mốc đã gỡ vẫn ở Lịch sử và lấy lại được

- **Tạo lúc** 2026-12-24 09:50 (UTC+07:00)
- **Ảnh hưởng đến** `moc_fact_states` (migration mới của `m07_moc`), lệnh Sửa, Gỡ bản ghi của A25 (9-7), codec gói `m07_moc` (9-6), [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md).
- **Bản sửa của** Không có. A1.2 #107 (chốt 22/12): bản ghi theo mốc đã gỡ giữ ở Lịch sử thay đổi của hồ sơ, lấy lại từ đó. Lõi đang xóa hẳn hàng. Báo cáo định kì 24/12 08:30 mục 3; chủ dự án đồng ý 24/12 09:23 giữ #107 và mở phiếu. Sửa 24/12 (TL) theo mô phỏng #750, chủ dự án đồng ý 14:18: ghi tiếp khi có hai bản ghi cùng đầu, ô trống sau khi gỡ, ca cho bộ kiểm hợp đồng, nhật ký gộp cũ. P-M57, P-M58 gộp 24/12: tính lại Mục lục, thêm `history.rs`, `merge.rs`. Sửa 25/12 (TL) theo mô phỏng #823, chủ dự án đồng ý 08:26: ba chỗ sửa bộ thử cũ, `restore_fact` nhận thêm giờ, gộp hồ sơ khi một bên có bản ghi đã gỡ. Sửa 25/12 (TL), chủ dự án đồng ý 09:36: thêm mục đọc `reader.rs` và ca đi qua `moc.v1` thật. Sửa 25/12 (TL) theo mô phỏng #851, chủ dự án đồng ý 15:37: ca 13 có đối chứng trước khi gỡ và hỏi cả ba cách, `now` của `restore_fact` chưa dùng.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #851 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** [P-M58](P-M58-lich-su-thay-doi-du-kien.md) (hàm `history`; [P-M47](P-M47-trang-thai-theo-moc.md) đã gộp); **Mở khóa** 9-7 (Kế hoạch đợt 4)

## Mục lục đọc

**14 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M63`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 14–68 | 14–68 | 179 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 172–256 | 172–256 | 289 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/tests/states/cases.rs` | dòng 300–325 | 300–325 | 77 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/tests/states/cases.rs` | dòng 430–450 | 430–450 | 75 |
| 5 | `docs/phieu/P-M58-lich-su-thay-doi-du-kien.md` | dòng 29–34 | 29–34 | 148 |
| 6 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 28–42 | 28–42 | 864 |
| 7 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 303–325 | 303–325 | 181 |
| 8 | `crates/lilikan-core/src/modules/m07_facts/history.rs` | dòng 1–98 | 1–98 | 305 |
| 9 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 56–246 | 56–246 | 567 |
| 10 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 1–55 | 1–55 | 177 |
| 11 | `crates/lilikan-core/src/modules/m07_facts/tests.rs` | dòng 35–46 | 35–46 | 25 |
| 12 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 19–110 | 19–110 | 219 |
| 13 | `crates/lilikan-core/src/modules/m07_facts/tests/states/query_cases.rs` | dòng 10–75 | 10–75 | 150 |
| 14 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 422–458 | 422–458 | 371 |

## Mục tiêu

Nơi ở của Hạnh: «Nhà ven sông» từ Chương 1, «Chợ Đêm» từ Chương 12. Tác giả gỡ «Chợ Đêm»: tra ở Chương 12 không còn giá trị này, nhưng Lịch sử vẫn có dòng đó, ghi rõ đã gỡ lúc nào. Tháng sau tác giả bấm lấy lại: «Chợ Đêm» có hiệu lực trở lại, đúng giá trị và đúng mốc cũ.

## Bất biến

1. **Gỡ là đánh dấu, không xóa hàng.** Hàng giữ nguyên `fact_id`, giá trị, hai biên, căn cứ và giờ tạo.
2. **Bản ghi đã gỡ không tham gia tính gì:** tra tại mốc, tách khoảng khi ghi tiếp, tìm khoảng kế, xét đầu trùng, xét `conflicting`. Chỉ hàm đọc lịch sử thấy nó.
3. **Gỡ không kéo dài bản ghi trước** (P-M47 giữ nguyên). Ở Mục tiêu, «Nhà ven sông» đã kết thúc ở Chương 12 lúc ghi «Chợ Đêm», nên sau khi gỡ thì Chương 12 là ô trống. Theo phiếu này, trái ca kiểm của A25 (dòng 311 nói «Nhà ven sông» còn hiệu lực, dòng 317 còn để Cần chốt); A25 sửa trên canvas sau. Giao diện có thể mời nối lại ở 9-7.
4. **Lấy lại trả đúng hàng cũ**, không sửa hàng nào khác. Trong lúc đó tác giả đã ghi giá trị khác phủ cùng chỗ thì cả hai còn, tra ra Cần đối chiếu; không tự chọn thay tác giả.
5. **Gửi lại an toàn.** Gỡ hàng đã gỡ, lấy lại hàng đang dùng: thành công, không ghi, mốc gỡ là mốc của lần đầu.
6. **Không vào Lưu trữ chung** (A20 mục 7): bản ghi không phải đối tượng N1. Hồ sơ bị xóa vĩnh viễn thì bản ghi đã gỡ theo cùng quy tắc với bản ghi thường.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu; hàng trước và sau giống hệt trừ cột mốc gỡ |
| 2 | Gỡ «Chợ Đêm», ghi «Bến Gió» từ Chương 12, rồi lấy lại «Chợ Đêm» | ghi được, không báo đầu trùng; sau khi lấy lại, Chương 12 ra Cần đối chiếu, hai hàng đều `conflicting`. Ghi tiếp từ Chương 12 trả `input.invalid` (`start`); gỡ một trong hai rồi thì ghi được |
| 3 | Gỡ «Chợ Đêm», ghi «Nhà chị Tư» từ Chương 5 | khoảng mới kéo tới `ongoing`, không dừng ở Chương 12 |
| 4 | Gỡ hai lần, lấy lại hai lần, với hai giá trị `now` khác nhau | thành công; mốc gỡ là của lần đầu |
| 5 | Đọc lịch sử có và không kèm bản ghi đã gỡ | có: đủ hai dòng, đúng thứ tự kể, dòng đã gỡ có mốc gỡ, không `conflicting`; không: một dòng |
| 6 | Gỡ một trong hai hàng đang Cần đối chiếu | tra ra giá trị còn lại |
| 7 | ID không có, hoặc thuộc hồ sơ hay thuộc tính khác: gỡ, lấy lại | `notfound.object`, không ghi |
| 8 | `wiki.time` tắt | gỡ, lấy lại trả `module.off`; đọc lịch sử theo P-M58 |
| 9 | Lấy lại khi Chương của biên đang ở Lưu trữ | thành công; tra ra Chưa xác định (`boundary_missing`) như bản ghi thường |
| 10 | Migration trên kho có sẵn bản ghi | mọi hàng nguyên, đang dùng |
| 11 | Hồ sơ đã gộp; bản ghi đã gỡ ở hồ sơ nguồn, rồi ở hồ sơ đích | đi theo hồ sơ, vẫn ở trạng thái đã gỡ, lấy lại được ở hồ sơ đích; không cắt và không làm bỏ qua hàng đang dùng nào của bên kia |
| 12 | Lấy lại bản ghi ở hồ sơ đích rồi hoàn tác gộp; hoàn tác nhật ký gộp ghi trước phiếu này | `conflict.state`; hoàn tác được |
| 13 | Sau khi gỡ ở Mục tiêu, đọc qua `moc.v1` thật: `states_query` cả ba `mode`, không lọc `value`, từ Chương 1 tới Chương 12, và `fact_history` | trước khi gỡ: `sometime` ra «Nhà ven sông» ở Chương 1–11 và «Chợ Đêm» ở 12, `changed` ra «Chợ Đêm» ở 12. Sau khi gỡ: `sometime` còn «Nhà ven sông» ở 1–11, `changed` và `throughout` trống; lịch sử một dòng |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m07_moc/` (một migration mới, số kế tiếp), `crates/lilikan-core/src/modules/m07_facts/` và bộ thử (`tests/migration.rs` ghi cứng số thứ tự: giữ ca cũ bằng cách chỉ mở tới số cũ), `crates/lilikan-core/tests/profile_merge.rs` (nơi đặt các ca gộp hồ sơ hiện có). `docs/phat-trien/hop-dong/kiem_hop_dong.py`: **chỉ** thêm điều kiện bỏ bản ghi đã gỡ vào `_moc_ban_ghi` và một ca trong `kiem_moc` (chèn một bản ghi đã gỡ, gọi `_moc_ban_ghi` thật, rồi quay lui; thiếu ca này thì bỏ điều kiện đi bộ kiểm vẫn xanh), và một câu tương ứng ở `doc/moc.v1.toml` (ngoài làn D, phiếu cho phép, ghi lý do trong PR). Không lệnh Tauri.

## Hợp đồng

- Cột `moc_fact_states.removed_utc_ms INTEGER`, trống là đang dùng. Thêm bằng `ALTER TABLE … ADD COLUMN`, không dựng lại bảng.
- `remove_fact(id, now)` thay `delete_fact`; `restore_fact(id, now)` ([P-M69](P-M69-doi-moc-anh-huong-du-kien.md) cần giờ để đóng việc; phiếu này nhận mà chưa dùng, đặt tên `_now`, không thêm cột giờ lấy lại); cả hai tìm được bản ghi đã gỡ. Không còn chỗ nào trong `m07_facts` xóa hàng khỏi `moc_fact_states`. Nút Hoàn tác của A25 gọi `restore_fact`.
- `history(…, include_removed: bool)`; `HistoryItem` thêm `removed_utc_ms: Option<UtcMs>`. Điều kiện «đang dùng» đặt ở **một** chỗ đọc chung (`Fact::load`), không chép ở từng câu SQL; `merge.rs` đọc cả bảng rồi tách bằng Rust.
- **Gộp hồ sơ** ([P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp 24/12, phiếu này sửa điểm nối M7 ở `merge.rs`): bản ghi đã gỡ chuyển sang đích cùng hồ sơ, không nối chuỗi, không so trùng; ảnh chụp để hoàn tác gồm cả cột mốc gỡ. Nhóm không còn hàng đang dùng thì không đọc mạch kể. Trường mới trong nhật ký có giá trị mặc định: nhật ký ghi trước phiếu này vẫn hoàn tác được, có ca cho việc đó. Gỡ hoặc lấy lại một bản ghi sau khi gộp rồi hoàn tác gộp: `conflict.state`, như mọi hàng đã đổi sau gộp.
- `moc.v1` không đổi hình dạng: `state_at`, `fact_history`, `states_query` chỉ trả bản ghi đang dùng. Màn Lịch sử đọc bản ghi đã gỡ qua lệnh riêng ở 9-7.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Ngoài miền: giá trị bị ghi đè khi `record_from` trùng đầu (P-M47 đổi giá trị tại chỗ), biên bị tách khi ghi bản ghi mới; lịch sử không phải nhật ký các lần sửa (P-M58 Bất biến 1).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Migration, gỡ và lấy lại
- [x] Đọc lịch sử, bộ kiểm hợp đồng, Bàn giao

## Nghiệm thu

- [x] Các ca của Bảng ca đạt (ca 13 đặt ở `tests/states/query_cases.rs`, qua `FactsReader` thật), đỏ trước khi sửa; ca 11 chạy được vì P-M57 đã gộp.
- [x] Các ca của P-M47, P-M58 vẫn đạt. Được sửa kỳ vọng đúng một ca: `preserve_uncertain_ends` so cả bảng sau khi gỡ nên sẽ đỏ, nay so các bản ghi đang dùng. Ngoài ra chỉ đổi cách gọi: `delete_fact` thành `remove_fact`, thêm tham số cuối ở các chỗ gọi `history`, và hàm mở kho tới `0002` cho ca migration cũ.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #882, duyệt Đạt; CI xanh, gộp `873b17c` 25/12)

## Không làm

`moc_relation_states`, `moc_knowledge` (chưa có ca dùng ghi); lệnh Tauri và giao diện (9-7); codec gói (9-6, phải mang cột mới); xóa vĩnh viễn riêng một bản ghi.

## Bàn giao

- **Đã đọc 12/12 mục bước + 14/14 mục phiếu**, Rust 1/1. Ngoài mục lục: phần còn lại của `mod.rs`, `storage.rs` và bộ thử M7 (phiếu sửa chính mã này); `tests/profile_merge.rs` (nơi đặt ca gộp); chữ ký `archive_chapter` của N2 cho ca 9.
- **Đã xong** — Migration `0003` thêm `removed_utc_ms`. `remove_fact`, `restore_fact` chỉ đổi cột đó, gửi lại không ghi. Điều kiện «đang dùng» nằm ở `Fact::load`; chỉ `history` và gỡ, lấy lại xem được bản ghi đã gỡ. Gộp hồ sơ tách bản ghi đã gỡ bằng Rust: chuyển theo hồ sơ, không cắt, không so trùng, không đọc mạch kể khi nguồn không còn hàng đang dùng.
- **Kiểm** — 13/13 ca đạt, bảng ca và đối chứng ở thân PR. Bộ thử Rust chạy theo phần, đều đạt; nhóm `p_c13` chạy bằng người dùng thường vì máy chạy bằng root. SQLite 2409/0, hợp đồng 556/0, `tools/check_*.py`, fmt, Clippy và ba lệnh pnpm đạt.
- **Chỗ đặt ca** — Ca 9 ở `tests/profile_merge.rs` vì Timeline của bộ thử M7 không bỏ Chương ở Lưu trữ.
- **Còn mở** — 9-7 (lệnh và màn Lịch sử), 9-6 (gói phải mang cột mới), P-M69 (dùng `now` của `restore_fact`).
- **Tiêu hao** — 1 phiên. Hạn mức và ngữ cảnh cao nhất không có số đo.
- **Câu hỏi cho chủ dự án** — Không có.
