# P-E97 · Ngồi mãi ở trang viết cũng được sao lưu: ngừng gõ 10 phút

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu tự động.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 19:55, câu 1 của [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md). Thêm một lúc chạy vào Bất biến 2 của [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md). TL sửa 30/12 theo mô phỏng [#1332](https://github.com/nguyenvanhoang0/Lilikan/pull/1332). TL chốt 30/12 theo mô phỏng vòng 2 [#1343](https://github.com/nguyenvanhoang0/Lilikan/pull/1343).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1343 đã duyệt 30/12 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G15](P-G15-ngung-go-chi-giu-ban-moi-nhat-trong-ngay.md) ([P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**7 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E97`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/automatic.rs` | dòng 1–510 | 1–510 | 1.977 |
| 2 | `docs/phieu/P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md` | dòng 36–60 | 36–60 | 748 |
| 3 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 28–46 | 28–46 | 620 |
| 4 | `src-tauri/src/state.rs` | dòng 41–133 | 41–133 | 317 |
| 5 | `src-tauri/src/state.rs` | dòng 249–309 | 249–309 | 215 |
| 6 | `src-tauri/src/editor.rs` | dòng 213–262 | 213–262 | 223 |
| 7 | `src-tauri/src/journal/worker.rs` | dòng 285–345 | 285–345 | 270 |

## Mục tiêu

Tác giả để app mở ở Chương 12 ba ngày liền, mỗi tối viết một lúc rồi gập máy. Mỗi tối, 10 phút sau chữ cuối, Truyện được sao lưu trong nền. Nay chỉ rời trang viết mới sao lưu, nên ba ngày đó không có bản nào.

## Bất biến

1. Bất biến khác của P-B61 giữ nguyên: sau khi lưu bền, không giữ cửa sổ, không chặn gõ, lượt tay chen được, chưa có nơi lưu thì không chạy và không hỏi.
2. **Chỉ chạy khi còn phần chưa sao lưu,** và mỗi lần ngừng gõ chỉ chạy một lượt.
3. Gõ lại giữa lúc đang sao lưu: lượt đó chạy tiếp trên mốc đã chụp, chữ mới chờ lần ngừng kế; độ trễ lưu không đổi thấy được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Viết, ngừng 10 phút | một thế hệ mới của Truyện |
| 2 | Ngừng 9 phút rồi gõ tiếp | chưa chạy, tính lại từ chữ cuối |
| 3 | Để yên 3 giờ sau lượt đó | không chạy thêm |
| 4 | Chỉ mở đọc, không sửa | không chạy |
| 5 | Sửa Truyện A rồi đổi sang Truyện B trong Soạn thảo, ngừng | cả A và B, lần lượt |
| 7 | Máy ngủ khi mới ngừng 3 phút, dậy sau 8 giờ | một lượt trong vòng 10 phút sau khi dậy, không dồn |
| 8 | Lượt lưu cuối đang lỗi | không sao lưu, tới khi lưu được |
| 8b | Nơi lưu đang mất lúc tới hạn | thẻ sao lưu hiện lỗi, không hộp thoại; **phần đó vẫn tính là chưa sao lưu**; hẹn giờ không tự chạy lại |
| 8c | Như 8b, cắm lại ổ rồi rời trang viết, hoặc gõ tiếp rồi ngừng | được sao lưu, như nay (mô phỏng: `take_written` lấy hết tập vừa viết nên mất lượt này) |
| 9 | Rời trang viết đúng lúc lượt này đang chạy | không chạy trùng cho cùng mốc |
| 10 | Đóng cửa sổ khi đang chạy | đóng trong hạn hiện có |

## Phạm vi sửa

`src-tauri/src/backup/automatic.rs`, `src-tauri/src/state.rs`, `editor.rs` và bộ thử; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép); 17 §7.3 (một câu); tệp sinh.

## Hợp đồng

- Tham số `[goi] sao_luu_khi_ngung = 10` phút, `thu`, nguồn «Chủ dự án chốt 29/12 19:55, P-E97».
- Hẹn giờ đặt trọn ở adapter, tính từ lượt lưu bền sau cùng; giao diện không gửi gì, **không** thêm mã vào `VaultBackupTrigger`. Lượt này lưu chính sách `session_end` (cột chỉ nhận bốn mã).
- Một luồng riêng của phiên kho theo khuôn `src-tauri/src/search/worker.rs`: báo dừng trong `close()`, ngủ tới hạn, không quay vòng, không giữ kho khi ngủ.
- Phần quyết định là một hàm thuần: giờ lưu cuối, giờ hiện tại, cờ lỗi, còn phần chưa sao lưu hay không; trả «chạy» hoặc «chờ thêm bao lâu». Đồng hồ giả chỉ đưa vào hàm này.
- Lượt ngừng gõ lỗi vì nơi lưu thì trả Doc về tập vừa viết, không đặt lại giờ.
- `ed_doc_save` lỗi thì dựng cờ ở `AutomaticBackup`, lưu được thì hạ. Chỉ bắt đầu khi có Truyện vừa viết; nhịp Toàn Thư viện theo P-A92.
- Giờ «Lần sao lưu» ở thanh trạng thái đổi ngay hay không là việc của [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md).
- Sửa Timeline, hồ sơ, ý tưởng rồi ngừng ở màn đó: **ngoài phiếu**, vì tín hiệu ghi của P-B54 không nói Truyện nào vừa đổi. Lượt tạo bù khi mở app lần sau vẫn sao lưu phần này.
- Cùng sửa `automatic.rs` với P-E75, P-E94, P-G17: bên gộp sau lấy `main`.

- **Hai mục Nên sửa của P-E94** ([#1322](https://github.com/nguyenvanhoang0/Lilikan/pull/1322)), làm kèm vì cùng tệp: ca `moving_a_failed_draft_drops_its_failure` thêm phép kiểm lỗi đã hết **ngay sau** khi ổ có lại, trước lượt lưu kế (nay ca xanh cả khi bỏ mã); thẻ Thư viện ở Cài đặt không để lỗi cũ của một bản thảo che lỗi mới của chính Thư viện (`first_failure` ở `automatic.rs`, `SettingsPage.svelte`; phiếu cho phép).

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** chọn số phút ở Cài đặt; sao lưu khi app đã đóng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, dùng đồng hồ giả; ca 1, 5 đỏ trước khi sửa.
- [ ] Hai mươi ca của P-B61 đạt, không sửa kỳ vọng.
- [ ] **Người kiểm:** ca 1 và 7 trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
