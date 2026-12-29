# P-E66 · Xóa Quyển trên kho thật: dời Chương ra Truyện hay lưu trữ cả Quyển

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Quyển.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1163](https://github.com/nguyenvanhoang0/Lilikan/pull/1163). Lệnh đã đủ từ lâu, chưa phiếu nào nối màn.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E33](P-E33-luu-tru-tu-trang-truyen.md) (⋯ của Quyển, hộp Lưu trữ) ([P-B80](P-B80-luu-tru-xoa-khoi-phuc.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E66`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/archive/UngroupDialog.svelte` | dòng 1–90 | 1–90 | 279 |
| 2 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 72–86 | 72–86 | 194 |
| 3 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 44–52 | 44–52 | 224 |

## Mục tiêu

Ở trang Quyển 2, tác giả bấm ⋯ › Xóa Quyển…. Hộp hỏi: dời năm Chương ra Truyện, hay lưu trữ cả Quyển. Chọn dời: Quyển 2 mất, năm Chương về cuối khối ngoài Quyển, thông báo có Hoàn tác.

## Phạm vi sửa

`app/src/lib/features/archive/`, `features/library/VolumePage.svelte` (một mục menu), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Lệnh `lib_volume_delete` với chế độ tác giả chọn; Hoàn tác bằng `lib_volume_delete_undo`, riêng nhánh lưu trữ thì `vault_restore` như bảng của [P-E33](P-E33-luu-tru-tu-trang-truyen.md).
- Hộp theo `UngroupDialog`; số Chương đọc bằng `vault_archive_preview`. Quyển trống: hỏi một câu, xóa hẳn, có Hoàn tác.
- Chọn lưu trữ thì mở hộp Lưu trữ; Hủy ở hộp đó thì **đóng hẳn** (chốt 25/12).
- Bản thảo của Quyển đi theo như chốt 24/12. Hai ô chọn của [P-T21](P-T21-thiet-ke-chinh-hop-sau-moi-lo.md) (PR #849) chưa làm.
- Xóa xong về trang Truyện, tiêu điểm vào khối vừa nhận Chương.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; Quyển 1.000 Chương.
- **Ngoài miền:** xóa Chương, xóa vĩnh viễn.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu và nhánh lưu trữ qua lệnh thật; Hoàn tác cả hai, Chương về đúng Quyển, đúng thứ tự.
- [ ] Hoàn tác khi Quyển khác đã đổi: có câu báo. Hết hạn chờ rồi bấm lại: thành công.
- [ ] Kho chỉ đọc: mục mờ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Xóa Chương.

## Bàn giao

Điền trước khi mở PR.
