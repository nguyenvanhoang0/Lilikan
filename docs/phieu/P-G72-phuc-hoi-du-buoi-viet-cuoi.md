# P-G72 · Phục hồi trên máy mới có đủ buổi viết cuối: lấy cả gói Truyện mới hơn gói Toàn Thư viện

- **Tạo lúc** 2026-12-31 22:00 (UTC+07:00)
- **Ảnh hưởng đến** hộp Phục hồi, lần đầu mở app, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2121-giu-ban-thao.md), MD-298 (mức đỏ). TL đã đối chiếu `backup/library.rs`, `backup/discovery.rs`. TL sửa 31/12 theo mô phỏng [#1693](https://github.com/nguyenvanhoang0/Lilikan/pull/1693). TL sửa 31/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2130.md). TL sửa 1/1 theo mô phỏng [#1700](https://github.com/nguyenvanhoang0/Lilikan/pull/1700). TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 1/1 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0030.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1700 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md) đã gộp #1273) ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) đã gộp #1545) ([P-E28](P-E28-noi-man-nhap-goi.md) đã gộp #1571); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**15 mục · khoảng 5.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G72`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/discovery.rs` | dòng 1–125 | 1–125 | 590 |
| 2 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 1–120 | 1–120 | 563 |
| 3 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 240–300 | 240–300 | 133 |
| 4 | `docs/phieu/P-A92-tu-sao-luu-ca-thu-vien.md` | dòng 40–75 | 40–75 | 752 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 45–110 | 45–110 | 222 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 320–372 | 320–372 | 220 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 175–196 | 175–196 | 69 |
| 8 | `src-tauri/src/vault/restore.rs` | dòng 1–120 | 1–120 | 325 |
| 9 | `src-tauri/src/vault/restore.rs` | dòng 290–366 | 290–366 | 270 |
| 10 | `src-tauri/src/vault.rs` | dòng 165–242 | 165–242 | 392 |
| 11 | `src-tauri/src/backup.rs` | dòng 90–230 | 90–230 | 495 |
| 12 | `src-tauri/src/backup/manual.rs` | dòng 180–242 | 180–242 | 155 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 41–175 | 41–175 | 468 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/restore.rs` | dòng 122–235 | 122–235 | 739 |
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
| 6b | Gói cả kho ở mốc 12; viết tiếp, gói ở mốc 44; kho hỏng, thay bằng gói 12, không lấy phần viết sau; viết tiếp, sao lưu cả kho, viết buổi cuối, sao lưu Truyện; phục hồi ở máy khác. Thử cả khi không có gói Truyện sau gói cả kho (Quyết định TL 1/1 23:34, MD-386) | — | đủ buổi cuối; không lấy gói chụp trước lúc thay; số Truyện ở hộp đúng |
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

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5 đỏ trước khi sửa.
- [ ] **Người kiểm:** trên Windows, viết hai buổi trong một ngày, phục hồi ở máy khác từ USB.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp sao lưu; đổi dạng gói.

## Bàn giao

**Trạng thái:** đã sửa hai lỗi Chặn vòng 1 (ý mất chỗ gắn ở bản thảo độc lập; ca 6b), chờ duyệt lại ở PR [#1734](https://github.com/nguyenvanhoang0/Lilikan/pull/1734). Đã đọc 15/15. Bảng «ca → bộ thử» và số đo ca 11 ở thân PR.

- **Tác giả thấy gì:** bước «Xem lại» nêu số Truyện được sao lưu sau đó, ô «Lấy cả phần viết sau bản này» và câu về phần ở Thư viện. Hộp «Đã phục hồi» nêu phần đã lấy, phải lùi bản, chưa lấy được. Giống nhau ở cả ba lối vào.
- **Điểm nối:**
  - Lõi: `backup/later.rs` (`newer_packages`, `later_writing`), `rebuild/merge.rs`, `vault_backup_restore_latest`; `RestoreRegistry::earlier_traces` cho lõi biết nơi còn số mốc cũ.
  - Lệnh: `later` ở `vault_open`, `vault_backup_list`; `include_later` và biên nhận `later { merged, skipped }` ở `vault_backup_restore`.
  - Giao diện: `later-writing.ts`, `RestoredLater.svelte`; cầu mẫu có `?backup-later=taken`, `?backup-later=damaged`.
- **Đã chọn:**
  - «Bản mới nhất» là thế hệ có `commit_seq` lớn nhất, không theo thứ tự danh sách.
  - Ở bản mới nhất luôn gửi `include_later`, để Truyện chỉ còn gói hỏng được nêu sau khi xong.
  - Chữ dùng «bản thảo độc lập» như phần còn lại của app.
  - Thay kho hỏng thì câu ca 9 bỏ vế nhật ký, vì nhật ký lấy từ bản cũ khi còn đọc được.
  - Ca 6b: kho thay bản hỏng đếm tiếp từ số lớn nhất từng thấy cộng một, tìm ở thư mục kho, nơi sao lưu riêng, nơi chứa gói được chọn và bản làm việc cũ. Kho giữ mã cũ dựng ở máy mới cũng vậy khi còn gói mới hơn phần đã lấy.
- **Giới hạn (ca 6b):** nơi sao lưu đang rút hoặc đã đổi, mà bản cũ cũng không đọc được, thì gói ở đó vẫn có thể bị coi là mới hơn.
- **Chỗ lệch:** B4 mục 2 chưa vẽ các câu này; ghi ở [nợ hình](../phat-trien/no-hinh/P-G72.md).
- **Chỗ dễ sai:** dấu của việc gồm cả các gói mới hơn. Có thêm gói mới rồi gửi lại cùng `op_id` thì ra `conflict.state`; giao diện dùng `op_id` mới nên không gặp.
- **Ngoài Phạm vi sửa:** `docs/phat-trien/hop-dong/mau-kho/later_writing.json`, tệp mẫu chung cho hai bộ thử.
- **Chạm** #1679 (P-G65), #1706 (P-F88) ở hộp Phục hồi và sổ phục hồi: bên gộp sau lấy `main`.
- **Môi trường:** Playwright chạy bằng Chromium 1243 có sẵn. Chưa chạy trên Windows.
- **Câu hỏi cho TL:** mục Nên sửa vòng 1 (bản thảo được `lib_drafts_move_undo` trả về Thư viện) chưa làm: gói không ghi mục đã xóa vĩnh viễn, nên giữ bài mà gói mới không còn sẽ làm sống lại bài đã xóa. Chưa màn nào gọi lệnh đó; đề xuất ghi thành điều kiện ở phiếu nối nút Hoàn tác.
- **Tiêu hao:** 6 phiên; không đọc được phần trăm hạn mức.
