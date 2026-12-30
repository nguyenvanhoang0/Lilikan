# P-E71 · Mở kho: nhận ra thư mục có bản sao lưu, lần đầu không bật hộp chọn

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Chưa mở kho; ca «đổi máy» của [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) sửa chữ của cùng màn.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md), MD-02, MD-03; TL đã kiểm lại trong mã.

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1268 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B22](P-B22-man-chua-mo-kho-theo-a19.md), [P-B36](P-B36-man-4c-mo-kho-khac-khi-chua-co-ban-lam-viec.md) đã gộp); **Mở khóa** [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**17 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E71`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 107–196 | 107–196 | 442 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 190–212 | 190–212 | 109 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 225–290 | 225–290 | 172 |
| 4 | `src-tauri/src/backup.rs` | dòng 70–149 | 70–149 | 263 |
| 5 | `app/src/app/VaultGate.svelte` | dòng 40–200 | 40–200 | 411 |
| 6 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 146–172 | 146–172 | 259 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 338–463 | 338–463 | 437 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/package/manifest.rs` | dòng 83–99 | 83–99 | 52 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 59–67 | 59–67 | 20 |
| 10 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 291–441 | 291–441 | 469 |
| 11 | `src-tauri/src/tests.rs` | dòng 134–139 | 134–139 | 14 |
| 12 | `src-tauri/src/tests.rs` | dòng 444–446 | 444–446 | 8 |
| 13 | `src-tauri/src/tests.rs` | dòng 550–563 | 550–563 | 60 |
| 14 | `src-tauri/src/vault/restore.rs` | dòng 110–232 | 110–232 | 366 |
| 15 | `app/src/lib/bridge/backup-commands.ts` | dòng 25–31 | 25–31 | 15 |
| 16 | `app/src/app/App.svelte` | dòng 1041–1062 | 1041–1062 | 100 |
| 17 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 66–105 | 66–105 | 126 |

## Mục tiêu

Tác giả thay máy, chép thư mục kho sang, bấm «Mở kho…» và chọn đúng thư mục đó. App nói «Thư mục này có bản sao lưu Lilikan», kèm số Truyện và ngày; bấm «Phục hồi từ bản này…» thì thấy đủ truyện. Nay app dựng một kho trống và hiện «Chưa có gì trong Thư viện», không báo gì.

## Bất biến

1. **Không dựng kho trống mà không nói.** Thư mục chưa có trong sổ kho của máy thì chỉ dựng kho khi tác giả đã chọn «Tạo kho mới».
2. **Chỉ đọc khi dò.** Dò bộ tệp không ghi, không đổi thư mục, không ghi vào sổ kho.
3. Bản sao lưu trong thư mục không bị xóa hay ghi đè bởi lượt tạo kho mới ở đó.
4. **Chưa từng mở kho nào thì khởi động không bật hộp chọn thư mục:** vào thẳng màn Chưa mở kho, nơi có lời giải thích.
5. Kho đã có trong sổ mở như nay, cùng số bước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, vùng dữ liệu của app trống; gói dựng bằng «Sao lưu ngay» Toàn Thư viện | hỏi, nêu số Truyện và ngày; phục hồi xong mở được, đủ Truyện |
| 2 | «Mở kho…» vào thư mục không có gì của Lilikan (trống, hoặc chỉ có tệp .docx) | hỏi «Tạo kho mới ở đây?», chưa dựng gì; Hủy thì về đúng màn đang đứng (4a, 4b, 4c, màn lỗi chung), «Để sau, vẫn viết» còn, dòng «Kho lần trước» và nút chính như trước khi bấm |
| 3 | «Tạo kho mới…» vào thư mục không có gì | dựng và mở ngay, không hỏi thêm |
| 4 | «Tạo kho mới…» vào thư mục có bản sao lưu | hỏi như ca 1, có thêm «Vẫn tạo kho mới»; tạo xong bản sao lưu cũ còn nguyên từng tệp |
| 5 | Bộ tệp hỏng, dở dang, hoặc của bản app mới hơn | nêu đúng lý do, không coi là thư mục trống, không dựng kho |
| 6 | Mở app lần đầu, sổ kho trống; hoặc kho duy nhất dựng dở, chưa mở lần nào | thẳng màn Chưa mở kho, không hộp chọn; focus ở «Tạo kho mới…» |
| 7 | Đã có kho, mở kho gần nhất được | như nay |
| 8 | Mất phản hồi rồi gửi lại cùng `op_id`, cả khi đã chọn tạo | một kho |
| 9 | Phục hồi lỗi (hết chỗ, ổ bị rút) hoặc app tắt giữa chừng; làm lại với cùng thư mục, rồi với thư mục khác | về màn Chưa mở kho kèm lỗi; cả hai lần làm lại đều phục hồi được |
| 10 | Thư mục có gói của hai kho | nêu gói mới nhất, nói rõ còn gói khác |
| 11 | Thư mục chỉ có gói Truyện | «có gói Truyện», lối tạo kho rồi Nhập gói |
| 12 | Gói mới nhất hỏng, hoặc kê khai đúng nhưng thiếu tệp; gói cũ hơn tốt | dùng gói tốt, nói bản mới hơn không đọc được; thiếu tệp thì phục hồi báo lỗi, chọn được gói cũ hơn |
| 13 | Kho của gói đã có trên máy này | nút «Mở kho đang có», không cho phục hồi để rồi lỗi |
| 14 | «Phục hồi từ bản sao lưu…» vào thư mục không có gói | «Không thấy bản sao lưu Lilikan ở đây», nút chọn lại; không hỏi tạo kho |

## Phạm vi sửa

`src-tauri/src/vault.rs` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/backup/` (một hàm đọc kê khai của một thư mục khi chưa mở kho nào); `app/src/app/VaultGate.svelte`, `App.svelte` (phần mở kho), `app/src/lib/features/settings/` (`RestoreDialog`, `SettingsPage`, tệp chạy việc phục hồi dùng chung), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; `app/tests/vault-gate.spec.js`, `backup-settings.spec.js`; `src-tauri/src/vault/restore.rs`; `src-tauri/src/tests.rs` và `src-tauri/src/tests/` (ba hàm mở kho chung và lời gọi thẳng `vault_open` vào thư mục mới thêm `create_new: true`; `open_vault()` lấy thư mục từ hộp chọn giả rồi gửi kèm; không đổi kỳ vọng khác); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; dòng «Khởi động không chỉ định kho» ở `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md`; mô tả `vault_open` ở `lenh_nen_v0.toml`; tệp sinh (phiếu cho phép). Không migration, không lệnh mới.

## Hợp đồng

- `VaultOpenReq` thêm `create_new` (mặc định sai). Thư mục chưa có trong sổ và `create_new` sai: trả `VaultOpenRes::Unknown { vault_folder, backup }`, không ghi gì. `backup` theo kiểu ở dòng dưới.
- **Dò bằng một hàm mới ở lõi,** không cần kho đang mở, chỉ đọc `publication.json`, `manifest.json` và so mã băm của kê khai, xét gói của **mọi** kho trong thư mục theo ngày công bố. Không dùng `foreign_library_manifest`: hàm đó đọc và kiểm hết mọi gói, và gói hỏng thì trả «không có gì». Nội dung vẫn được kiểm đủ khi phục hồi.
- `backup` là một kiểu có nhãn: `library` (các thế hệ đọc được, mới trước, cùng kiểu `BackupGeneration` cộng số Truyện nếu có; cờ «bản mới hơn không đọc được»; `registered_folder` khi kho đó đã có trong sổ của máy), `stories_only`, `unreadable` (mã lỗi), `none`. Chỉ có gói Truyện thì lối ra là tạo kho rồi Nhập gói.
- Số Truyện (đang hoạt động, không tính Lưu trữ, trong cùng ảnh chụp của gói): trường tùy chọn mới ở `publication.json`, ghi lúc công bố; gói cũ không có thì chỉ nêu ngày. `manifest.json` và phiên bản gói không đổi.
- Thư mục đã có trong sổ: mở kho như Bất biến 5. `conflict.state` khi phục hồi chỉ hiện câu lỗi chung; lối «Mở kho đang có» lấy từ `registered_folder`.
- **Phục hồi lỗi không khóa lượt sau:** việc lỗi thì bỏ mục `Reserved` của nó trong sổ; lúc bắt đầu lượt mới, mục `Reserved` không thuộc việc đang chạy cũng bị bỏ. Đã thử trên mã hiện tại: lỗi một lần thì mọi lượt `op_id` mới đều `conflict.state`. Cài đặt cũng hết lỗi này.
- `vault_open`: tra sổ, rồi xem thư mục có đang có việc phục hồi (`vault.locked`), rồi mới trả `Unknown`. Giao diện chỉ xóa trạng thái cũ khi đã nhận `opened`.
- Dò được cả thư mục OneDrive, Dropbox: chỉ đọc, không gọi `support::destination`.
- Phần chạy việc phục hồi (gửi lệnh, tiến độ, thử lại; việc phục hồi không hủy được) tách từ `SettingsPage.svelte` thành một tệp dùng chung ở `features/settings/`, hai màn cùng gọi.
- Khởi động khi sổ trống trả `cancelled` như nay. «Đã từng có kho» xét theo `last_opened`, không theo `folder`. `Unknown` không để lại dấu ở lượt mở gần nhất.
- Sau phiếu này và P-E76, `vault_open` không còn mở hộp chọn: bên gộp sau xóa nhánh thừa.
- «Phục hồi từ bản này…» gọi `vault_backup_restore`: lệnh này không cần kho đang mở. Thư mục kho mới do tác giả chọn ở hộp phục hồi, không mặc định đè lên chính thư mục đang có bản sao lưu.
- Màn Chưa mở kho có thêm liên kết «Phục hồi từ bản sao lưu…». Khi chưa từng có kho, «Tạo kho mới…» là nút chính; đã từng có thì «Mở kho…» như nay.
- Kho gần nhất mất thư mục: [P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) làm (chủ dự án chốt 29/12 18:17: vẫn viết được). Lần đầu tạo sẵn kho: [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md).
- Bản thiết kế A19 hình 4a chưa vẽ hai câu hỏi: dựng theo khuôn hộp của A11, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; Windows; thư mục 100 GB có nhiều tệp lạ vẫn dò xong dưới 2 giây (chỉ nhìn đúng nơi bộ tệp nằm).
- **Ngoài miền:** mở kho khác ở chế độ chỉ đọc (KHO-05); chuyển kho; nơi sao lưu mặc định ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md)); gói Toàn Thư viện tự động ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md)).

## Tiến độ

- [x] Kế hoạch: bỏ qua theo [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, qua IPC thật; ca 1, 2, 5, 6 đỏ trước khi sửa. Ca `startup_shows_the_picker_when_the_only_vault_was_never_opened` đổi kỳ vọng theo ca 6 (phiếu cho phép).
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1283 đã duyệt Đạt).
- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím, trên cầu mẫu.
- [ ] **Người kiểm** (sau P-A92 và P-E75): trên hai máy Windows thật, chép thư mục kho từ máy này sang máy kia.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] **Người kiểm:** Phục hồi ở Cài đặt với gói thật trên Windows (TL thêm 30/12).
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1283 đã duyệt Đạt.

## Không làm

Chữ giải thích kho là gì ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md)).

## Bàn giao

Đã đọc 17/17. Lõi và adapter làm ở phiên 291722-17824, giao diện ở phiên 291922-32131.

**Đã có**

- Lõi: `n1_vault/backup/discovery.rs` (`discover_backup`, chỉ đọc), `package_directory`; `publication.json` thêm `story_count`.
- `vault_open`: `create_new`, `VaultOpenRes::Unknown`. Chưa từng mở kho nào thì trả `cancelled`, không bật hộp chọn. Mục `Reserved` không thuộc việc đang chạy được bỏ.
- `App.svelte`: gặp `unknown` thì về đúng màn đang đứng rồi hỏi bằng `VaultQuestion.svelte`; chỉ xóa trạng thái cũ khi đã nhận `opened` hoặc lỗi. Tạo kho gửi lại cùng `op_id` kèm `create_new`; «Thử lại» giữ lựa chọn đó.
- `features/settings/job-run.svelte.ts`: gửi lệnh, giữ `op_id`, hỏi tiến độ; `SettingsPage` và `VaultRestore.svelte` (màn Chưa mở kho) cùng dùng. Đang phục hồi thì các nút mở kho tạm khóa.
- Cầu mẫu: `?backup-found=library|registered|stories_only|unreadable|none`.
- **Lỗi có sẵn, đã sửa:** «Phục hồi» ở Cài đặt luôn báo `io.unreadable` với gói thật, vì giao diện gửi thư mục thế hệ còn lệnh cần thư mục `package` bên trong. Lệnh nay nhận cả hai.

**Bộ thử:** `backup/tests/discovery.rs`, `src-tauri/src/tests/vault_discovery.rs`, các ca `P-E71` ở `vault-gate.spec.js` (số ca Bảng ca ghi trong tên). Ca 7 là các ca khởi động có sẵn. Mức 2 giây đo với 10.000 tệp lạ trên Linux, chưa đo thư mục 100 GB trên Windows.

**Chỗ lệch**

- A19 hình 4a chưa vẽ các hộp hỏi: dựng theo A11 §3, ghi ở [nợ hình](../phat-trien/no-hinh/P-E71.md).
- «Phục hồi từ bản sao lưu…» vào thư mục đã có trong sổ thì mở luôn kho đó, vì `vault_open` không dò thư mục đã có trong sổ.
- Ca 11 nhắc Nhập gói; màn thật là P-E28.

**Ngoài Phạm vi sửa:** `src-tauri/src/backup.rs`, `backup/manual.rs`, `jobs.rs` (dọn `Reserved`, kiểu dùng chung); `package/reader.rs` (tách phép xét phiên bản); `app/src/app/VaultQuestion.svelte`, `vault-purpose.ts` (tệp mới, tách khỏi `App.svelte`).

**Câu hỏi cho TL:** không còn. TL đã trả lời 30/12: giữ cách làm ở ca 10; lỗi «Phục hồi» không cần phiếu riêng, thêm dòng Người kiểm.

**Sửa vòng 1** (phiên 292222-24566)

- Trang thử `reopen/page.html` tự dựng kho khi `vault_open` trả `cancelled`, như `Harness::open_vault`. Các ca `b17`, `b34`, `b37` chỉ chạy được trên CI Windows.
- Hai ca so đường dẫn: so sau khi chuẩn hóa cả hai bên.
- Kho kia chỉ có gói hỏng thì vẫn báo «còn gói của kho khác»; câu này đổi thành «gói mới nhất đọc được».

**P-E76 đã gộp trước:** đã xóa nhánh hộp chọn thừa, `vault_open` không còn mở hộp chọn; câu hợp đồng về `cancelled` sửa theo.

**Đóng phiếu (TL, 30/12):** PR #1283 đã gộp vào `main` qua PR ghép #1368. TL trả lời: không còn câu nào. Mở kho khi bản làm việc hỏng giao [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md).
