# P-E82 · Trang Truyện theo thiết kế: «Viết tiếp», Quyển trước, mô tả sửa được

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển (bìa).
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu thiết kế 18:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1810-truyen.md), HD-13, HD-16 đến HD-20, HD-22, HD-23. HD-21 đã nằm ở [P-E80](P-E80-mo-man-mot-nhip.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E26](P-E26-noi-viet-tiep.md) đã gộp #1185) ([P-E15](P-E15-sua-hinh-trang-truyen-va-ke.md) đã gộp #1167); **Mở khóa** [P-E83](P-E83-trang-truyen-co-tab-va-menu.md)

## Mục lục đọc

**7 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E82`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 375–503 | 375–503 | 231 |
| 2 | `app/src/lib/features/library/StoryPage.svelte` | dòng 623–683 | 623–683 | 141 |
| 3 | `app/src/lib/features/library/CoverField.svelte` | dòng 62–150 | 62–150 | 175 |
| 4 | `app/src/lib/features/library/library-adapter.ts` | dòng 376–392 | 376–392 | 95 |
| 5 | `app/src/app/LiveResumeCard.svelte` | dòng 1–124 | 1–124 | 420 |
| 6 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 155–166 | 155–166 | 191 |
| 7 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 5438–5444 | 5438–5444 | 258 |

## Mục tiêu

Mở trang Truyện «Mùa gió chướng»: nút chính là «Viết tiếp · Chương 12», bấm là vào đúng con trỏ. Bấm dòng «Thêm mô tả» thì gõ được. Mục Quyển đứng ngay dưới đầu trang; Quyển 25 Chương hiện 10 Chương và «Hiện thêm 15 chương».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Điểm Viết tiếp thuộc Truyện này | «Viết tiếp · Chương 12», mở như thẻ ở Thư viện |
| 2 | Điểm thuộc Truyện khác hoặc chưa có | «Viết tiếp» mở Chương sửa gần nhất của Truyện này |
| 3 | Truyện trống | một khối: câu của A0, «+ Chương 1» là nút chính, «+ Quyển»; không ba câu «chưa có» |
| 4 | Mô tả: bấm sửa, Esc, Enter, xóa trống, lỗi lưu | như ô tên; trống thì hiện «Thêm mô tả» |
| 5 | Quyển có 10, 11, 25 Chương; Truyện chưa chia Quyển có 40 Chương | tối đa 10 rồi «Hiện thêm N chương»; mở thêm rồi đọc lại Truyện thì vẫn mở |
| 6 | Có Quyển và có Chương ngoài Quyển | Quyển, rồi Chương ngoài Quyển, rồi Bản thảo; xếp lại và xen đúng chỗ do [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) |
| 7 | Chưa có Quyển | danh sách Chương lên đầu |
| 8 | Kho chỉ đọc | một dải ở đầu trang, mọi nút ghi mờ, không câu nhỏ cạnh nút |
| 9 | Dời, gom, Hoàn tác một Chương đang nằm sau «Hiện thêm» | focus tới được đúng Chương đó |
| 10 | Đổi tên Quyển ở cửa sổ 360 px, tên dài | ô nhập dùng hết bề ngang còn lại, thấy được chữ đang gõ (sửa thêm sau duyệt #1167) |

## Phạm vi sửa

`app/src/lib/features/library/` (`StoryPage`, `CoverField`, `ChapterList`, `DraftSection`, `library-adapter`), `app/src/app/App.svelte` (điểm Viết tiếp), `app/src/lib/features/structure/` (chỉ thứ tự khối và «Hiện thêm»), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi: `lib_story_update` đã nhận `description`.

## Hợp đồng

- «Chương mới» và «+ Bản thảo» thành nút phụ. Đường mở «Viết tiếp» dùng chung với [P-E26](P-E26-noi-viet-tiep.md), không viết bản thứ hai.
- **Không hiện điều app chưa biết:** bỏ dòng «Thể loại · Chưa chọn» và «Chưa có số chữ» khi lõi trả trống. Có số thì ghi «tiếng», không «chữ».
- Bìa 184 × 276 px ở trang Truyện và trang Quyển; thêm «Sửa lần cuối» từ `updated_utc_ms`, theo lịch máy.
- Kiểu Lưới không đổi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thể loại, số chữ của Truyện (lõi chưa có nguồn); bộ công cụ; tab và ⋯ ([P-E83](P-E83-trang-truyen-co-tab-va-menu.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca. Truyện 520 Chương: trang mở không vẽ quá số Chương đang hiện.
- [ ] Đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gom, dời, đổi nhãn Chương.

## Bàn giao

Điền trước khi mở PR.
