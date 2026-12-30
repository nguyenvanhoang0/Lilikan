# P-F23 · Cửa sổ mở đủ rộng, nhớ cỡ và chỗ đứng của lần trước

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** cửa sổ chính.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 0:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0010-khung-app.md), mục «Cần xem trên Windows»: `tauri.conf.json` không đặt cỡ, nên mặc định của Tauri là 800 × 600 và lần nào mở cũng vậy. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 2. TL chốt 30/12 theo mô phỏng vòng 2 [#1443](https://github.com/nguyenvanhoang0/Lilikan/pull/1443).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** Cửa sổ · **Mô phỏng** #1443 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F23`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/tauri.conf.json` | dòng 1–20 | 1–20 | 54 |
| 2 | `src-tauri/src/window_recovery/windows.rs` | dòng 1–60 | 1–60 | 167 |
| 3 | `src-tauri/src/window_recovery/activation.rs` | dòng 330–350 | 330–350 | 76 |
| 4 | `src-tauri/src/window_recovery/incident_window.rs` | dòng 40–80 | 40–80 | 128 |
| 5 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 20–45 | 20–45 | 420 |
| 6 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 47–54 | 47–54 | 185 |
| 7 | `src-tauri/src/window_recovery/windows.rs` | dòng 123–233 | 123–233 | 292 |
| 8 | `src-tauri/src/main.rs` | dòng 303–378 | 303–378 | 228 |
| 9 | `src-tauri/src/window_recovery.rs` | dòng 365–479 | 365–479 | 294 |
| 10 | `src-tauri/src/tests/reopen/fixture.rs` | dòng 281–307 | 281–307 | 66 |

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
| 7 | Đang thu xuống thanh tác vụ thì đóng | nhớ cỡ thường gần nhất, không nhớ cỡ 0 hay tọa độ âm lớn |
| 7b | Đang ghép cạnh màn hình thì đóng | mở lại đúng cỡ và chỗ đang ghép: Tauri không cho biết đang ghép cạnh hay tự kéo, và app không dùng `unsafe` |
| 8 | Tệp nhớ hỏng, thiếu, không ghi được | mở như lần đầu, không lỗi, không chặn việc đóng |
| 9 | WebView2 sập, trang tải lại hay cửa sổ dựng lại (`recreate`); lần mở thứ hai của app | cửa sổ không đổi cỡ, không nhảy chỗ |

## Phạm vi sửa

`src-tauri/tauri.conf.json`, `src-tauri/src/` (một mô-đun mới, chỗ dựng cửa sổ chính, đường đóng), bộ thử adapter; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (bốn tham số ở Hợp đồng, phiếu cho phép). Không chạm lõi, không thêm thư viện.

## Hợp đồng

- Tham số nhóm `[cua_so]`, `thu`: `mo_lan_dau_rong = 1280`, `mo_lan_dau_cao = 800`, `nho_nhat_rong = 800`, `nho_nhat_cao = 620` (A1.2 #54), đơn vị `px` lô-gic.
- Nhớ theo máy, trong thư mục dữ liệu của app, không theo kho: phải có trước khi mở kho, và không đi theo sao lưu.
- Cửa sổ dựng ẩn, đặt cỡ xong mới hiện, để không nháy. Ghi lúc đóng và khi ngừng đổi cỡ, không ghi mỗi điểm ảnh.
- Phép tính «cỡ và chỗ nào hợp lệ với các màn hình đang có» là hàm thuần, thử được trên Linux, có ca 1.280 × 672 và 1.093 × 566. Cỡ thường không bao giờ lớn hơn vùng làm việc.
- Cửa sổ Sự cố giữ cỡ như nay. Các mốc điều hướng đang đo ở #1275 không đổi thứ tự.
- **Áp cỡ rồi mới hiện** ở `main.rs`, sau `setup_desktop`, và ở `recreate` trước `show()`. Không đặt trong `setup_desktop`: `tests/reopen/fixture.rs` tự dựng cửa sổ phóng to rồi gọi hàm đó.
- `tauri.conf.json` đặt `visible: false`; **không** ghi cứng `minWidth`, `minHeight` (ca 6).
- Tệp `window-state.json` ở `app_local_data_dir`, ghi tệp tạm rồi đổi tên. Lưu cỡ và chỗ lô-gic, tỉ lệ và tên màn hình, cờ phóng to. Ghi khi ngừng đổi 500 ms (hằng có tên) và ở `CloseRequested`: `exit_after_incident` thoát tiến trình mà không qua `RunEvent::Exit`.

## Miền hỗ trợ

- Trong miền: Windows 11, một và hai màn hình, tỉ lệ 100, 125, 150%.
- **Ngoài miền:** nhiều cửa sổ chính; nhớ cỡ riêng cho từng Truyện.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 6 đỏ trước khi sửa, thử bằng hàm thuần cùng phép kiểm `tauri.conf.json` và tham số (CI Linux không mở cửa sổ thật). Ca 2, 5, 7, 8 thử ở hàm thuần.
- [ ] **Người kiểm:** ca 3, 4, 5, 9 trên máy Windows có hai màn hình.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1486 đã duyệt Đạt.

## Không làm

Bố cục khung trong Soạn thảo ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)).

