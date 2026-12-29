# P-E74 · Đầu trang Thư viện theo thiết kế: «Viết tiếp» là chính, menu ⋯, chỉ đọc rõ ràng

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu thiết kế 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1710-thu-vien.md), HD-03 đến HD-07, HD-10; mục HD-04 ghép với thẻ Viết tiếp của [P-E26](P-E26-noi-viet-tiep.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E18](P-E18-sua-hinh-khung-cua-so.md) đã gộp #1176); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E74`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 222–297 | 222–297 | 142 |
| 2 | `app/src/app/LiveResumeCard.svelte` | dòng 1–124 | 1–124 | 420 |
| 3 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–97 | 1–97 | 467 |
| 4 | `docs/thiet-ke/bang/B1-Thu-vien.dc.html` | dòng 150–166 | 150–166 | 184 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4980–4984 | 4980–4984 | 246 |
| 6 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 161–173 | 161–173 | 273 |
| 7 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 363–375 | 363–375 | 230 |

## Mục tiêu

Mở Thư viện ở 1.440 × 900: hàng tiêu đề có «Viết tiếp», «Tạo nháp» và ⋯; «+ Tạo Truyện» nằm ở đầu khu Truyện; Kệ bắt đầu cao hơn. Kho chỉ đọc thì có một dải báo và mọi nút ghi đều mờ.

## Phạm vi sửa

`app/src/lib/features/library/LibraryPage.svelte`, `NewDraftButton`, `LoadError.svelte`; `app/src/app/LiveResumeCard.svelte`, `App.svelte` (chỗ ghép); `app/src/lib/shell/LibraryGroups.svelte`; `features/archive/register.ts` (chỉ `order`); `app/src/lib/i18n/vi.json`; `app/tests/library.spec.js`, `feature-views.spec.js` (ca thứ tự tab); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- **Nút** cùng hàng với tiêu đề, bên phải. Có điểm viết tiếp thì «Viết tiếp» là nút chính, dùng đúng đường mở của P-E26; chưa có thì «Tạo nháp» là nút chính. «+ Tạo Truyện» là nút không viền ở đầu khu Truyện; tên nút này dùng thống nhất ở mọi câu. Kho trống giữ như P-B59.
- **Menu ⋯:** «Sao lưu, phục hồi…» mở Cài đặt › Dữ liệu; «Nhập gói…» chỉ hiện khi màn của [P-E28](P-E28-noi-man-nhap-goi.md) đã đăng ký. «Xây dựng thế giới…» và «Chế độ xem…» chưa làm: tạo Truyện mà không bắt có Chương đã có sẵn ở «+ Tạo Truyện»; ghi Chỗ lệch.
- **Chỉ đọc:** một dải `loi.vault.read_only` ở đầu trang thay câu nhỏ cạnh nút; «+ Tạo Truyện», «Tạo nháp» mờ cùng điều kiện. «Mỗi trang» lưu ở kho nên giữ khóa.
- **Tab:** Lưu trữ đứng cuối, sau một vạch ngăn. Dải tab dính dưới dải khung khi cuộn; tab nhận focus không bị che.
- `vault.locked` khi đang ở Thư viện: nút «Mở lại kho» thay «Thử lại», gọi `vault_open` với đúng kho đó. Không dựng được tình huống này trên kho thật thì ghi ở Bàn giao.

## Miền hỗ trợ

- Trong miền: 1.100 và 1.440 px, cửa sổ cao 600 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** nút «Bố cục Thư viện»; kiểu xem.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ở 1.440 × 900 có dải nhắc sao lưu: thứ tự nút và chỗ đặt như B1; focus đi theo thứ tự nhìn thấy.
- [ ] `?vault=read-only`: một dải, không nút ghi nào bấm được, không hai câu khác nhau cho một chuyện.
- [ ] Cửa sổ cao 600 px, tab Wiki, cuộn tới cuối: dải tab còn thấy và đổi được tab.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thẻ và tìm Truyện ([P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md)).

## Bàn giao

Điền trước khi mở PR.
