# P-E75 · Chọn kho xong là có nơi sao lưu, và app nói đúng truyện nằm ở đâu

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, dòng nhắc ở Thư viện, [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md).
- **Bản sửa của** Không có. Gộp P-E72 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án chốt 29/12 18:17, câu 2 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md). Thay Bất biến 5 của [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) và quyết định 18/12 «rỗng: hỏi khi sao lưu».

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX · **Mô phỏng** #1256 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md), [P-A94](P-A94-markdown-trong-noi-sao-luu.md), [P-E90](P-E90-noi-lai-thu-muc-kho.md)

## Mục lục đọc

**25 mục · khoảng 5.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E75`; không mở cả tệp. Đọc đủ 25/25 mục trước khi sửa, ghi "Đã đọc 25/25" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/manual.rs` | dòng 202–280 | 202–280 | 301 |
| 2 | `src-tauri/src/backup/automatic.rs` | dòng 239–476 | 239–476 | 879 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 60–135 | 60–135 | 250 |
| 4 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 249–265 | 249–265 | 40 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 317–319 | 317–319 | 70 |
| 6 | `app/src/app/App.svelte` | dòng 207–245 | 207–245 | 207 |
| 7 | `app/src/app/App.svelte` | dòng 1055–1072 | 1055–1072 | 78 |
| 8 | `app/src/lib/bridge/tauri-backup.ts` | dòng 77–108 | 77–108 | 141 |
| 9 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 160–217 | 160–217 | 187 |
| 10 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 501–544 | 501–544 | 84 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 281–301 | 281–301 | 57 |
| 12 | `src-tauri/src/tests/package_jobs/automatic.rs` | dòng 415–433 | 415–433 | 58 |
| 13 | `src-tauri/src/tests/package_jobs/automatic.rs` | dòng 614–649 | 614–649 | 106 |
| 14 | `app/tests/backup-b28.spec.js` | dòng 331–370 | 331–370 | 148 |
| 15 | `app/tests/backup-auto.spec.js` | dòng 198–255 | 198–255 | 227 |
| 16 | `app/src/lib/i18n/vi.json` | dòng 44–95 | 44–95 | 467 |
| 17 | `app/src/lib/i18n/vi.json` | dòng 803–828 | 803–828 | 175 |
| 18 | `app/src/lib/i18n/vi.json` | dòng 912–924 | 912–924 | 106 |
| 19 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 95–106 | 95–106 | 300 |
| 20 | `src-tauri/src/backup/manual.rs` | dòng 28–113 | 28–113 | 252 |
| 21 | `app/src/lib/bridge/sample-backup.ts` | dòng 93–103 | 93–103 | 30 |
| 22 | `app/src/lib/bridge/sample-backup.ts` | dòng 169–264 | 169–264 | 299 |
| 23 | `app/src/lib/bridge/sample-commands.ts` | dòng 1497–1503 | 1497–1503 | 21 |
| 24 | `app/tests/backup-settings.spec.js` | dòng 296–330 | 296–330 | 122 |
| 25 | `app/tests/backup-settings.spec.js` | dòng 764–880 | 764–880 | 385 |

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

