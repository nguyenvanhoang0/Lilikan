# P-E75 · Chọn kho xong là có nơi sao lưu: dùng ngay thư mục kho

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, dòng nhắc ở Thư viện, [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 18:17, câu 2 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md). Thay Bất biến 5 của [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) và quyết định 18/12 «rỗng: hỏi khi sao lưu».

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX · **Mô phỏng** #1231 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md)

## Mục lục đọc

**16 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E75`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/manual.rs` | dòng 28–75 | 28–75 | 130 |
| 2 | `src-tauri/src/backup/manual.rs` | dòng 200–278 | 200–278 | 260 |
| 3 | `src-tauri/src/backup/automatic.rs` | dòng 185–330 | 185–330 | 520 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 60–125 | 60–125 | 200 |
| 5 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 245–261 | 245–261 | 23 |
| 6 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 284–286 | 284–286 | 70 |
| 7 | `app/src/app/App.svelte` | dòng 187–225 | 187–225 | 182 |
| 8 | `app/src/app/App.svelte` | dòng 959–976 | 959–976 | 58 |
| 9 | `app/src/lib/bridge/tauri-backup.ts` | dòng 77–108 | 77–108 | 148 |
| 10 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 175–232 | 175–232 | 210 |
| 11 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 568–611 | 568–611 | 86 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 281–301 | 281–301 | 57 |
| 13 | `src-tauri/src/tests/package_jobs/automatic.rs` | dòng 366–384 | 366–384 | 57 |
| 14 | `src-tauri/src/tests/package_jobs/automatic.rs` | dòng 565–600 | 565–600 | 108 |
| 15 | `app/tests/backup-b28.spec.js` | dòng 331–370 | 331–370 | 148 |
| 16 | `app/tests/backup-auto.spec.js` | dòng 198–255 | 198–255 | 227 |

## Mục tiêu

Tác giả tạo kho ở `D:\Viết\Kho Lilikan`, viết một Chương rồi về Thư viện. Không phải chọn gì thêm, thư mục đó có bản sao lưu của Truyện. Cài đặt ghi nơi lưu là «Thư mục kho» và khuyên chọn thêm một ổ khác.

## Bất biến

