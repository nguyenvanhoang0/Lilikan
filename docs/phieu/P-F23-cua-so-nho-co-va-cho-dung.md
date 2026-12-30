# P-F23 · Cửa sổ mở đủ rộng, nhớ cỡ và chỗ đứng của lần trước

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** cửa sổ chính.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 0:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0010-khung-app.md), mục «Cần xem trên Windows»: `tauri.conf.json` không đặt cỡ, nên mặc định của Tauri là 800 × 600 và lần nào mở cũng vậy. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 2.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** Cửa sổ · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F23`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/tauri.conf.json` | dòng 1–20 | 1–20 | 52 |
| 2 | `src-tauri/src/window_recovery/windows.rs` | dòng 1–60 | 1–60 | 167 |
| 3 | `src-tauri/src/window_recovery/activation.rs` | dòng 330–350 | 330–350 | 76 |
| 4 | `src-tauri/src/window_recovery/incident_window.rs` | dòng 40–80 | 40–80 | 128 |
| 5 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 20–45 | 20–45 | 420 |
| 6 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 47–54 | 47–54 | 264 |

## Mục tiêu

Lần đầu mở app, cửa sổ đủ rộng để thấy thanh điều hướng có nhãn và hai khung ở Soạn thảo. Tác giả kéo rộng ra, đóng, mở lại: cửa sổ đúng cỡ, đúng chỗ, còn phóng to nếu lúc đóng đang phóng to.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lần đầu mở, màn hình 1.920 × 1.080 | 1.280 × 800, giữa màn hình |
| 2 | Lần đầu mở, vùng làm việc nhỏ hơn 1.280 × 800 (1.920 × 1.080 ở 150% còn 1.280 × 672) | phóng to; Thu gọn thì ra 1.280 × 800 thu lại cho vừa vùng làm việc |
| 3 | Đổi cỡ, dời chỗ, đóng, mở lại | như lúc đóng |
| 4 | Đang phóng to thì đóng | mở lại phóng to; Thu gọn thì về cỡ thường của lần trước |
| 5 | Rút màn hình phụ đang chứa cửa sổ, hoặc đổi tỉ lệ 100 thành 150% | cửa sổ nằm trong một màn hình đang có, dải tiêu đề với tới được |
| 6 | Kéo nhỏ hết cỡ; vùng làm việc 1.093 × 566 (1.366 × 768 ở 125%) | dừng ở 800 × 620; mức nhỏ nhất là số nhỏ hơn giữa 800 × 620 và vùng làm việc |
| 7 | Đang thu xuống thanh tác vụ, đang ghép cạnh, thì đóng | nhớ cỡ thường gần nhất, không nhớ cỡ 0 hay tọa độ âm lớn |
| 8 | Tệp nhớ hỏng, thiếu, không ghi được | mở như lần đầu, không lỗi, không chặn việc đóng |
| 9 | WebView2 sập, trang tải lại; lần mở thứ hai của app | cửa sổ không đổi cỡ, không nhảy chỗ |

## Phạm vi sửa

`src-tauri/tauri.conf.json`, `src-tauri/src/` (một mô-đun mới, chỗ dựng cửa sổ chính, đường đóng), bộ thử adapter; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (bốn tham số ở Hợp đồng, phiếu cho phép). Không chạm lõi, không thêm thư viện.

## Hợp đồng

- Tham số nhóm `[cua_so]`, `thu`: `mo_lan_dau_rong = 1280`, `mo_lan_dau_cao = 800`, `nho_nhat_rong = 800`, `nho_nhat_cao = 620` (A1.2 #54), đơn vị `px` lô-gic.
- Nhớ theo máy, trong thư mục dữ liệu của app, không theo kho: phải có trước khi mở kho, và không đi theo sao lưu.
- Cửa sổ dựng ẩn, đặt cỡ xong mới hiện, để không nháy. Ghi lúc đóng và khi ngừng đổi cỡ, không ghi mỗi điểm ảnh.
- Phép tính «cỡ và chỗ nào hợp lệ với các màn hình đang có» là hàm thuần, thử được trên Linux, có ca 1.280 × 672 và 1.093 × 566. Cỡ thường không bao giờ lớn hơn vùng làm việc.
- Cửa sổ Sự cố giữ cỡ như nay. Các mốc điều hướng đang đo ở #1275 không đổi thứ tự.

## Miền hỗ trợ

- Trong miền: Windows 11, một và hai màn hình, tỉ lệ 100, 125, 150%.
- **Ngoài miền:** nhiều cửa sổ chính; nhớ cỡ riêng cho từng Truyện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 6 đỏ trước khi sửa. Ca 2, 5, 7, 8 thử ở hàm thuần.
- [ ] **Người kiểm:** ca 3, 4, 5 trên máy Windows có hai màn hình.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bố cục khung trong Soạn thảo ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)).

## Bàn giao

Điền trước khi mở PR.
