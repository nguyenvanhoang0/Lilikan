# P-A63 · Hoàn tác khôi phục Chương trả đúng Quyển cũ

- **Tạo lúc** 2026-12-24 14:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Lưu trữ khi nối lệnh thật ([P-B80](P-B80-luu-tru-xoa-khoi-phuc.md)).
- **Bản sửa của** Không có. Mô phỏng #740 của P-B80 (24/12) thấy khi đọc mã, TL đã đối chiếu; chủ dự án đồng ý mở phiếu 24/12 14:18.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đã gộp); **Mở khóa** phiếu nối màn Lưu trữ (dự kiến)

## Mục lục đọc

**7 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A63`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A60-luu-tru-chuong-va-bao-mo-dun.md` | dòng 37–46 | 37–46 | 288 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 24–31 | 24–31 | 31 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 107–190 | 107–190 | 210 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 225–390 | 225–390 | 477 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/tests/narrative.rs` | dòng 195–236 | 195–236 | 173 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 115–132 | 115–132 | 49 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 61–100 | 61–100 | 162 |

## Mục tiêu

«Bến đợi» thuộc Quyển 4, được Lưu trữ riêng, rồi cả Quyển 4 vào Lưu trữ. Tác giả khôi phục «Bến đợi» bằng «Đặt ngoài Quyển», thấy không đúng ý và bấm Hoàn tác. Kết quả đúng: «Bến đợi» trở lại Lưu trữ và **vẫn thuộc Quyển 4**. Khôi phục Quyển 4, rồi khôi phục «Bến đợi»: Chương về đúng chỗ cũ trong Quyển.

Hiện nay `restore_position` xóa liên kết với Quyển lúc đặt ra ngoài và không ghi lại Quyển cũ ở đâu. Lưu trữ lại Chương thì nó thành Chương ngoài Quyển, và tác giả không được báo.

## Bất biến

1. **Hoàn tác trả đúng trạng thái trước lượt khôi phục:** Chương ở Lưu trữ riêng, `volume_id` và `sort_key` như cũ. Lần khôi phục sau đó đi theo đúng quy tắc của P-A60, kể cả hỏi lại khi Quyển còn ở Lưu trữ.
2. **Chỉ hoàn tác khi chưa có gì đổi.** Chương đã bị dời, đổi Quyển, hoặc lưu trữ lại sau lượt khôi phục: `conflict.state`, không ghi. So `volume_id`, `sort_key` và vòng đời hiện tại với kết quả của lượt khôi phục.
3. **Quyển cũ đã đổi trạng thái không chặn hoàn tác.** Quyển đã được khôi phục: Chương vẫn về Lưu trữ, thuộc Quyển đó. Quyển không còn: Chương về Lưu trữ, ngoài Quyển.
4. **Một giao dịch, một lời báo.** Nối lại Quyển và Lưu trữ cùng một lượt; điểm nối của mô-đun nhận đúng một `Archived` như `archive_chapter`.
5. **Gửi lại an toàn** (MHT-06): cùng `op_id` và cùng lượt cần hoàn tác thì không ghi lần hai; khác lượt thì `conflict.state`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Như ca 1, chưa khôi phục Quyển mà khôi phục «Bến đợi» lần hai, không có `outside_volume` | `conflict.state`, như lần đầu |
| 3 | Khôi phục khi Quyển đang dùng (`outside_volume = false`), rồi hoàn tác | về Lưu trữ, vẫn trong Quyển, `sort_key` cũ |
| 4 | Đặt ngoài Quyển, khôi phục Quyển 4, rồi hoàn tác lượt đặt ngoài | về Lưu trữ, thuộc Quyển 4 |
| 5 | Đặt ngoài Quyển, dời Chương lên đầu Truyện, rồi hoàn tác | `conflict.state`, không ghi |
| 6 | Hoàn tác hai lần: cùng `op_id`; khác `op_id` | không ghi lần hai; `conflict.state` |
| 7 | Lượt cần hoàn tác không có, là lượt của Chương khác, hoặc không phải `chapter_restore` | `conflict.state`, không ghi |
| 8 | Điểm nối giả ghi lại lời gọi; điểm nối trả lỗi | một `Archived` đúng Chương; không ghi gì |
| 9 | «Khôi phục cả Quyển trước» (khôi phục Quyển, rồi Chương), hoàn tác theo thứ tự ngược: hàm này, rồi `lib_volume_delete` cách lưu trữ cả Quyển | «Bến đợi» ở Lưu trữ **riêng**, các Chương khác đi cùng Quyển, như trước hai lượt |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (`narrative.rs`) và bộ thử. Không migration, không lệnh Tauri, không sửa `n1_vault`.

## Hợp đồng

- `undo_restore_chapter(vault, req: LifecycleReq<ChapterId>, undo_of: OpId, now, hooks)`: `req.op_id` là lượt mới, `undo_of` là `op_id` của lượt khôi phục cần hoàn tác.
- Lượt khôi phục Chương ghi thêm `volume_id` và `sort_key` cũ vào `before` của `structure_op_items`, dạng như `draft_move.rs`. Không thêm trường vào `after`: phép nhận ra lượt gửi lại đang so `after.outside_volume`.
- Lượt hoàn tác ghi `op_kind = 'chapter_archive'`, `undo_of_op_id` trỏ lượt khôi phục.
- `archive_chapter`, `restore_chapter`, `restore_volume` giữ chữ ký và kết quả như nay.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Ngoài miền: hoàn tác lượt khôi phục ghi trước khi có phiếu này (`before` chưa có `volume_id`), hoặc lịch sử cấu trúc đã mất sau khi dựng lại kho từ gói: trả `conflict.state`, không ghi; xóa vĩnh viễn Chương.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Ghi vị trí cũ, hàm hoàn tác
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín ca của Bảng ca đạt. Để thấy ca 1 đỏ trên mã cũ: hoàn tác bằng `archive_chapter`, Chương về ngoài Quyển.
- [x] Các ca của P-A60 vẫn đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #760, duyệt vòng 1 Đạt, CI xanh, gộp `3f066ea` 24/12)

## Không làm

Lệnh Tauri và giao diện Lưu trữ; hoàn tác khôi phục Quyển (đã có cách làm là lưu trữ lại cả Quyển).

## Bàn giao

- **Đã đọc 12/12 mục bước + 7/7 mục phiếu**, Rust 1/1. Đọc thêm thân P-A63 và mô phỏng #757 để đối chiếu ca kề, mẫu PR để bàn giao, các dòng danh mục và DDL N1/N2 cùng schema cau_truc để kiểm mã, khóa và JSON. Tra narrative.rs, tests/narrative.rs, tests.rs để dùng lại luồng ghi và bộ thử, volume.rs để xác định lúc mất Quyển, structure.rs để kiểm biên nhận, archive.rs và core_events.rs để phân biệt các lượt khi sự kiện đã dọn.
- **Đã xong** · Khôi phục ghi vị trí, trạng thái Quyển và số lượt Lưu trữ trong before, giữ nguyên after. Hoàn tác kiểm đúng lượt, vị trí, vòng đời và nhánh, nối Quyển còn tồn tại, Lưu trữ riêng và báo trong một giao dịch. Gửi lại đối chiếu cả lượt đích.
- **Kiểm** · Mã cũ đỏ ca 1, 2, 4–8 và hai ca đổi Quyển giữ khóa, lượt cũ trùng giờ. Ca 3, 9 và mất Quyển hồi quy xanh. Sau sửa 12/12 và P-A60 đạt. Kiểm nhanh hết 900 giây ở cargo test. Chạy đầy đủ riêng đạt 2.106 ca, 4 bỏ qua. fmt, Clippy, SQLite, hợp đồng, mọi check_*.py, app check/lint/format:check đạt. Dùng môi trường Lilikan có sẵn vì setup thiếu sudo.
- **Còn mở** · Theo dõi CI tại PR #760, đặc biệt Tauri Windows B17/B33.
- **Tiêu hao** · 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** · Khi bỏ nhóm xóa Quyển mà khóa giữ nguyên và Chương đang ngoài Quyển, áp bất biến 3 cho cả hai giá trị cờ có đúng không? Khi dời đi rồi trở về đúng khóa và Quyển, hiện cho hoàn tác nếu chưa qua lượt Lưu trữ khác, theo phép so trạng thái của bất biến 2.
