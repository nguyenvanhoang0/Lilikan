# P-A60 · Lưu trữ, khôi phục Chương và Quyển, báo mô-đun khi mạch kể đổi

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** dữ kiện theo mốc (phần báo dời mốc của 9-3), lượt mệnh đề mất cảnh (8C-4), màn [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md) khi nối lệnh thật.
- **Bản sửa của** Không có. Lõi mới Lưu trữ được Quyển, chưa có hàm Lưu trữ một Chương hay khôi phục Quyển đã Lưu trữ, và chưa báo cho M6, M7 khi Chương dời; chủ dự án đồng ý 23/12 09:24. Sửa 23/12 (TL) theo mô phỏng #639, chủ dự án đồng ý 14:01: Hạng Cơ chế, giữ chữ ký hàm xóa Quyển, luật khôi phục Chương Lưu trữ cùng Quyển, cách so mạch kể. Sửa 23/12 (TL) theo mô phỏng [#675](https://github.com/nguyenvanhoang0/Lilikan/pull/675), chủ dự án đồng ý 19:04: `undo_of_op_id` sau phục hồi, chỉ báo Chương thật sự đổi trạng thái, `context_id` ở ba hàm mới, kiểm gửi lại.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Mô phỏng** #675 đã duyệt 23/12 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A03](P-A03-cau-truc-thu-vien.md) đã gộp); **Mở khóa** phần báo của 9-3, 8C-4 (Kế hoạch đợt 4), phiếu nối màn Lưu trữ (dự kiến)

## Mục lục đọc

**16 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A60`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 279–355 | 279–355 | 286 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 150–171 | 150–171 | 79 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 236–281 | 236–281 | 131 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 343–371 | 343–371 | 132 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 12–78 | 12–78 | 269 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 57–120 | 57–120 | 321 |
| 7 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 104–125 | 104–125 | 133 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 403–463 | 403–463 | 278 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/storage.rs` | dòng 131–166 | 131–166 | 107 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 40–137 | 40–137 | 301 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 226–261 | 226–261 | 130 |
| 12 | `crates/lilikan-core/src/foundation/n2_library/tests/volume.rs` | dòng 195–248 | 195–248 | 135 |
| 13 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 172–235 | 172–235 | 219 |
| 14 | `crates/lilikan-core/src/foundation/n2_library/structure.rs` | dòng 24–78 | 24–78 | 160 |
| 15 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 272–298 | 272–298 | 74 |
| 16 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 339–363 | 339–363 | 96 |

## Mục tiêu

Tác giả Lưu trữ Chương 13: Chương rời mạch kể, Chương 14 thành 13, bản văn và phiên bản còn nguyên. Khôi phục thì Chương về đúng chỗ cũ, số trở lại. Lưu trữ cả Quyển 2 rồi khôi phục cũng vậy. Mỗi lần mạch kể đổi, mô-đun đã đăng ký được gọi ngay trong cùng giao dịch, biết Chương nào dời, Lưu trữ hay trở lại.

## Bất biến

