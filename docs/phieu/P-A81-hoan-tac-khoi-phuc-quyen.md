# P-A81 · Hoàn tác được lượt khôi phục một Quyển

- **Tạo lúc** 2026-12-29 01:10 (UTC+07:00)
- **Ảnh hưởng đến** trang Lưu trữ ([P-E20](P-E20-noi-trang-luu-tru.md)).
- **Bản sửa của** Không có. Tách từ mô phỏng [#1024](https://github.com/nguyenvanhoang0/Lilikan/pull/1024), câu 1 (TL 29/12). TL sửa theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 2 và 10.  TL sửa tiếp theo mô phỏng [#1049](https://github.com/nguyenvanhoang0/Lilikan/pull/1049); lỗi mất chữ khi Quyển vào Lưu trữ tách sang [P-A82](P-A82-luu-chu-khi-quyen-vao-luu-tru.md). Vòng 2 [#1057](https://github.com/nguyenvanhoang0/Lilikan/pull/1057).

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Mô phỏng** #1057 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md) đã gộp); **Mở khóa** nút Hoàn tác của Quyển ở trang Lưu trữ (dự kiến)

## Mục lục đọc

**9 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A81`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 28–127 | 28–127 | 344 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 150–300 | 150–300 | 433 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 225–345 | 225–345 | 361 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 58–125 | 58–125 | 312 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 305–400 | 305–400 | 291 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 443–506 | 443–506 | 223 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 417–480 | 417–480 | 278 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 11–82 | 11–82 | 319 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 227–257 | 227–257 | 185 |

## Mục tiêu

Khôi phục Quyển 2 cùng ba Chương từ Lưu trữ, bấm Hoàn tác: Quyển và đúng ba Chương đó về lại Lưu trữ trong một lượt, và khôi phục lần nữa vẫn được. Hôm nay chỉ có `lib_volume_delete`; Quyển đã rỗng thì lệnh đó xóa hẳn Quyển.

## Bất biến

1. **Hoàn tác không bao giờ xóa.** Không gọi `purge_empty_volume` ở bất cứ nhánh nào.
2. **Trả đúng tập của lượt khôi phục:** Quyển và các mục lượt đó đã đưa về. Chương **hoặc bản thảo** thêm vào Quyển sau lượt khôi phục làm hoàn tác bị từ chối, không bị kéo theo; cảnh dự kiến và ý tưởng thì không chặn. Mục vẫn thuộc Quyển nhưng đã vào Lưu trữ riêng từ trước thì bỏ qua khi so; tác giả khôi phục riêng nó thì tính là thêm vào.
3. **Chỉ lượt mới nhất và khi chưa đổi:** lượt được hoàn tác phải là lượt khôi phục mới nhất của Quyển; so thứ tự Chương với Chương, bản thảo với bản thảo, không so chuỗi khóa; các mục còn đang dùng, còn ở đúng Quyển, đúng thứ tự với nhau như lúc vừa khôi phục. Lượt khôi phục Quyển nay ghi thêm Quyển và khóa thứ tự của từng mục vào `structure_op_items`; lượt cũ chưa có ảnh này: `conflict.state`. Khác thì `conflict.state`, không ghi.
4. **Một giao dịch,** có biên nhận trỏ `undo_of_op_id`, báo mô-đun khác như lượt Lưu trữ thường.
5. **Gửi lại** cùng `op_id`: kết quả cũ; khác đích hoàn tác: `conflict.state`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho, khôi phục lần nữa | như Mục tiêu; số Chương 4, 5, 6 |
| 2 | Khôi phục, dời hết Chương ra, Hoàn tác | `conflict.state`; Quyển còn, đang dùng |
| 3 | Khôi phục Quyển rỗng (có trong Lưu trữ từ trước), Hoàn tác | về Lưu trữ, không bị xóa |
| 4 | Thêm một Chương mới vào Quyển rồi Hoàn tác | `conflict.state` |
| 5 | Đổi thứ tự hai Chương trong Quyển | `conflict.state` |
| 6 | Quyển có bản thảo; sau khi khôi phục, tác giả thêm một cảnh dự kiến và một ý tưởng vào Quyển rồi Hoàn tác | bản thảo đi cùng; cảnh, ý tưởng về Truyện và ở lại đó, như [P-A32](P-A32-diem-noi-vong-doi-quyen.md) |
| 7 | Màn lưu chữ đang gõ của một Chương trong Quyển, rồi Hoàn tác, rồi khôi phục lại | hoàn tác được; đủ chữ |
| 8 | Gửi lại; gửi lại với đích khác | kết quả cũ; `conflict.state` |
| 9 | `vault_archive` với Quyển mà không có `undo_of_op_id` | `input.invalid`, trường `object_id`, như nay |
| 10 | Điểm nối của mô-đun lỗi | quay lui cả lượt |
| 11 | Khôi phục lần một, lưu trữ lại, khôi phục lần hai, Hoàn tác lượt **một** | `conflict.state` |
| 12 | Một Chương vào Lưu trữ riêng từ trước, vẫn thuộc Quyển; Hoàn tác | được; Chương đó giữ nguyên trạng thái |
| 13 | Thêm một bản thảo vào Quyển rồi Hoàn tác | `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (nhánh `volume` ở `archive_commands.rs`, hàm hoàn tác ở `narrative.rs`) và bộ thử; `src-tauri/src/library.rs` chỉ chỗ gọi `vault_archive`, và bộ thử qua IPC. Không migration, không lệnh mới, không đổi `Req`, `Res`.

## Hợp đồng

- `vault_archive { object_id: <Quyển>, op_id, undo_of_op_id }` nhận thêm loại `volume` **chỉ khi** có `undo_of_op_id`.
- `apply` trong `narrative.rs` nhận thêm danh sách điểm nối của Quyển (nay chỉ nhận điểm nối mạch kể); gọi `move_placements` với `Archive` cho cảnh, ý tưởng.
- Lượt mới nhất xét như `require_unchanged_restore` của bản thảo, không nghĩ cách thứ hai. Trong `apply`, nhánh Quyển phải rẽ trước khối kiểm `chapter_placements`.
- Dùng lại đường ghi nhật ký cấu trúc và mạch kể của `undo_restore_chapter`, không viết đường thứ hai.
- `vault_archive` nhận thêm danh sách điểm nối của Quyển; adapter truyền `TimelineVolumeLifecycle`, `IdeaVolumeLifecycle` như `lib_volume_delete`. Thiếu hai điểm nối này thì cảnh dự kiến trỏ vào Quyển đang ở Lưu trữ.
- `lib_volume_delete` giữ nguyên hành vi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Quyển 300 Chương.
- **Ngoài miền:** bản thảo trong Quyển đang có khung giữ quyền sửa (cho qua như `lib_volume_delete`; màn lưu trước); lượt khôi phục có từ trước bản này; thao tác khác trong Quyển ngoài các ca đã nêu; đang gõ dở lúc Quyển vào Lưu trữ ([P-A82](P-A82-luu-chu-khi-quyen-vao-luu-tru.md)); giao diện.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Nhánh hoàn tác cho Quyển
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; bộ thử Lưu trữ, khôi phục sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1069 đã duyệt Đạt.

## Không làm

Nút Hoàn tác ở màn (khi phiếu này gộp trước [P-E20](P-E20-noi-trang-luu-tru.md) thì P-E20 nối luôn; gộp sau thì TL mở phiếu nhỏ); xóa vĩnh viễn.

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm: `volume_undo.rs`, `chapter_moves.rs` dòng 350–440 (ai đang đọc `structure_op_items`); điểm nối Quyển của M1, M4 (điều kiện khi `Archive`); `n1_vault/archive.rs` phần còn lại (gửi lại, sự kiện).
- **Đã xong:** `vault_archive` nhận Quyển khi có `undo_of_op_id` và đưa Quyển cùng đúng các mục của lượt khôi phục về Lưu trữ.
  - Lượt khôi phục Quyển ghi thêm một dòng cho mỗi Chương, bản thảo (Quyển, khóa thứ tự), và dấu `items_recorded` ở dòng của Quyển. Nhờ dấu này, lượt cũ và lượt hoàn tác xóa Quyển bị từ chối, kể cả khi Quyển rỗng.
  - Khi hoàn tác, dãy Chương và dãy bản thảo đang dùng phải khớp ảnh; so thứ tự, không so khóa.
  - Phép «lượt mới nhất» tách thành `require_latest_restore`, bản thảo và Quyển dùng chung. Hành vi của bản thảo không đổi.
  - `lib_volume_delete` và `vault_archive` ở adapter dùng chung hằng `VOLUME_HOOKS`.
- **Kiểm:** 15 ca ở `undo_volume.rs`, một ca IPC (ca 6, 7) với Timeline và Ý tưởng thật. Đã cài thử 18 lỗi riêng lẻ, lỗi nào cũng có ca bắt; bảng ở thân PR. `cargo test` chạy bằng root có ba ca `p_c13_round_*` của N5 đỏ vì root ghi được tệp chỉ đọc; chạy bằng người dùng thường thì đạt. `fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, `check_*.py` đạt. Quyển 300 Chương: khôi phục 14 ms, hoàn tác 14 ms (bản debug, một lượt).
- **Còn mở:** nút Hoàn tác của Quyển ở trang Lưu trữ ([P-E20](P-E20-noi-trang-luu-tru.md)). `volume.rs` chỉ đổi tầm nhìn của `archive_children`; #938 cũng sửa tệp này.
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (không chặn):

1. Mô tả `vault_archive` ở `lenh_nen_v0.toml` chưa nhắc Quyển. Tệp ngoài Phạm vi sửa nên tôi để nguyên. Đề xuất thêm: «Quyển chỉ nhận khi hoàn tác lượt khôi phục».
2. Một Chương của lượt vào Lưu trữ riêng rồi được khôi phục riêng, về đúng chỗ: tôi cho hoàn tác Quyển, như mô phỏng vòng 2. Có đúng ý phiếu không?

**Câu hỏi cho chủ dự án:** không có.

**Đóng phiếu (TL, 29/12):** PR #1069 đã gộp vào `main` qua PR ghép #1143. TL trả lời: câu 2 đúng ý phiếu; mô tả `vault_archive` vào PR danh mục kế.