1. `backup.destination` rỗng nghĩa là **theo thư mục kho**, tính lúc dùng, không ghi đường dẫn vào thiết lập: thư mục kho đổi chỗ thì nơi lưu đi theo.
2. Tác giả đã chọn nơi lưu riêng thì giữ nguyên, không sao lưu thêm vào thư mục kho.
3. Không đụng tệp nào khác của tác giả trong thư mục kho: chỉ ghi trong thư mục con `backup/`.
4. **Không nói quá:** bản sao cùng ổ với dữ liệu của Lilikan không được gọi là an toàn khi hỏng ổ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | có thế hệ ở `D:\Viết\Kho Lilikan\backup\`, không hộp chọn |
| 2 | Kho cũ, thiết lập rỗng, mở bằng bản mới | lượt tạo bù chạy, không hỏi |
| 3 | Đã chọn `E:\Sao luu` | chỉ ghi ở E: |
| 4 | Thư mục kho nằm trong OneDrive, Dropbox | không ghi; dòng nhắc nói đúng lý do và mời chọn nơi khác |
| 5 | Thư mục kho đang mất | tạm dừng như nay, không báo «Sao lưu lỗi»; Cài đặt ghi «Sao lưu tạm dừng tới khi nối lại thư mục» |
| 6 | Thư mục kho có sẵn tệp .docx, thư mục con lạ, kể cả một thư mục `backup` của tác giả | không tệp nào bị đổi hay xóa |
| 7 | Thư mục kho cùng ổ với dữ liệu của Lilikan | Cài đặt ghi «cùng ổ, chưa chống được hỏng ổ», có «Chọn nơi khác ổ…» |
| 8 | Bỏ nơi lưu riêng | về theo thư mục kho |
| 9 | Thư mục kho không ghi được hoặc đầy | như lỗi nơi lưu nay |
| 10 | Mở Cài đặt sau ca 1 | thấy thế hệ vừa tạo, thanh trạng thái có giờ sao lưu |
| 11 | Thư mục kho có một **tệp** tên `backup` | báo lỗi nơi lưu, tệp còn nguyên |
| 12 | Kho không ghi thư mục (`vault_folder` trống) | như không có nơi lưu, dòng nhắc giữ câu hiện nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` (một hàm công khai) và bộ thử; `src-tauri/src/backup/manual.rs`, `automatic.rs` và bộ thử; `app/src/lib/features/settings/SettingsPage.svelte`, `backup-text.ts`, `app/src/lib/features/library/LibraryPage.svelte` (dòng nhắc), `app/src/app/App.svelte` (`noDestination`, `readGateDestination`, `readLastBackup`), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; bộ thử tương ứng; mô tả `backup.destination` ở `danh_muc_ma.toml` (phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- `saved_destination` trả nơi lưu riêng, nếu không thì `vault_folder` của kho. `VaultBackupListRes.destination` nay là **nơi lưu đang dùng**; thêm cờ đang theo thư mục kho, cờ cùng ổ với vùng dữ liệu, và **lý do** khi không dùng được (nơi đồng bộ, kho không ghi thư mục, chưa có).
- **Mọi chỗ ở giao diện đọc nơi lưu đang dùng từ `vault_backup_list`,** không suy từ thiết lập rỗng: cầu `tauri-backup.ts`, màn mất thư mục kho, thanh trạng thái, năm chỗ rẽ ở `SettingsPage`. Thay chốt 20/12 của P-B28.
- **Nơi đồng bộ (ca 4):** lõi mở một hàm công khai ở `n1_vault/backup/` cho phép kiểm sẵn có; [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md) dùng lại. Lúc này «Sao lưu ngay» mở hộp chọn như nay và ghi nơi vừa chọn làm nơi lưu riêng.
- **Mất thư mục kho (ca 5):** `vault_backup_list` trả danh sách trống, trạng thái chờ, kèm cờ, không trả lỗi.
- **Cùng ổ:** so ký tự ổ sau khi phân giải đường dẫn; câu chỉ khẳng định khi **cùng** ổ.
- Đổi nơi lưu hay bỏ nơi lưu riêng thì không tạo bù ngay, chờ lần rời trang viết hoặc lần mở sau, như hôm nay.
- P-A92, [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md), P-E90 cũng sửa các tệp này: bên gộp sau lấy `main`.
- `no_destination` chỉ còn đúng khi không có nơi nào dùng được (ca 4). Dòng nhắc ở Thư viện đổi thành câu theo lý do; ca 7 chỉ nhắc ở Cài đặt, không ở Thư viện.
- «Đổi nơi lưu…» giữ như nay; khi đang có nơi lưu riêng thì có thêm «Dùng thư mục kho».
- Câu chữ khớp [P-E72](P-E72-chu-ve-noi-giu-truyen.md); bản thiết kế B4 chưa vẽ, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-07, MHT-09, MHT-10, MHT-11.
- **Ngoài miền:** hai nơi lưu cùng lúc; hai phân vùng trên một đĩa (không cảnh báo được).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 4 đỏ trước khi sửa.
- [ ] Chỉ các ca này được đổi kỳ vọng (đang khóa «rỗng thì hỏi»): `without_a_destination_nothing_runs_until_one_is_chosen`, `a_repeated_request_returns_the_first_result`, `catching_up_takes_over_what_was_written_before`, `remembers_only_a_valid_picked_destination`, hai ca P-B28 về nơi lưu rỗng, «the first backup keeps its reason…», ca 7 và 19 ở `backup-auto.spec.js`.
- [ ] **Người kiểm:** ca 1, 4, 7 trên Windows thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gói Toàn Thư viện tự động ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md)); chuyển kho.

## Bàn giao

Điền trước khi mở PR.