1. **Giữ chỗ.** Lưu trữ không đổi `sort_key`, `volume_id`, Doc, revision hay neo. Khôi phục trả Chương về đúng vị trí cũ so với các Chương còn lại.
2. **Chương ở hai nhánh.** Chương còn được kể ở nhánh khác: `conflict.state`, không ghi, như Lưu trữ Quyển hiện nay. Với một Chương, so theo ngữ cảnh khác (`other.context_id`), không chép điều kiện `other.volume_id` của `archive_children`.
3. **Khôi phục Chương khi Quyển của nó đang ở Lưu trữ:** mặc định `conflict.state`; bên gọi cho `outside_volume = true` thì đặt ngoài Quyển, giữ `sort_key`. Chỉ áp cho Chương đã Lưu trữ **riêng** trước đó. Chương vào Lưu trữ **cùng** Quyển chỉ về qua khôi phục Quyển (luật N1: khôi phục đi từ gốc của lượt), gọi riêng thì luôn `conflict.state`. Quyển đang dùng thì cờ bị bỏ qua, Chương về đúng chỗ trong Quyển.
4. **Khôi phục Quyển trả đúng lượt đó.** Chương đã Lưu trữ riêng trước lượt Lưu trữ Quyển vẫn ở Lưu trữ. Hồ sơ, ý tưởng, cảnh đã dời về Truyện lúc Lưu trữ Quyển thì ở lại Truyện.
5. **Báo trong giao dịch, sau khi ghi.** Điểm nối thấy trạng thái mới; lỗi của điểm nối quay lui cả lượt. Danh sách rỗng thì mọi hàm chạy như hiện nay.
6. **Chỉ báo khi mạch kể thật sự đổi.** Gửi lại cùng `op_id`, dời về đúng chỗ cũ, xóa Quyển chỉ gỡ nhóm (thứ tự giữ nguyên), dời chỉ đổi Quyển: không gọi. So **dãy `chapter_id` đang hoạt động** trước và sau, không so `sort_key`: dời về đúng chỗ cũ vẫn sinh khóa mới.
7. **Lõi không đóng khung đang viết.** Bên gọi kết phiên trước, như Lưu trữ Quyển hiện nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Lưu trữ Chương 13, dời Chương 14 lên đầu, khôi phục 13 | 13 đứng sau 12, số tính lại đúng |
| 3 | Chương có ở nhánh phụ | `conflict.state`, không ghi |
| 4 | Lưu trữ Chương 5, rồi Quyển chứa nó; khôi phục Quyển | Quyển và các Chương khác về, Chương 5 vẫn ở Lưu trữ |
| 5 | Chương Lưu trữ riêng, rồi Quyển Lưu trữ; khôi phục Chương, không và có `outside_volume` | `conflict.state`; về Truyện, ngoài Quyển |
| 5b | Chương Lưu trữ cùng Quyển; khôi phục riêng, có `outside_volume` | `conflict.state`, không ghi |
| 6 | Khôi phục Chương sau khi Quyển của nó đã xóa | về ngoài Quyển |
| 7 | Điểm nối giả ghi lại lời gọi: dời, Lưu trữ, khôi phục Chương; Lưu trữ, khôi phục Quyển | mỗi lượt một lời gọi, đúng loại và đúng tập Chương |
| 8 | Các trường hợp ở Bất biến 6 | không lời gọi nào |
| 9 | Điểm nối trả lỗi | không hàng, sự kiện hay lịch sử nào được ghi |
| 10 | Tìm chữ chỉ có ở Chương đã Lưu trữ | không ra; khôi phục và bắt kịp chỉ mục thì ra |
| 11 | Sao lưu rồi phục hồi Truyện có Chương đang Lưu trữ | vẫn ở Lưu trữ; khôi phục đúng chỗ |
| 12 | Gửi lại cùng `op_id` ở bốn lượt; gửi lại với Truyện, loại lượt hoặc `outside_volume` khác | không ghi lần hai; `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử. Không migration: `structure_ops.op_kind` đã có `chapter_archive`, `chapter_restore`, `volume_restore`. Không lệnh Tauri, không sửa mô-đun. #622 (P-A59) đã gộp, `chapter.rs` ngắn đi: làm trên `main` mới nhất.

## Hợp đồng

- `archive_chapter`, `restore_chapter(…, outside_volume)`, `restore_volume`: nhận `op_id`, `story_id`, `context_id: Option<ContextId>` (trống là ngữ cảnh chính, như `LibVolumeDeleteReq`), ID, `now`, danh sách điểm nối; đi qua `archive`, `restore` của N1 và ghi `structure_ops` như Lưu trữ Quyển.
- `NarrativeChangeHook { fn apply(&self, tx, &NarrativeChange) -> Result<(), AppError> }`; `NarrativeChange` có `op_id`, `story_id`, `context_id`, `now` và `kind`: `Moved(chapter_id)`, `Archived(Vec<ChapterId>)`, `Restored(Vec<ChapterId>)`. Hai danh sách chỉ gồm Chương **thật sự đổi trạng thái** trong lượt đó, theo thứ tự kể `(sort_key, chapter_id)`; danh sách rỗng thì không gọi. `archive_children` trả cả Chương đã Lưu trữ riêng, nên lọc `lifecycle = 'active'` trước, không truyền thẳng.
- `lib_chapter_move_with_hooks`; thêm `lib_volume_delete_with_narrative_hooks` nhận cả hai danh sách. `lib_volume_delete_with_hooks` **giữ chữ ký** và gọi hàm mới với danh sách rỗng, vì M1, M4 và adapter đang gọi nó.
- **`structure_ops`:** khôi phục Quyển từ Lưu trữ dùng `op_kind` `volume_restore` như hoàn tác xóa Quyển; `undo_of_op_id` trỏ lượt `volume_archive`, `chapter_archive` tương ứng **khi lượt đó có trong `structure_ops`**, không có thì để `NULL`: gói sao lưu không mang `structure_ops`, nên sau phục hồi (ca 11) ghi thẳng sẽ vỡ khóa ngoại. `archive_ops.undo_of_op_id` của N1 vẫn luôn đúng. Gọi ở nhánh phụ: `conflict.state`, như Lưu trữ Quyển.
- **Gửi lại:** N1 chỉ so `op_kind`, gốc và lý do. N2 kiểm thêm Truyện, `structure_ops.op_kind`, lượt Lưu trữ mà `restore_volume` hoàn tác (tránh nhận nhầm `op_id` của `undo_volume_delete`) và `outside_volume`; lệch thì `conflict.state`.
- Kiểu mới không derive `TS`. Mã mới nên ở tệp riêng, `chapter.rs` đã hơn 460 dòng.
- Phiếu nối lệnh sau dùng `vault_archive`, `vault_restore` đã có trong danh mục, không thêm tên lệnh.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Truyện 3.000 Chương. Ngoài miền: xóa vĩnh viễn Chương.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [ ] Lưu trữ, khôi phục
- [ ] Điểm nối, Bàn giao

## Nghiệm thu

- [ ] Mười ba ca của Bảng ca đạt, đỏ trước khi sửa. Hồi quy, xanh sẵn: phần N1 của ca 4, ca 5b, vị trí ở ca 6, vế «không ra» của ca 10.
- [ ] Ca cũ của N2, M1, M4 về vòng đời Quyển vẫn đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Báo khi cảnh dời hoặc Lưu trữ (phiếu M4 sau, cùng khuôn); việc Cần gắn lại của M6, M7; hộp xem trước mục đi kèm; giao diện.

## Bàn giao
