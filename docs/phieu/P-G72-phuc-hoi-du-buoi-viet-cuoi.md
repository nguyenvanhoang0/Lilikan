# P-G72 · Phục hồi trên máy mới có đủ buổi viết cuối: lấy cả gói Truyện mới hơn gói Toàn Thư viện

- **Tạo lúc** 2026-12-31 22:00 (UTC+07:00)
- **Ảnh hưởng đến** hộp Phục hồi, lần đầu mở app, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2121-giu-ban-thao.md), MD-298 (mức đỏ). TL đã đối chiếu `backup/library.rs`, `backup/discovery.rs`. TL sửa 31/12 theo mô phỏng [#1693](https://github.com/nguyenvanhoang0/Lilikan/pull/1693). TL sửa 31/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2130.md). TL sửa 1/1 theo mô phỏng [#1700](https://github.com/nguyenvanhoang0/Lilikan/pull/1700). TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 1/1 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0030.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1700 đã duyệt 1/1 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md) đã gộp #1273) ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) đã gộp #1545) ([P-E28](P-E28-noi-man-nhap-goi.md) đã gộp #1571); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**15 mục · khoảng 5.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G72`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/discovery.rs` | dòng 1–125 | 1–125 | 586 |
| 2 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 1–120 | 1–120 | 432 |
| 3 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 240–300 | 240–300 | 121 |
| 4 | `docs/phieu/P-A92-tu-sao-luu-ca-thu-vien.md` | dòng 40–75 | 40–75 | 752 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 45–110 | 45–110 | 221 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 320–372 | 320–372 | 219 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 175–196 | 175–196 | 69 |
| 8 | `src-tauri/src/vault/restore.rs` | dòng 1–120 | 1–120 | 405 |
| 9 | `src-tauri/src/vault/restore.rs` | dòng 290–366 | 290–366 | 185 |
| 10 | `src-tauri/src/vault.rs` | dòng 165–242 | 165–242 | 373 |
| 11 | `src-tauri/src/backup.rs` | dòng 90–230 | 90–230 | 444 |
| 12 | `src-tauri/src/backup/manual.rs` | dòng 180–242 | 180–242 | 193 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 41–175 | 41–175 | 459 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/restore.rs` | dòng 122–235 | 122–235 | 345 |
| 15 | `crates/lilikan-core/src/foundation/n1_vault/backup/library.rs` | dòng 1–46 | 1–46 | 239 |

## Mục tiêu

Tối thứ Ba viết thêm Chương 40, app sao lưu Truyện ra USB. Sáng thứ Tư ổ cứng hỏng. Máy mới, cắm USB, bấm Phục hồi: hộp ghi «Bản sao lưu cả kho lúc 7:10 hôm qua. Có 1 Truyện được sao lưu sau đó, mới nhất 21:04.», làm xong thì Chương 40 có đủ. Nay kho về theo gói cả kho, có thể cũ tới một ngày; Chương 40 vắng mà app báo «Đã phục hồi», dù chữ còn nguyên trong một gói Truyện ngay bên cạnh.

## Bất biến

1. Phục hồi xong thì không gói nào trong cùng thư mục có chữ mới hơn mà app không lấy hoặc không nói.
2. Lấy gói mới hơn không làm mất gì mà gói cả kho đang có.
3. Bản sao lưu nguồn không đổi một byte.
4. Gói Truyện hỏng không làm hỏng lượt phục hồi kho.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: buổi một viết Chương 1; buổi hai, chưa tới 24 giờ sau, sửa Chương 1 và thêm Chương 2; phục hồi ở máy khác | — | đủ chữ của buổi hai ở cả hai Chương |
| 2 | Hai Truyện và một bản thảo rời cùng có gói mới hơn | — | lấy cả ba; hộp nêu số và giờ mới nhất |
| 3 | Truyện **tạo mới** sau gói cả kho | — | có trong kho vừa dựng |
| 4 | Không có gói nào mới hơn | — | như nay, không thêm câu nào |
| 5 | Một gói Truyện hỏng, một gói tốt | — | kho mở được, gói tốt đã lấy; kết quả ghi «Chưa lấy được bản mới của «Mùa gió chướng»» kèm lý do và lối Nhập gói |
| 5b | Gói mới nhất của Truyện hỏng, gói liền trước vẫn mới hơn gói cả kho | — | lấy gói liền trước, nói rõ giờ |
| 6 | Tác giả chọn một bản cả kho **cũ hơn** để quay về lúc trước khi sửa hỏng | — | không tự lấy gói mới hơn; ô «Lấy cả phần viết sau bản này» bỏ chọn sẵn. Chọn bản mới nhất thì ô chọn sẵn |
| 7 | Gói của kho khác nằm chung thư mục; giờ gói ở tương lai; Truyện có 180 thế hệ mà không gói nào mới hơn gói cả kho | — | bỏ qua; so bằng `snapshot_commit_seq` trong kê khai, giờ chỉ để hiện; không thêm câu nào |
| 8 | Bị ngắt | đang ghép; đang dựng; sau khi đăng ký kho | như lượt phục hồi nay: chưa đăng ký thì không để lại kho dở, làm lại cùng `op_id` ra đúng một kho |
| 9 | Hồ sơ Dùng chung hay ý ở Thư viện sửa trong ngày | — | không có ở gói nào khác: hộp nói «Phần ở Thư viện và nhật ký viết tới 7:10 hôm qua»; bản không kèm nhật ký thì bỏ vế đó |
| 10 | Phục hồi thành kho bản sao cạnh kho đang viết (P-G43); lần đầu mở app; Cài đặt › Dữ liệu | — | cùng một luật |
| 11 | Kho 20 triệu từ, 40 gói Truyện mới hơn | — | có tiến độ; đọc từng gói rồi bỏ, không giữ cả 40 trong bộ nhớ; ghi số đo thời gian và bộ nhớ |
| 11b | Bộ bản ghi đã ghép không qua được phép kiểm (gói cả kho trỏ tới thứ gói Truyện không còn) | — | bỏ phần ghép của Truyện đó, dựng theo gói cả kho, báo như ca 5; không bao giờ ra kho hỏng hay không ra kho |
| 11c | Hồ sơ Dùng chung có trong hai gói Truyện chụp khác giờ | — | lấy bản của gói có `snapshot_commit_seq` lớn hơn |
| 11d | Ý «lá thư» của Thư viện gắn ở Truyện A và Truyện B; tối qua chỉ viết Truyện A | — | tên, chữ, thẻ của ý theo gói A; nơi dùng ở A theo gói A, nơi dùng ở B **còn nguyên** theo gói cả kho |
| 11e | Như 11d, cả A và B đều có gói mới hơn | — | nơi dùng của mỗi Truyện theo gói của Truyện đó |
| 12 | Buổi tối đưa một bản thảo ở Thư viện vào Truyện rồi viết tiếp; chia Chương; đổi bản chính | — | chữ và chỗ đứng theo gói Truyện; bản thảo không còn bản thứ hai ở Thư viện |
| 12b | Có gói bản thảo rời lúc 20:30, rồi bản thảo đó được đưa vào Truyện, có gói Truyện lúc 21:30; và như vậy khi gói 21:30 hỏng, phải lùi | — | bài ở Truyện, chữ của 21:30; gói lùi mà cũ hơn gói bản thảo thì lấy gói bản thảo. Bài chỉ có một chỗ đứng |
| 13 | Buổi tối dời ba Chương, chuyển một Chương sang Quyển khác, cất một Chương | — | thứ tự, Quyển, loại Chương, bản chính, trạng thái Lưu trữ đều theo gói |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` (dò thêm), `n1_vault/rebuild/` (một tệp mới cho phần ghép), `n1_vault/package/` (đọc phạm vi của bản ghi) và bộ thử; `src-tauri/src/vault.rs`, `vault/`, `backup.rs`, `backup/`, `jobs.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (`vault_open`, `vault_backup_list`, `vault_backup_restore`, phiếu cho phép); `app/src/lib/features/settings/`, `app/src/app/` (câu hỏi lần đầu mở app), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Lúc dò thư mục, lõi trả thêm các gói Truyện và bản thảo rời **của cùng kho**, công bố sau gói cả kho đang chọn. Nay lõi chỉ biết «có hay không».
- **Ghép trước, dựng sau** (TL chốt 1/1, thay cách nhập đè sau khi dựng): đọc gói cả kho, rồi với mỗi Truyện hay bản thảo có gói mới hơn thì bỏ mọi bản ghi thuộc phạm vi đó của gói cả kho, đặt bản ghi của gói mới vào. Bộ bản ghi đã ghép đi qua đúng `populate` và `verify` đang có. Không chạm đường Nhập gói, không thêm hàm ghi đè ở N2, N3, N4.
- Cùng một mục có ở nhiều gói thì bản có `snapshot_commit_seq` lớn nhất thắng. Doc đã chuyển từ Thư viện vào Truyện (ca 12) thì bản ghi của nó ở phạm vi Thư viện cũng bỏ. Phần của mô-đun, nội dung và ảnh ghép cùng luật. `commit_seq` của kho mới là số lớn nhất trong các gói đã lấy.
- **Mục của Thư viện chỉ có một phần trong gói Truyện:** gói Truyện chép ý và hồ sơ Dùng chung nhưng chỉ kèm phần **trong Truyện đó** (nơi dùng, chỗ gắn). Phần thuộc Truyện nào thì theo gói của Truyện đó, còn lại theo gói cả kho; chỉ phần chung của mục mới theo bản mới nhất. `verify` so với chính bộ đã ghép nên không bắt được lỗi này: thêm phép đếm «không dòng nào của Truyện khác mất đi». Thân PR có bảng: loại bản ghi nào trong gói Truyện là một phần, xét **mọi** mô-đun.
- Ca 5b: lúc dò trả mọi thế hệ mới hơn của từng Truyện; lúc ghép kiểm từng gói, hỏng thì lùi dần. Ca 6: mỗi bản cả kho có danh sách mới hơn riêng. Ca 9: câu về Thư viện chỉ hiện khi có gói mới hơn được lấy.
- Ca 5, khi kho chưa mở: chỉ hiện câu hướng dẫn và nút «Mở kho» sẵn có, không mở thẳng hộp Nhập gói. Không thêm nút hủy: lượt phục hồi nay cũng không hủy được.
- Giữ nhịp 24 giờ của P-A92; không sao lưu dày hơn.
- Ít nhất ca 1 chạy bằng lệnh thật: sao lưu, chép thư mục sang vùng dữ liệu trống, phục hồi, đọc lại chữ.
- [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) (#1679), [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) (#1689), [P-F88](P-F88-don-sau-cac-dot-31-12.md) cùng sửa hộp Phục hồi và sổ phục hồi; #1689 đã có mã ở chín tệp dùng chung nên phiếu này làm sau khi #1689 gộp thì đỡ xung đột nhất. Bảng B4 mục 2 chưa vẽ câu này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07, MHT-09; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** gói tệp `.lilikan` do tác giả tự xuất ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md)); trộn hai kho đều đang được viết.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca (xong ở lõi: 1–5b, 11b–11e, 12, 12b, 13; xong bằng lệnh thật: 1–8, 10; đã đo ca 11; còn ca 9 và phần hộp của mọi ca)
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5 đỏ trước khi sửa.
- [ ] **Người kiểm:** trên Windows, viết hai buổi trong một ngày, phục hồi ở máy khác từ USB.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp sao lưu; đổi dạng gói.

## Bàn giao

**Trạng thái:** xong phần lõi, phần dò, các lệnh, cầu mẫu và số đo; PR [#1734](https://github.com/nguyenvanhoang0/Lilikan/pull/1734) giữ nháp. **Chỉ còn giao diện, chờ [#1689](https://github.com/nguyenvanhoang0/Lilikan/pull/1689) gộp** (TL trả lời 1/1 8:40: giữ một PR, không tách). Hộp Phục hồi chưa gửi `include_later`, nên tác giả chưa thấy gì đổi.

- **Đã có:**
  - Lõi và lệnh: `backup/later.rs`, `rebuild/merge.rs`; `later` ở `vault_open`, `vault_backup_list`; `include_later` và biên nhận `later { merged, skipped }` ở `vault_backup_restore`.
  - Cầu: kiểu `LaterOutcome`, `tauri-backup.ts` chuyển đủ `later`, `include_later`; cầu mẫu có `?backup-later=taken` và `?backup-later=damaged`. Mốc của cầu mẫu nay tăng chung cả kho.
- **Phiên này sửa hai lỗi:** lượt rà bản dịch đã hoàn tác buổi tối sống lại sau khi ghép (bản ghi không có ngữ cảnh, nay tìm chủ qua liên kết nguồn); hai gói cùng `commit_seq` thì «mới nhất» có thể là giờ của gói cũ hơn.
- **Bộ thử:** `tests/restore_merge.rs` (lõi); `tests/restore_later.rs`, `vault/restore/tests.rs` (lệnh thật, ca 2, 7, 8, 10); `tests/module_hooks/later_backup.rs`: dữ liệu ở mọi mô-đun M2 đến M7, M9, M10, kho ghép giống hệt kho dựng từ gói cả kho chụp cùng lúc; `mau-kho/later_writing.json` so cầu mẫu với lõi.
- **Số đo ca 11:** 20 triệu từ, 40 gói Truyện mới hơn, bản release trên máy ảo Linux: 50,7 s, so với 23,6 s khi chỉ có gói cả kho; một gói hỏng thì 69,7 s. Bộ nhớ tăng thêm 36 MB so với 12 MB. Chạy lại: `large_vault`, ca `restore_twenty_million`. Bảng đủ ở thân PR.
- **Bước kế, sau khi #1689 gộp:**
  1. `RestoreDialog.svelte`: câu «Có N Truyện được sao lưu sau đó, mới nhất …»; ô «Lấy cả phần viết sau bản này», chọn sẵn chỉ khi thế hệ có `commit_seq` lớn nhất (ca 6); câu ca 9; ở hộp «Đã phục hồi» nêu `skipped` và mục `fell_back` kèm giờ. `VaultRestore.svelte` và `SettingsPage.svelte` chuyển lựa chọn và kết quả.
  2. Ca Playwright, tệp nợ hình, Chỗ lệch với bảng B4 mục 2.
- **Chỗ dễ sai:**
  - Khi bản mới nhất được chọn thì gửi `include_later: true` cả khi `later` trống: Truyện chỉ có gói hỏng không được đếm ở `later`, chỉ nêu trong `skipped`.
  - `vault_backup_list` và `vault_open` trả thế hệ theo thứ tự khác nhau.
  - Dấu của việc gồm cả các gói mới hơn. App tắt giữa chừng, rồi có thêm gói mới, gửi lại cùng `op_id` thì ra `conflict.state`; giao diện nay dùng `op_id` mới nên chưa gặp.
- **Ngoài Phạm vi sửa:** `docs/phat-trien/hop-dong/mau-kho/later_writing.json`, tệp mẫu chung cho hai bộ thử, cùng cách với #1689.
- **Môi trường:** `setup_env.sh` lỗi ở bước tải Chromium (mạng chặn), dùng Chromium có sẵn của máy.
- **Câu hỏi cho TL:** không còn.
- **Tiêu hao:** 4 phiên; phiên này dừng vì phần còn lại chờ #1689, ngữ cảnh đã quanh mốc 150k token (ước lượng).
