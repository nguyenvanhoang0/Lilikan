# P-G51 · Trang treo thật thì có cứu được không: đo trên WebView2, không được thì dựng lại cửa sổ

- **Tạo lúc** 2026-12-31 08:00 (UTC+07:00)
- **Ảnh hưởng đến** vỏ Tauri, màn sự cố.
- **Bản sửa của** Không có. Câu 1 của lượt duyệt [#1556](https://github.com/nguyenvanhoang0/Lilikan/pull/1556) (P-G42): trên Chromium 159, trang chạy vòng lặp vô hạn không hồi sau `Page.reload`; bộ thử của P-G42 dùng sự kiện giả nên không thấy. TL sửa 1/1 theo mô phỏng [#1750](https://github.com/nguyenvanhoang0/Lilikan/pull/1750). TL sửa 1/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N6) · **Mô phỏng** #1750 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G42](P-G42-giao-dien-khong-dung-duoc-tu-mo-lai.md) đã gộp #1556); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G51`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/window_recovery.rs` | dòng 280–350 | 280–350 | 196 |
| 2 | `docs/phieu/P-G42-giao-dien-khong-dung-duoc-tu-mo-lai.md` | dòng 24–70 | 24–70 | 828 |
| 3 | `docs/phieu/P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md` | dòng 24–60 | 24–60 | 1.195 |
| 4 | `src-tauri/src/window_recovery/windows.rs` | dòng 185–260 | 185–260 | 233 |
| 5 | `src-tauri/src/window_recovery/activation.rs` | dòng 455–485 | 455–485 | 92 |
| 6 | `src-tauri/src/tests/incident.rs` | dòng 120–200 | 120–200 | 251 |

## Mục tiêu

Một trang kẹt trong vòng lặp vô hạn: Lilikan tự mở lại giao diện trong mức chờ của P-G42, chữ đã lưu còn nguyên, bản nháp chưa lưu theo đường cứu sẵn có. Không cần tác giả tắt app trong Trình quản lý Tác vụ.

## Bất biến

1. Không mất thêm chữ nào so với đường tải lại của P-G42.
2. Mỗi lượt treo chỉ có một đường cứu chạy; đếm lượt và hạn thử như P-G42.
3. Trang chỉ bận lâu (dưới mức chờ) không bị dựng lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đo trên CI Windows với WebView2 thật: trang chạy `for (;;) {}`, gọi `Reload()` | ghi số đo vào Bàn giao: có hồi không, sau bao lâu |
| 2 | Ca 1 không hồi | đổi sang dựng lại cửa sổ (`Action::Recreate`), giữ kích thước, vị trí; mở lại đúng màn (Hợp đồng) |
| 3 | «Mở lại giao diện» ở hộp của [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) khi trang treo thật | cùng đường cứu, bấm là hồi; vẫn **không** tính vào số lượt tải lại, như P-B17. Phải bật cờ đang thay cửa sổ, nếu không app thoát khi cửa sổ cũ bị hủy |
| 4 | Treo lại ngay sau khi dựng lại | hộp sự cố như P-G42, không lặp mãi; nút ở hộp đi **cùng đường cứu** của ca 2 và mở trang Thư viện thay cho địa chỉ cũ, phòng khi chính trang đó gây treo |
| 4b | Đường cứu là kết thúc tiến trình hiển thị rồi tải lại | sự kiện «sập» do chính app gây ra không tính thành một lượt nữa |
| 5 | Đang ghi dở một lượt lưu lúc dựng lại | lõi ghi xong; trang mới đọc đúng bản đã lưu |

## Phạm vi sửa

`src-tauri/src/window_recovery.rs`, `src-tauri/src/window_recovery/`, `src-tauri/src/webview2/` và bộ thử; bộ thử Windows ở `src-tauri/src/tests/incident.rs`. Không giao diện, không hợp đồng.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Ca 1 làm trước; nếu `Reload()` cứu được thì chỉ giữ ca đo làm ca hồi quy, đóng phiếu ở đó.
- **Giữ màn đang mở:** đọc địa chỉ của cửa sổ (`url()` của Tauri, do tiến trình trình duyệt trả) ngay trước khi hủy, dựng lại ở địa chỉ đó. Đọc không được trong một giây thì mở trang đầu, có thẻ Viết tiếp. Không thêm mã `unsafe` cho việc này.
- Ca 1 chạy trên CI Windows bằng trang `data:` như `tests/incident.rs` đang làm, không cần dựng `app/dist`.
- Kết thúc tiến trình hiển thị rồi tải lại cũng là một cách (đo ở lượt duyệt: 1,1 giây trên Chromium): chọn cách nào nêu số đo.

## Miền hỗ trợ

- Trong miền: MHT-01, MHT-06; Windows 10, 11.
- **Ngoài miền:** treo của chính lõi Rust.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca 1, 3 chạy với trang treo thật trên WebView2, không dùng sự kiện giả.
- [x] Bộ thử của P-G42, P-B17 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1857 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Tìm nguyên nhân trang treo.

## Bàn giao

- **Đã đọc:** 6/6. Đọc thêm: `hang.rs`, `windows/`, `window_state.rs`.
- **Số đo ca 1** (WebView2 ở CI Windows, commit 0e86f38b): `Reload()` không cứu được trang `for (;;) {}`, chờ 30 giây vẫn kẹt. Cửa sổ mới hồi sau 0,3 đến 0,9 giây; từ lúc báo treo tới lúc hồi 33,2 giây, đúng hạn P-G42. Hai đường cũ chỉ gọi `Reload()`, nên suy ra ca 2 đến 5 đỏ trên mã cũ, chưa chạy riêng.
- **Đã làm**
  - Treo thật (tự mở lại) và nút «Mở lại giao diện» của P-B17 cùng dựng lại cửa sổ, ở địa chỉ đọc bằng `url()` trước khi hủy, hạn một giây. Nút không tính lượt.
  - Treo hết lượt thì ra hộp sự cố; nút ở hộp dựng cửa sổ mới ở trang Thư viện.
  - Trang đã hồi lúc hộp còn mở (trả lời muộn) thì nút ở cả hai hộp tải lại như trước, để trang kịp lưu chữ vừa gõ (bất biến 1). Cửa sổ đang thu nhỏ thì cửa sổ thay cũng thu nhỏ.
  - Sập (không phải treo) giữ nguyên đường tải lại của P-B16.
- **Bộ thử:** `windows/stuck_page_tests.rs`, ca 1 đến 5 với trang treo thật, chỉ chạy trên Windows; ca 2, 4, 5 tự phát tín hiệu báo treo. Các ca chạy lần lượt: năm trang kẹt cùng lúc làm nghẽn máy CI. Ca đơn vị ở `hang.rs`, `activation.rs`. Ca 4b không áp dụng: không kết thúc tiến trình hiển thị.
- **Bộ thử cũ đổi kỳ vọng:** ba ca treo của P-G42 nhận «dựng lại cửa sổ» thay cho «tải lại»; `b17_second_launch_times_out_a_webview_that_holds_its_reply` chờ cửa sổ thay, vẫn kiểm không tính lượt.
- **Tiến trình trình duyệt thoát** vẫn mở trang đầu như P-B16 (TL trả lời 1/1).
- **Khác với tải lại:** cửa sổ mới không còn `sessionStorage`, nên vị trí cuộn không giữ, và dải «lần trước bị đóng đột ngột» có thể hiện lại một lần.
- **Ngoài Phạm vi sửa:** `src-tauri/src/tests/reopen/` (bộ thử P-B17).
- **Còn chờ:** Người kiểm.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** trang treo mà không ai bấm hay gõ thì WebView2 không báo «không phản hồi» trong 30 giây đo được, nên lượt tự mở lại có thể không bắt đầu; có cần phiếu để app tự hỏi định kỳ không? Chưa đo khi có gõ phím.

**Đóng phiếu (TL, 2/1):** PR #1857 đã gộp vào `main` qua PR ghép #1949. Trang treo thật thì dựng lại được; ca không ai bấm đo ở P-C30.
