# P-E55 · Viền nút phụ đủ tương phản ở sáu chủ đề

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** mọi màn dùng `Button`.
- **Bản sửa của** Không có. Tách từ lượt duyệt [P-E14](P-E14-sua-hinh-su-co-va-chua-mo-kho.md) (https://github.com/nguyenvanhoang0/Lilikan/pull/1009), câu 2; chủ dự án chốt 29/12 07:07.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E14](P-E14-sua-hinh-su-co-va-chua-mo-kho.md) đã gộp #1009); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E55`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/basic/Button.svelte` | dòng 60–120 | 60–120 | 104 |
| 2 | `app/src/lib/ui/token/tokens.css` | dòng 82–257 | 82–257 | 479 |
| 3 | `app/src/app/IncidentWindow.svelte` | dòng 104–266 | 104–266 | 283 |
| 4 | `app/src/app/VaultGate.svelte` | dòng 269–347 | 269–347 | 161 |

## Mục tiêu

Ở cả sáu chủ đề, tác giả nhìn thấy rõ mép của các nút phụ như «Xem chi tiết», «Hủy», «Mở lại một lần nữa». Hôm nay viền chỉ đạt khoảng 1,3:1 trên nền trắng, chuẩn của app là 3:1.

## Phạm vi sửa

`app/src/lib/ui/basic/Button.svelte`, `app/src/lib/ui/token/tokens.css`, `app/src/app/IncidentBanner.svelte`, `IncidentWindow.svelte`, `IncidentOpening.svelte`, `VaultGate.svelte` (nút riêng của các màn này), bộ thử tương phản và ảnh so sánh nếu có. Chỉ đổi màu viền.

## Hợp đồng

- Nút phụ dùng `--color-control-line`. Token này đã chốt giá trị ở [P-E13](P-E13-sua-hinh-tim-kiem.md), [P-E15](P-E15-sua-hinh-trang-truyen-va-ke.md), [P-E16](P-E16-sua-hinh-cai-dat-du-lieu.md), [P-E17](P-E17-sua-hinh-vung-viet-va-thanh-phan-chung.md); đã có trên `main` thì dùng lại, chưa có thì thêm đúng bảng này:

| Sáng, Theo hệ thống | Giấy ấm | Ngà | Đồng cỏ | Tối |
|---|---|---|---|---|
| `#77857D` | `#7A8274` | `#7A887D` | `#76857B` | `#8C9C92` |

- Đổi **cùng lúc** ở `Button` và nút riêng của màn Sự cố, Chưa mở kho, để hai loại không lệch nhau.
- Khác canvas có chủ ý: ghi Chỗ lệch, để lượt chỉnh hợp canvas sửa theo.
- Nút chính, nút mờ, vòng focus, bề dày viền không đổi.

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; 1.440 và 360 px.
- **Ngoài miền:** ô nhập, menu, dropdown (P-E17); đường kẻ trang trí.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca tương phản: viền nút phụ so với nền liền kề đạt 3:1 ở sáu chủ đề, trên cả nền trang, nền hộp và nền dải cảnh báo; ca này đỏ trước khi sửa.
- [ ] Nút mờ vẫn phân biệt được với nút thường.
- [ ] Không đổi kích thước nút nào (`getBoundingClientRect` trước và sau).
- [ ] Ảnh trước, sau ở thân PR: một hộp, màn Sự cố, màn Chưa mở kho; Sáng và Tối. Không commit ảnh.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên app Windows.

## Không làm

Đổi cỡ, chữ, thứ tự nút.

## Bàn giao

Điền trước khi mở PR.