`crates/lilikan-core/src/foundation/n1_vault/backup/` (một hàm công khai) và bộ thử; `src-tauri/src/backup/manual.rs`, `automatic.rs` và bộ thử; `app/src/lib/features/settings/SettingsPage.svelte`, `backup-text.ts`, `app/src/lib/features/library/LibraryPage.svelte` (dòng nhắc), `app/src/app/App.svelte` (`noDestination`, `readGateDestination`, `readLastBackup`), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; bộ thử tương ứng; mô tả `backup.destination` ở `danh_muc_ma.toml` (phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- `saved_destination` trả nơi lưu riêng, nếu không thì `vault_folder` của kho **khi thư mục đó dùng làm nơi lưu được**; ở nơi đồng bộ thì trả `None`, lý do nằm ở nơi khác. `VaultBackupListRes.destination` nay là **nơi lưu đang dùng**; thêm cờ đang theo thư mục kho, cờ cùng ổ với vùng dữ liệu, và **lý do** khi không dùng được (nơi đồng bộ, kho không ghi thư mục, chưa có).
- **Mọi chỗ ở giao diện đọc nơi lưu đang dùng từ `vault_backup_list`,** không suy từ thiết lập rỗng: cầu `tauri-backup.ts`, màn mất thư mục kho, thanh trạng thái, năm chỗ rẽ ở `SettingsPage`. Thay chốt 20/12 của P-B28.
- **Nơi đồng bộ (ca 4):** lõi mở một hàm công khai ở `n1_vault/backup/` cho phép kiểm sẵn có; [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md) dùng lại. Lúc này «Sao lưu ngay» mở hộp chọn như nay và ghi nơi vừa chọn làm nơi lưu riêng.
- **Mất thư mục kho (ca 5):** `vault_backup_list` trả danh sách trống, trạng thái chờ, kèm cờ, không trả lỗi. Kho vừa ở nơi đồng bộ vừa đang mất thì theo ca 5.
- **Đọc nơi lưu lỗi (ca 9, 11):** bên gọi không gửi `destination` thì `vault_backup_list` trả `state: failed` kèm nơi lưu và lý do; có gửi (đang thử nơi mới) thì trả lỗi như nay.
- Dòng nhắc ở Thư viện: khi `no_destination` bật thì `App.svelte` đọc lý do từ `vault_backup_list`, không thêm trường. Câu của ca 4, khóa `library.backup.synced`: «Thư mục kho đang được OneDrive hoặc Dropbox đồng bộ nên chưa có bản sao lưu.»
- Phép so ổ là một hàm nhận hai đường dẫn, thử bằng đường dẫn Windows trong ca `cfg(windows)`; Linux trả «không rõ» và màn không hiện câu.
- **Cùng ổ:** so ký tự ổ sau khi phân giải đường dẫn; câu chỉ khẳng định khi **cùng** ổ.
- Đổi nơi lưu hay bỏ nơi lưu riêng thì không tạo bù ngay (P-F88 ca 4c đổi: nơi mới chưa có gói Toàn Thư viện thì sao lưu ngay), chờ lần rời trang viết hoặc lần mở sau, như hôm nay.
- P-A92, [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md), P-E90 cũng sửa các tệp này: bên gộp sau lấy `main`.
- `no_destination` chỉ còn đúng khi không có nơi nào dùng được (ca 4). Dòng nhắc ở Thư viện đổi thành câu theo lý do; ca 7 chỉ nhắc ở Cài đặt, không ở Thư viện.
- «Đổi nơi lưu…» giữ như nay; khi đang có nơi lưu riêng thì có thêm «Dùng thư mục kho».
- Câu chữ khớp Phần 2; bản thiết kế B4 chưa vẽ, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-07, MHT-09, MHT-10, MHT-11.
- **Ngoài miền:** hai nơi lưu cùng lúc; hai phân vùng trên một đĩa (không cảnh báo được).

## Phần 2 · Chữ về nơi giữ truyện nói đúng: bản đang viết ở máy, thư mục kho giữ bộ tệp (từ P-E72 cũ)

### Mục tiêu

Tác giả đọc màn Chưa mở kho hay Cài đặt › Dữ liệu thì biết: chữ đang viết nằm ở máy này, còn thư mục kho là nơi đặt bộ tệp mang đi được. Nay app ghi «Kho là thư mục giữ các Truyện, Wiki và bản sao lưu của bạn», trong khi thư mục đó trống tới lần sao lưu đầu; người chép nó sang máy mới sẽ mất truyện.

### Phạm vi sửa

`app/src/lib/i18n/vi.json`; ca mới ở `app/tests/vault-gate.spec.js`, `backup-settings.spec.js`; `app/src/lib/features/settings/SettingsPage.svelte` (mục Kho); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

### Hợp đồng

| Khóa | Câu mới |
|---|---|
| `shell.vault.empty_description` | Lilikan giữ bản đang viết trên máy này. Thư mục kho là nơi đặt bộ tệp mang đi được của bạn. Chọn thư mục kho có sẵn, hoặc tạo kho mới ở chỗ bạn muốn. |
| `settings.vault.description` | Nơi đặt bộ tệp mang đi được. Bản đang viết nằm trong dữ liệu của Lilikan trên máy này. |
| `settings.backup.destination_description` | Nên chọn ổ khác với ổ đang chứa dữ liệu của Lilikan để chống hỏng ổ. Thư mục OneDrive, Dropbox không nhận làm nơi lưu. |

- **Câu thêm ở mục Kho:** nơi lưu đang theo thư mục kho mà chưa phạm vi nào có thế hệ thì «Chưa có bản sao lưu nào ở đây.» (khóa `settings.vault.no_backup`); có nơi lưu riêng thì «Bản sao lưu nằm ở nơi lưu bạn đã chọn.» (khóa `settings.vault.backup_elsewhere`). Dùng cờ của Phần 1. Đang đọc hoặc đọc lỗi thì không hiện câu nào.
- **Quy ước chữ:** «kho» là dữ liệu của app, «thư mục kho» là thư mục tác giả chọn. Khoảng mười câu «còn trong kho», «an toàn trong kho» giữ nguyên.
- Đã rà mọi `vi.json` (mô phỏng 29/12): ngoài ba khóa trên không còn câu nào nói thư mục kho chứa truyện hay nơi lưu phải «khác ổ với kho».
- A19, B4 còn câu cũ: ghi Chỗ lệch, không sửa bản sao thiết kế.

### Miền hỗ trợ

- Trong miền: 1.440 và 1.100 px; sáu chủ đề.
- **Ngoài miền:** đổi nơi lưu mặc định; chuyển kho.

## Tiến độ

- [x] Kế hoạch (lam-tu-dong.md mục 4: viết mã ngay, bảng ca ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; ca 1, 2, 4 đỏ trước khi sửa.
- [ ] Chỉ các ca này được đổi kỳ vọng (đang khóa «rỗng thì hỏi»): `without_a_destination_nothing_runs_until_one_is_chosen`, `a_repeated_request_returns_the_first_result`, `catching_up_takes_over_what_was_written_before`, `remembers_only_a_valid_picked_destination`, hai ca P-B28 về nơi lưu rỗng, «the first backup keeps its reason…», ca 7 và 19 ở `backup-auto.spec.js`.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1412 đã duyệt Đạt).
- [ ] Sáu ca của `backup-settings.spec.js` đi qua đường mở hộp chọn (ba ca «B6 …» về lượt sao lưu đầu, «B6 an implicit synced destination…», «offers a library backup from empty restore…», «closing the folder picker brings the reason back»): **giữ kỳ vọng**, chỉ đổi cách dựng bằng một tham số mẫu «kho ở nơi đồng bộ».
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1412 đã duyệt Đạt).
- [ ] **Người kiểm:** ca 1, 4, 7 trên Windows thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [x] Phần 2: Ba câu ở bảng hiện đúng ở hai màn; có và chưa có bản sao lưu.
- [x] Phần 2: Không còn câu nào nói bản thảo nằm trong thư mục kho.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1412 đã duyệt Đạt.