## Bàn giao

PR [#1486](https://github.com/nguyenvanhoang0/Lilikan/pull/1486). Đã đọc 10/10; đọc thêm mã Tauri, `tao` (cách đặt cỡ, phóng to, viền bóng trên Windows) vì không có API nào nói rõ thứ tự.

**Kết quả.** Mô-đun mới `window_state`: `placement.rs` là phép tính thuần, `window_state.rs` nối Tauri và tệp `window-state.json`. `main.rs` áp cỡ rồi hiện; `recreate` nhớ trước khi hủy, áp lại trước `show()`; đóng cửa sổ và ngừng đổi 500 ms thì ghi.

**Đã chọn, phiếu chưa nói:**

- Chỗ đứng tính từ góc vùng làm việc của màn hình đã nhớ, là góc vùng vẽ (không tính viền bóng). Rút màn hình phụ thì sang màn hình chính ở vị trí tương ứng.
- Cửa sổ cố ý để lấn mép vẫn đứng nguyên nếu còn nắm được dải tiêu đề (ít nhất một ô nút 46 px, A19); đổi tỉ lệ hay phải thu cỡ thì kéo hẳn vào trong.
- Phóng to ở màn hình nào thì mở lại phóng to ở màn hình đó.
- Dời sang màn hình thấp hơn thì mức nhỏ nhất tính lại theo màn hình ấy.

**Sau duyệt vòng 1** (Đạt, một mục Nên sửa): đổi cỡ rồi phóng to hay thu nhỏ trong 500 ms thì vẫn nhớ cỡ vừa đổi; nhớ trong bộ nhớ ngay khi có sự kiện, ghi tệp vẫn chờ yên. Tái hiện bằng app thật trong Xvfb: trước 1.280 × 800, sau 1.000 × 700. Gợi ý thử ca 9 trong fixture thay cửa sổ: để lại, #1275 đang sửa các tệp đó.

**Kiểm.** 13 bộ thử `f23_*`; 7 đỏ khi `place`, `minimum` và `tauri.conf.json` trả hành vi cũ (800 × 600, không nhớ, không ẩn): ca 1 đến 6. Ca 7, 8 là phần mới, không có mã cũ để đỏ. App thật trong Xvfb (Linux, một màn hình): ca 1, 3, 4, 6 đúng. `clippy` đích `x86_64-pc-windows-gnu` sạch. `cargo test`: ba ca `p_c13_*` chỉ mục chỉ đọc đỏ vì phiên chạy bằng root, xanh khi chạy bằng người dùng thường.

**Chưa kiểm, cần Windows:** ca 9 và ca 5 với hai màn hình khác tỉ lệ (Windows báo đổi tỉ lệ cho cửa sổ còn ẩn), nháy lúc mở phóng to.

**Câu hỏi cho TL:** Không có.

**Tiêu hao:** 1 phiên; không đọc được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1486 đã gộp vào `main` qua PR ghép #1572. Hàng 9 trong fixture làm sau #1275. Người kiểm: ca 3, 4, 5, 9 trên máy Windows hai màn hình.
