# P-F35 · Cài đặt › Dữ liệu: trạng thái sao lưu nói đúng, kể cả khi thu gọn, chỉ đọc hay đọc lỗi

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, sao lưu.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 4:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0410-cai-dat-du-lieu.md), HD-112 (đỏ, TL đã đọc `SettingsPage.svelte` xác nhận) đến HD-121. Thay chốt (e) của P-B26: thẻ thu gọn vẫn hỏi tiến độ. Công tắc mờ kèm lý do dùng phần sửa của [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md) (HD-124). TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 2, 12.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F35`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 101–225 | 101–225 | 431 |
| 2 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 325–373 | 325–373 | 160 |
| 3 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 523–693 | 523–693 | 280 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 1–60 | 1–60 | 422 |

## Mục tiêu

Bấm «Sao lưu ngay» cho «Mùa gió chướng», thu gọn thẻ rồi viết tiếp. Ổ đầy, lượt sao lưu lỗi: ô ở góc dưới đổi thành «Sao lưu lỗi · Mùa gió chướng · ổ đích đầy» ở mọi màn. Nay thu gọn thì màn ghi «Đang sao lưu» mãi, kể cả khi lượt đó đã lỗi.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thu gọn thẻ là ngừng hỏi tiến độ | vẫn hỏi, mỗi 2 giây; xong thì ô và bảng đổi, nút sáng lại; lỗi thì ô ghi chữ và dấu lỗi, bấm mở lại thẻ |
| 1b | Thẻ thu gọn mà một lượt **hỏi tiến độ** bị lỗi | không mở hộp giữa lúc đang viết, hỏi tiếp theo nhịp; ba lượt liền lỗi thì ô ghi «Chưa đọc được tiến độ sao lưu», bấm vào mở thẻ có «Thử lại» gọi thẳng hàm hỏi |
| 2 | Rời Cài đặt khi đang sao lưu | như hàng 1, ở mọi màn |
| 3 | Thẻ ghi «phạm vi này», «Thử lại» xong thì nhảy sang Truyện khác | bốn câu của thẻ có tên phạm vi; nhiều Truyện cùng chờ thì «24 Truyện chờ sao lưu» và nút là «Sao lưu Toàn Thư viện», chạy đúng phạm vi đó (nay chỉ chạy Truyện đầu tiên, xong còn 23); vừa thử lại xong thì thẻ báo đúng Truyện đó trước |
| 4 | Kho chỉ đọc: không dải báo, mọi nút sáng | có dải như nhóm Giao diện; «Sao lưu ngay», «Đổi nơi lưu…», công tắc nhật ký mờ kèm lý do; «Phục hồi…» vẫn bấm được vì tạo kho mới; bộ lệnh mẫu từ chối như lõi |
| 5 | Đọc trạng thái lỗi: đóng hộp xong mất cả thẻ và bảng | thẻ ở chỗ cũ, «Chưa đọc được trạng thái sao lưu», lý do và «Thử lại»; không bật hộp lúc mới mở trang |
| 6 | Đang đọc: chỗ trống, rồi trang nhảy xuống | khung thẻ và vài hàng chờ, `aria-busy`; không nhảy |
| 7 | 25 Truyện là 26 dòng, đẩy «Nơi lưu gói», «Phục hồi» đi xa | bảng hiện Toàn Thư viện, các Truyện đang lỗi hoặc chờ (tối đa năm), rồi «Xem cả 25 Truyện»; tên gọi của nút có tên Truyện |
| 8 | 1.100 px: tiêu đề cột lệch dữ liệu | khớp |
| 9 | Bốn chỗ bấm xong mất focus (HD-119) | nút đang chạy dùng `aria-disabled`; đóng thẻ, đóng hộp thì về nút đã mở; vòng focus của app ở bảng thông tin |
| 10 | Chữ | thanh dưới «Sao lưu hôm nay 11:44», «Chưa sao lưu»; thẻ chưa có gói nói khi nào có gói đầu; công tắc có «Bật», «Tắt»; dòng phụ ở cột trái là «Kho, sao lưu, xuất»; chỉ có một tab thì bỏ thanh tab |

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/settings-general/vi.json` (một dòng), `app/src/app/` (truyền trạng thái chỉ đọc, ô ở góc dưới), `app/src/lib/bridge/` (bộ lệnh mẫu), `app/src/lib/i18n/vi.json`, `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép) và tệp sinh, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Chu kỳ hỏi khi thu gọn là tham số mới ở nhóm `[goi]`, 2.000 ms, `thu`, nguồn «TL 30/12, P-F35». Thẻ đang mở giữ 500 ms. Cửa sổ thu nhỏ thì thôi hỏi, trở lại thì hỏi ngay một lượt.
- Hai ca đang giữ chốt cũ (`backup-settings.spec.js`, `backup-b28.spec.js`, ca thu gọn thì ngừng hỏi) đổi kỳ vọng; kể tên ở Bàn giao.
- [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md) (#1322) sửa thanh trạng thái của Soạn thảo, [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) sửa nơi lưu mặc định, P-A92 thêm lượt sao lưu Toàn Thư viện: bên gộp sau lấy `main`.
- Hàng 7: B4 chưa nói khi có nhiều Truyện, ghi Chỗ lệch bản sao. Ba dòng số đo cuối của HD-121 thuộc thành phần chung: không đổi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 200 Truyện.
- **Ngoài miền:** «Hoạt động trên máy», «Thống kê sử dụng», dựng lại chỉ mục, «Mở thư mục kho» (chưa có lệnh; không thuộc bản đầu, TL 30/12).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng đạt; hàng 1 đến 6 có ca đỏ trước khi sửa, hàng 1 có cả lượt xong và lượt lỗi.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách sao lưu.

## Bàn giao

Điền trước khi mở PR.
