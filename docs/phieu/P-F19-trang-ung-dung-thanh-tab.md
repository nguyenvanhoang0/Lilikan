# P-F19 · Tìm kiếm và Cài đặt mở được thành tab trong Soạn thảo

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Tìm kiếm, Cài đặt.
- **Bản sửa của** Không có. Tách 29/12 từ Phần 2 của [P-F10](P-F10-tab-va-khung-noi-ro-trang-thai.md) theo mô phỏng [#1267](https://github.com/nguyenvanhoang0/Lilikan/pull/1267): kiểu `embedded` sẵn có không phủ màn Cài đặt thật. Nguồn: A1.2 #99. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 7. Thêm ca 4b theo mô phỏng [#1321](https://github.com/nguyenvanhoang0/Lilikan/pull/1321). TL sửa 31/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0330.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) ([P-F10](P-F10-tab-va-khung-noi-ro-trang-thai.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F19`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 713–738 | 713–738 | 68 |
| 2 | `app/src/lib/features/studio-tabs/sources.ts` | dòng 1–39 | 1–39 | 268 |
| 3 | `app/src/lib/features/settings-general/SettingsGeneral.svelte` | dòng 100–160 | 100–160 | 172 |
| 4 | `app/src/app/App.svelte` | dòng 589–618 | 589–618 | 123 |
| 5 | `app/src/app/App.svelte` | dòng 1687–1731 | 1687–1731 | 199 |
| 6 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 108–109 | 108–109 | 241 |

## Mục tiêu

Đang viết Chương 80, bấm ＋ › Tìm kiếm: tab Tìm kiếm mở cạnh. Bấm một kết quả thì mở ở Soạn thảo. Quay lại tab viết, con trỏ và Hoàn tác của Chương 80 còn nguyên, không qua cổng rời trang.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím, ở 1.100 và 1.440 px | như Mục tiêu, Hoàn tác của Chương 80 còn |
| 2 | Mở lại Tìm kiếm khi đã có tab đó | tới tab đó; mỗi trang nhiều nhất một tab |
| 3 | Đóng tab Tìm kiếm rồi mở lại | câu tìm và kết quả còn như khi rời trang nay |
| 4 | Đổi chủ đề trong tab Cài đặt | thấy ngay ở tab viết |
| 4b | Đổi phông, cỡ chữ trong tab Cài đặt khi Chương đang mở | đổi ngay, kể cả độ dài Chương dự kiến ở thanh trạng thái; con trỏ và Hoàn tác còn nguyên |
| 4c | Tìm «sao lưu» trong tab Cài đặt ([P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md) ca 1) | kết quả của nhóm Dữ liệu vẫn hiện, kèm «Mở ở trang Cài đặt»; bấm thì qua cổng rời trang rồi tới đúng dòng; Lùi về đúng tab, con trỏ còn nguyên. Bên gộp sau nối |
| 5 | Việc sao lưu đang chạy mà đóng tab Cài đặt | thẻ việc không mất |
| 6 | Kho chỉ đọc | đọc được, nút ghi mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/lib/features/settings-general/`, `app/src/lib/features/settings/`, `app/src/lib/features/search/` (chỉ cách nhúng), `app/src/app/` (`App`, `StudioPage`), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Trang ứng dụng có thành phần thật: nay `StudioTabs` chỉ vẽ chỗ trống, `StudioPageEntry` không mang thành phần.
- `SettingsGeneral` thêm `embedded`: bỏ tiêu đề lớn và nút quay lại.
- **Nhóm Dữ liệu trong tab chỉ có liên kết sang trang Cài đặt:** phục hồi, đổi kho phải qua cổng kết phiên, và thẻ việc nền do `App` giữ.
- **Không đủ chỗ cho hai khung** (1.100 px): kết quả mở từ tab Tìm kiếm thì mở ở **tab mới, chỉ đọc** (`openFrameInNewTab`, A1.2 #116), không thay Chương đang viết. Trang Tìm kiếm riêng giữ bảng chọn chỗ của [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md).
- Kết quả mở từ tab, khi đủ chỗ, theo luật chọn chỗ của [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md). `openSearchResult` nay thoát ngay khi không ở trang Tìm kiếm.
- Lối vào ở thanh điều hướng giữ nguyên. Hai lối còn lại của #99 (nút «Mở thành tab» trên trang, thiết lập `ui.page_target`) **hoãn, không bỏ**.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Wiki, Timeline thành tab ([P-E49](P-E49-cong-cu-o-khung-phu.md), [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md)); nhớ tab qua lần mở app ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5 đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nội dung hai trang.

## Bàn giao

Điền trước khi mở PR.
