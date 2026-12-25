# P-A66 · Xóa và Lưu trữ Quyển còn bản thảo: bản thảo đi theo, hoàn tác được

- **Tạo lúc** 2026-12-24 23:50 (UTC+07:00)
- **Ảnh hưởng đến** `lib_volume_delete`, hoàn tác xóa Quyển, khôi phục Quyển; [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md); phiếu nối màn Lưu trữ (dự kiến).
- **Bản sửa của** Không có. Đặc tả 09 mục «Xóa, lưu trữ Quyển và đánh số» (02/12) và A1.2 #118 (24/12) nói mọi nội dung về cấp Truyện, còn lõi trả `conflict.state` khi Quyển có bản thảo. Chủ dự án đồng ý theo thiết kế 24/12 23:42.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N2) · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md), [P-A63](P-A63-hoan-tac-dat-chuong-ngoai-quyen.md) đã gộp); **Mở khóa** phiếu nối màn Lưu trữ (dự kiến)

## Mục lục đọc

**7 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A66`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 224–425 | 224–425 | 685 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 36–247 | 36–247 | 644 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–99 | 1–99 | 411 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 165–215 | 165–215 | 120 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 60–110 | 60–110 | 224 |
| 6 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 5–16 | 5–16 | 58 |
| 7 | `docs/phieu/P-A60-luu-tru-chuong-va-bao-mo-dun.md` | dòng 37–46 | 37–46 | 288 |


## Mục tiêu

Quyển 3 «Ra cửa sông» có Chương 28–31 và bản thảo «Ghi chép cửa sông». **Xóa Quyển, giữ nội dung:** bốn Chương thành Chương ngoài Quyển, bản thảo về Bản thảo của Truyện, đọc lại đủ chữ và lịch sử. Hoàn tác: Quyển 3 trở lại với cả năm mục.

**Lưu trữ cả Quyển:** Quyển, bốn Chương và bản thảo cùng vào Lưu trữ; khôi phục Quyển thì cả năm về đúng chỗ.

Hiện cả hai cách đều bị từ chối chỉ vì có một bản thảo.

## Bất biến

1. **Bản thảo không mất.** Sau mỗi lượt, mọi bản thảo của Quyển hoặc ở cấp Truyện, hoặc ở Lưu trữ cùng Quyển. ID, phiên bản, mốc, neo và điểm Viết tiếp giữ nguyên; `updated_utc_ms` không đổi.
2. **Một lượt.** Bản thảo, Chương và Quyển đổi trong cùng giao dịch và cùng mục lịch sử cấu trúc; lỗi giữa chừng thì không gì đổi.
3. **Xóa Quyển** đặt `volume_id` của bản thảo về trống, giữ `sort_key`, ở **mọi** nhánh có đặt nó trong Quyển, như Chương.
4. **Hoàn tác xóa** chỉ đưa về Quyển những bản thảo chưa bị dời tiếp, chưa thành Chương và chưa xóa vĩnh viễn; mục khác giữ chỗ hiện tại, không làm hỏng cả lượt.
5. **Lưu trữ cả Quyển** đưa bản thảo đang dùng vào cùng nhóm Lưu trữ. Bản thảo đã Lưu trữ **riêng** từ trước giữ nhóm của nó, và vẫn thuộc Quyển.
6. **Khôi phục Quyển** trả đúng các mục của nhóm; bản thảo Lưu trữ riêng vẫn ở Lưu trữ. Khôi phục riêng một bản thảo đi cùng Quyển bị từ chối như Chương.
7. **Quyển rỗng** là không Chương, không bản thảo (kể cả ở Lưu trữ), không cảnh dự kiến. Quyển chỉ có bản thảo mà Lưu trữ thì vào Lưu trữ, không bị xóa hẳn.
8. **Mạch kể không đổi vì bản thảo.** Không gọi điểm báo mạch kể khi lượt chỉ có bản thảo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, cả hai cách, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Quyển chỉ có một bản thảo: xóa; Lưu trữ | bản thảo về Truyện; cả Quyển vào Lưu trữ |
| 3 | Bản thảo ở hai nhánh, cùng Quyển: xóa | trống ở cả hai nhánh |
| 4 | Bản thảo cũng đặt ở chỗ khác trong nhánh khác: Lưu trữ | `conflict.state`, không ghi, như Chương |
| 5 | Xóa, rồi dời bản thảo sang Quyển 2, rồi Hoàn tác | Quyển 3 về cùng Chương; bản thảo ở Quyển 2 |
| 6 | Xóa, tạo Chương từ bản thảo, rồi Hoàn tác | Quyển 3 về; Chương mới giữ chỗ |
| 7 | Xóa, dời bản thảo đi rồi về lại cấp Truyện, Hoàn tác | bản thảo ở cấp Truyện (đã dời tiếp) |
| 8 | Bản thảo đã Lưu trữ riêng: Lưu trữ Quyển, khôi phục Quyển, khôi phục bản thảo | bản thảo về lại Quyển 3 ở bước cuối |
| 9 | Bản thảo đã Lưu trữ riêng: **xóa** Quyển, khôi phục bản thảo | về cấp Truyện |
| 10 | Khôi phục riêng bản thảo đi cùng Quyển | `conflict.state` như Chương đi cùng Quyển |
| 11 | Đang giữ quyền sửa bản thảo khi xóa Quyển, rồi lưu tiếp | lưu được, cùng Doc |
| 12 | Gửi lại cùng `op_id` ở xóa, Lưu trữ, Hoàn tác | cùng kết quả, không ghi thêm |
| 13 | Chèn lỗi sau khi đổi bản thảo, trước khi xóa Quyển | không gì đổi |
| 14 | Sao lưu lúc Quyển và bản thảo ở Lưu trữ, phục hồi, khôi phục Quyển | đủ mục, đúng chỗ |
| 15 | Quyển không có bản thảo | như trước phiếu |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử của nó; ca hiện có đòi `conflict.state` khi Quyển còn bản thảo thì đổi kỳ vọng. Không migration, không lệnh Tauri mới, không đổi kiểu `lib_volume_delete`.

## Hợp đồng

- Bỏ phép chặn `has_docs`. Bản thảo ghi vào `structure_op_items` theo khuôn của Chương (`object_kind` của Doc, `before` và `after` có `context_id`, `volume_id`, `sort_key`).
- Mọi đường dời bản thảo ở N2 (dời, tạo Chương, đưa vào Truyện) gọi `invalidate_volume_undo_placement` như Chương, để Bất biến 4 phát hiện được.
- `archive_children` trả thêm bản thảo. Nếu N1 chưa cho Doc vào nhóm Lưu trữ theo cách này thì nêu trong kế hoạch, không tự mở phạm vi sang N1.
- [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md) cũng chạm `volume_undo.rs`, `volume_lifecycle.rs`; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05; Quyển tới 500 bản thảo.
- **Ngoài miền:** xóa vĩnh viễn Quyển; lệnh Lưu trữ riêng một bản thảo (bộ thử dựng bằng N1); tư liệu đính kèm Quyển.

## Tiến độ

- [ ] Kế hoạch: bất biến → ca đỏ
- [ ] Xóa và hoàn tác
- [ ] Lưu trữ và khôi phục
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười lăm ca của Bảng ca đạt; mọi ca trừ 15 đỏ trước khi sửa.
- [ ] Bộ thử của P-A32, P-A60, P-A63 đạt, chỉ đổi ca nêu ở Phạm vi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện (P-B80 và phiếu nối); Gom Chương; đổi cách xếp danh sách bản thảo.

## Bàn giao
