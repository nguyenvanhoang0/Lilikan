# P-F03 · Dọn Soạn thảo: câu báo chỉ đọc, F6 đủ vùng, thanh nổi khi tìm, viền, cỡ chữ đầu trang

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md), HD-38, HD-41 (tên nút), HD-42, HD-43, HD-45, HD-46.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F03`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/DocPane.svelte` | dòng 575–605 | 575–605 | 70 |
| 2 | `app/src/lib/editor/FormatBar.svelte` | dòng 130–165 | 130–165 | 149 |
| 3 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 180–240 | 180–240 | 209 |
| 4 | `app/src/lib/features/scene-forms/SceneLayer.svelte` | dòng 92–112 | 92–112 | 61 |
| 5 | `app/src/app/StudioPage.svelte` | dòng 1545–1585 | 1545–1585 | 65 |
| 6 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 57–66 | 57–66 | 164 |

## Mục tiêu

Mỗi hàng dưới đây hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Kho chỉ đọc: chữ nhỏ ở góc, đọc như thể khung khác sửa được | dải `loi.vault.read_only` như các trang khác |
| 2 | Nút định dạng mờ, chú giải vẫn là «Đậm (Ctrl+B)» | thêm lý do: kho chỉ đọc, hoặc quyền sửa đang ở khung khác; nút vẫn nhận focus |
| 3 | F6, Shift+F6 chỉ qua tab, thanh định dạng, vùng viết | qua đủ thanh điều hướng, tab, thanh định dạng, từng khung, cột công cụ, thanh trạng thái; vùng không hiện thì bỏ qua |
| 4 | Bôi chữ rồi Ctrl+F: thanh nổi còn nằm trên bài, che chỗ khớp | ẩn khi thanh Tìm mở hoặc focus rời vùng viết và rời thanh nổi |
| 5 | Viền «Kiểu đoạn» và ô Tìm nhạt | `--color-control-line` |
| 6 | «← Thư viện» 16 px, to hơn tên Chương | không lớn hơn cỡ chữ thân |
| 7 | ⋯ tên «Thao tác Chương» cả khi mở bản thảo | «Lệnh của tài liệu» |

## Phạm vi sửa

`app/src/app/` (`DocPane`, `StudioPage`), `app/src/lib/editor/` (`FormatBar`, `FindBar`), `app/src/lib/features/studio-tabs/StudioTabs.svelte`, `app/src/lib/features/scene-forms/SceneLayer.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thêm lệnh vào ⋯ ([P-F05](P-F05-menu-tai-lieu-du-lenh.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảy hàng đạt; hàng 1, 2, 3, 4 có ca đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thứ tự nút trên thanh định dạng.

## Bàn giao

Điền trước khi mở PR.
