# P-A81 · Hoàn tác được lượt khôi phục một Quyển

- **Tạo lúc** 2026-12-29 01:10 (UTC+07:00)
- **Ảnh hưởng đến** trang Lưu trữ ([P-E20](P-E20-noi-trang-luu-tru.md)).
- **Bản sửa của** Không có. Tách từ mô phỏng [#1024](https://github.com/nguyenvanhoang0/Lilikan/pull/1024), câu 1 (TL 29/12). TL sửa theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 2 và 10. 

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md) đã gộp); **Mở khóa** nút Hoàn tác của Quyển ở trang Lưu trữ (dự kiến)

## Mục lục đọc

**4 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A81`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 28–127 | 28–127 | 344 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 150–300 | 150–300 | 433 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 225–345 | 225–345 | 361 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 58–125 | 58–125 | 312 |

## Mục tiêu

Khôi phục Quyển 2 cùng ba Chương từ Lưu trữ, bấm Hoàn tác: Quyển và đúng ba Chương đó về lại Lưu trữ trong một lượt, và khôi phục lần nữa vẫn được. Hôm nay chỉ có `lib_volume_delete`; Quyển đã rỗng thì lệnh đó xóa hẳn Quyển.

## Bất biến

1. **Hoàn tác không bao giờ xóa.** Không gọi `purge_empty_volume` ở bất cứ nhánh nào.
2. **Trả đúng tập của lượt khôi phục:** Quyển và các mục lượt đó đã đưa về. Chương thêm vào Quyển sau lượt khôi phục làm hoàn tác bị từ chối, không bị kéo theo.
3. **Chỉ khi chưa đổi:** các mục còn đang dùng, còn ở đúng Quyển, đúng thứ tự với nhau như lúc vừa khôi phục. Lượt khôi phục Quyển nay ghi thêm Quyển và khóa thứ tự của từng mục vào `structure_op_items`; lượt cũ chưa có ảnh này: `conflict.state`. Khác thì `conflict.state`, không ghi.
4. **Một giao dịch,** có biên nhận trỏ `undo_of_op_id`, báo mô-đun khác như lượt Lưu trữ thường.
5. **Gửi lại** cùng `op_id`: kết quả cũ; khác đích hoàn tác: `conflict.state`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho, khôi phục lần nữa | như Mục tiêu; số Chương 4, 5, 6 |
| 2 | Khôi phục, dời hết Chương ra, Hoàn tác | `conflict.state`; Quyển còn, đang dùng |
| 3 | Khôi phục Quyển rỗng (có trong Lưu trữ từ trước), Hoàn tác | về Lưu trữ, không bị xóa |
| 4 | Thêm một Chương mới vào Quyển rồi Hoàn tác | `conflict.state` |
| 5 | Đổi thứ tự hai Chương trong Quyển; dời cả Quyển | `conflict.state` cả hai |
| 6 | Quyển có bản thảo; sau khi khôi phục, tác giả thêm một cảnh dự kiến và một ý tưởng vào Quyển rồi Hoàn tác | bản thảo đi cùng; cảnh, ý tưởng về Truyện và ở lại đó, như [P-A32](P-A32-diem-noi-vong-doi-quyen.md) |
| 7 | Đang soạn một Chương của Quyển, có chữ chưa lưu | hoàn tác được như Lưu trữ Quyển thường; chữ đang gõ vẫn lưu vào đúng Doc |
| 8 | Gửi lại; gửi lại với đích khác | kết quả cũ; `conflict.state` |
| 9 | `vault_archive` với Quyển mà không có `undo_of_op_id` | `input.invalid`, trường `object_id`, như nay |
| 10 | Điểm nối của mô-đun lỗi | quay lui cả lượt |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (nhánh `volume` ở `archive_commands.rs`, hàm hoàn tác ở `narrative.rs`) và bộ thử; `src-tauri/src/library.rs` chỉ chỗ gọi `vault_archive`, và bộ thử qua IPC. Không migration, không lệnh mới, không đổi `Req`, `Res`.

## Hợp đồng

- `vault_archive { object_id: <Quyển>, op_id, undo_of_op_id }` nhận thêm loại `volume` **chỉ khi** có `undo_of_op_id`.
- Dùng lại đường ghi nhật ký cấu trúc và mạch kể của `undo_restore_chapter`, không viết đường thứ hai.
- `vault_archive` nhận thêm danh sách điểm nối của Quyển; adapter truyền `TimelineVolumeLifecycle`, `IdeaVolumeLifecycle` như `lib_volume_delete`. Thiếu hai điểm nối này thì cảnh dự kiến trỏ vào Quyển đang ở Lưu trữ.
- `lib_volume_delete` giữ nguyên hành vi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Quyển 300 Chương.
- **Ngoài miền:** hoàn tác sau khi đã có thao tác khác trong Quyển; giao diện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Nhánh hoàn tác cho Quyển
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; bộ thử Lưu trữ, khôi phục sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút Hoàn tác ở màn (khi phiếu này gộp trước [P-E20](P-E20-noi-trang-luu-tru.md) thì P-E20 nối luôn; gộp sau thì TL mở phiếu nhỏ); xóa vĩnh viễn.

## Bàn giao

Điền trước khi mở PR.
