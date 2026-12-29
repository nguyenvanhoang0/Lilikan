# P-E97 · Ngồi mãi ở trang viết cũng được sao lưu: ngừng gõ 10 phút

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu tự động.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 19:55, câu 1 của [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md). Thêm một lúc chạy vào Bất biến 2 của [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**5 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E97`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/automatic.rs` | dòng 1–250 | 1–250 | 940 |
| 2 | `app/src/app/App.svelte` | dòng 190–216 | 190–216 | 131 |
| 3 | `app/src/app/App.svelte` | dòng 832–850 | 832–850 | 72 |
| 4 | `docs/phieu/P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md` | dòng 36–60 | 36–60 | 748 |
| 5 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 26–42 | 26–42 | 532 |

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
| 6 | Sửa Timeline, hồ sơ Wiki, ý tưởng rồi ngừng ở màn đó | Truyện chứa mục đó được sao lưu; ý tưởng, hồ sơ Dùng chung chờ gói Toàn Thư viện của [P-A92](P-A92-tu-sao-luu-ca-thu-vien.md) |
| 7 | Máy ngủ khi mới ngừng 3 phút, dậy sau 8 giờ | một lượt sau khi dậy, không dồn |
| 8 | Lượt lưu cuối đang lỗi | không sao lưu, tới khi lưu được |
| 9 | Rời trang viết đúng lúc lượt này đang chạy | không chạy trùng cho cùng mốc |
| 10 | Đóng cửa sổ khi đang chạy | đóng trong hạn hiện có |

## Phạm vi sửa

`src-tauri/src/backup/automatic.rs` và bộ thử, các lệnh ghi của Timeline, Wiki, Ý tưởng ở `src-tauri/src/` chỉ để báo «vừa ghi»; `app/src/app/App.svelte`, `app/src/lib/bridge/`, `app/tests/`; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép); 17 §7.3 (một câu); tệp sinh.

## Hợp đồng

- Tham số `[goi] sao_luu_khi_ngung = 10` phút, `thu`, nguồn «Chủ dự án chốt 29/12 19:55, P-E97».
- `VaultBackupTrigger` thêm `idle`. Hẹn giờ đặt ở adapter, tính từ lượt lưu bền sau cùng, để không phụ thuộc màn nào đang mở; dùng một luồng sẵn có, không quay vòng chờ.
- «Vừa ghi» báo ở một chỗ chung sau mỗi lượt ghi Workspace nếu đã có ([P-B54](P-B54-vong-doi-worker-tim-kiem.md)); chưa có thì chỉ làm ca 1 đến 5 và nêu ở Bàn giao.
- Cùng sửa `automatic.rs` với P-A92, P-E75, P-E94: bên gộp sau lấy `main`.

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