## Không làm

Gói Toàn Thư viện tự động ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md)); chuyển kho.

## Bàn giao

Đã đọc 25/25. Đọc thêm: `job-run.svelte.ts` (cách gửi lại việc), `studio-status.ts` (`readLastBackup` nằm ở đó, không ở `App.svelte`), `n1_vault/backup/mod.rs`.

**Đã làm.** `active_destination` ở `manual.rs` tính nơi lưu lúc dùng: nơi tác giả chọn, không thì thư mục kho. `VaultBackupListRes` thêm `follows_vault`, `same_drive`, `unavailable`. Lõi mở `backup::check_location` cho P-E78. Thư mục kho mất giữa lượt thì phạm vi chờ, không ghi lỗi. Lõi không tạo lại nơi lưu đã mất giữa lượt (`support::create_root`; CI Windows bắt được lỗi này ở lượt đầu). Giao diện đọc nơi lưu từ `vault_backup_list`.

**Đã chọn**

- `unavailable` có bốn giá trị: `synced`, `no_folder`, `missing`, `not_local`. Ba giá trị đầu theo Hợp đồng và ca 5; `not_local` cho thư mục kho ở ổ mạng, nơi mà lõi vốn từ chối. Khi đó dòng nhắc giữ câu cũ.
- Câu cùng ổ hiện cho mọi nơi lưu đang dùng, kể cả nơi tác giả tự chọn.
- Cài đặt gửi kèm nơi lưu riêng khi liệt kê, vì ca «B6 shows the first published generation…» giữ kỳ vọng đó. Nơi lưu riêng đọc lỗi thì màn vẫn báo như trước.

**Ngoài danh sách ca được đổi, hai ca:** cả hai dựng «chưa có nơi lưu» bằng thiết lập rỗng nên phải mở bằng kho ở nơi đồng bộ.

- `backup-failure.spec.js`, «ca 8: no destination…»: câu dòng nhắc cũng đổi theo khóa `library.backup.synced`.
- `resume.spec.js`, «every item turned off in Settings…»: giữ kỳ vọng.

**Windows:** phép so ổ đạt ở CI; ca 1, 4, 7 chờ Người kiểm.

**Chỗ lệch bản sao** (canvas `1798520565-0dc5`)

- B4 còn «Nơi giữ Truyện, bản thảo và hồ sơ Wiki» và «Nên khác ổ với kho»; A19 còn «Kho là thư mục giữ các Truyện…». Mã theo bảng câu của Phần 2.
- B4 chưa vẽ «Dùng thư mục kho», câu dưới mục Kho, dòng cùng ổ. Mã dùng hàng thiết lập sẵn có.
- Nợ hình: `docs/phat-trien/no-hinh/P-E75.md`. Ảnh: `app/screenshots/P-E75/`.

**Câu hỏi cho TL**

1. `not_local` có cần câu riêng ở dòng nhắc không? Nay hiện «Chưa có bản sao lưu.».
2. Mô tả `vault_backup_list` ở `lenh_nen_v0.toml` chưa nhắc ba trường mới. Tệp ngoài Phạm vi sửa nên để nguyên; TL cập nhật hay giao phiếu sau?

**Đóng phiếu (TL, 30/12):** PR #1412 đã gộp vào `main` qua PR ghép #1478. Nơi lưu ở ổ mạng (`not_local`) giữ câu chung như đã làm. Năm mục Nên sửa sang P-F71; mô tả `vault_backup_list` vào PR danh mục kế.
