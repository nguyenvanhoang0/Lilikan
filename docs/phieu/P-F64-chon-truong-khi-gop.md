# P-F64 · Hộp Gộp hồ sơ: chọn trường khi hai bên khác nhau

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. Tách 30/12 từ [P-E30](P-E30-noi-gop-ho-so-wiki.md) theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md), mục 8; thiết kế F7 mục 3 (HD-164). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K22](P-K22-gop-ho-so-giu-du-truong.md), [P-E30](P-E30-noi-gop-ho-so-wiki.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F64`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-usage/MergeDialog.svelte` | dòng 1–149 | 1–149 | 354 |
| 2 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 185–202 | 185–202 | 763 |

## Mục tiêu

Gộp «Ông lái đò» vào «Ông Sáu»: hộp kể Nghề sẽ được bổ sung, còn Tuổi khác nhau, 58 và 61, thì chọn một ngay tại đó rồi mới gộp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | nhóm «Bổ sung» chỉ đọc; nhóm «Khác nhau» mỗi trường hai lựa chọn kèm tên hồ sơ, trường nào cũng có thêm «Giữ cả hai» |
| 2 | Còn trường chưa chọn | nút Gộp mờ, ghi «Còn 2 trường chưa chọn»; bấm thì tới trường đầu tiên chưa chọn |
| 3 | «Đổi bên giữ lại» | lựa chọn giữ theo giá trị, không theo bên |
| 4 | Không có trường nào khác nhau | không hiện nhóm này, gộp được ngay |
| 5 | 40 trường khác nhau; giá trị dài | nhóm cuộn riêng, có «Lấy hết của «Ông Sáu»»; giá trị cắt ba dòng, bấm thì mở đủ |
| 6 | Hồ sơ đổi trong lúc hộp mở | xem trước lại, lựa chọn của trường không đổi còn nguyên |

## Phạm vi sửa

`app/src/lib/features/wiki-usage/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Danh sách trường lấy từ `wiki_merge_preview`; giao diện không tự so.
- Tóm tắt, ảnh đại diện nằm cùng nhóm này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** sửa giá trị ngay trong hộp.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Điểm độ khớp.

## Bàn giao

Điền trước khi mở PR.
