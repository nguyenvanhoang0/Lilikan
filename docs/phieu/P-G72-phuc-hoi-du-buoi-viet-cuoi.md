# P-G72 · Phục hồi trên máy mới có đủ buổi viết cuối: lấy cả gói Truyện mới hơn gói Toàn Thư viện

- **Tạo lúc** 2026-12-31 22:00 (UTC+07:00)
- **Ảnh hưởng đến** hộp Phục hồi, lần đầu mở app, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2121-giu-ban-thao.md), MD-298 (mức đỏ). TL đã đối chiếu `backup/library.rs`, `backup/discovery.rs`. TL sửa 31/12 theo mô phỏng [#1693](https://github.com/nguyenvanhoang0/Lilikan/pull/1693). TL sửa 31/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2130.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1693 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md) đã gộp #1273) ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) đã gộp #1545) ([P-E28](P-E28-noi-man-nhap-goi.md) đã gộp #1571); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**14 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G72`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/library.rs` | dòng 1–45 | 1–45 | 238 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/discovery.rs` | dòng 1–125 | 1–125 | 586 |
| 3 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 1–120 | 1–120 | 432 |
| 4 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 240–300 | 240–300 | 121 |
| 5 | `docs/phieu/P-A92-tu-sao-luu-ca-thu-vien.md` | dòng 40–75 | 40–75 | 752 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 45–110 | 45–110 | 221 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 320–372 | 320–372 | 219 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 175–196 | 175–196 | 69 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 440–476 | 440–476 | 181 |
| 10 | `src-tauri/src/vault/restore.rs` | dòng 1–120 | 1–120 | 405 |
| 11 | `src-tauri/src/vault/restore.rs` | dòng 290–366 | 290–366 | 185 |
| 12 | `src-tauri/src/vault.rs` | dòng 165–242 | 165–242 | 354 |
| 13 | `src-tauri/src/backup.rs` | dòng 90–230 | 90–230 | 444 |
| 14 | `src-tauri/src/backup/manual.rs` | dòng 180–242 | 180–242 | 173 |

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
| 8 | Bị ngắt | sau khi dựng kho; giữa hai gói Truyện | kho mở được; làm lại cùng `op_id` thì lấy nốt, không nhập hai lần |
| 9 | Hồ sơ Dùng chung hay ý ở Thư viện sửa trong ngày | — | không có ở gói nào khác: hộp nói «Phần ở Thư viện tới 7:10 hôm qua» |
| 10 | Phục hồi thành kho bản sao cạnh kho đang viết (P-G43); lần đầu mở app; Cài đặt › Dữ liệu | — | cùng một luật |
| 11 | Kho 20 triệu từ, 40 gói Truyện mới hơn | — | có tiến độ, hủy được giữa hai gói; ghi số đo |
| 12 | Buổi tối đưa một bản thảo ở Thư viện vào Truyện rồi viết tiếp; chia Chương; đổi bản chính | — | chữ và chỗ đứng theo gói Truyện; bản thảo không còn bản thứ hai ở Thư viện |
| 13 | Buổi tối dời ba Chương, chuyển một Chương sang Quyển khác, cất một Chương | — | thứ tự, Quyển, loại Chương, bản chính, trạng thái Lưu trữ đều theo gói |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` (dò thêm), `crates/lilikan-core/src/foundation/n1_vault/import/` (cách nhập riêng ở Hợp đồng) và bộ thử; `src-tauri/src/vault.rs`, `vault/`, `backup.rs`, `backup/`, `jobs.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (`vault_open`, `vault_backup_list`, `vault_backup_restore`, và `vault_job_cancel` nay ghi phục hồi không hủy được, phiếu cho phép); `app/src/lib/features/settings/`, `app/src/app/` (câu hỏi lần đầu mở app), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Lúc dò thư mục, lõi trả thêm các gói Truyện và bản thảo rời **của cùng kho**, công bố sau gói cả kho đang chọn. Nay lõi chỉ biết «có hay không».
- Dựng kho xong thì nhập lần lượt các gói đó, **mọi mục theo gói**. Đường Nhập gói thường từ chối «nhận bản của gói» khi tài liệu đã đổi nơi thuộc về (`keep_moved_documents`) và giữ vị trí của máy này, nên cần một cách nhập riêng, chỉ dùng được cho kho vừa dựng xong mà chưa ai mở; đường thường giữ như nay. Mục nào vẫn không lấy được thì kể tên như ca 5.
- Nhập **trước** khi dựng chỉ mục Tìm kiếm. Mã của mỗi lượt nhập suy từ `op_id` phục hồi và mã thế hệ, để làm lại không nhập hai lần (trong một lần chạy app, MHT-06).
- Ca 5b: lúc dò chưa biết gói hỏng, nên trả mọi thế hệ mới hơn của từng Truyện; lúc nhập thì lùi dần. Ca 6: mỗi bản cả kho có danh sách mới hơn riêng. Ca 9: câu về Thư viện chỉ hiện khi có gói mới hơn được lấy.
- Ca 5, khi kho chưa mở: chỉ hiện câu hướng dẫn và nút «Mở kho» sẵn có, không mở thẳng hộp Nhập gói. Ca 11: chỉ hủy được giữa hai gói Truyện, sau khi kho đã dựng.
- Giữ nhịp 24 giờ của P-A92; không sao lưu dày hơn.
- Ít nhất ca 1 chạy bằng lệnh thật: sao lưu, chép thư mục sang vùng dữ liệu trống, phục hồi, đọc lại chữ.
- [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) (#1679), [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) (#1689), [P-F88](P-F88-don-sau-cac-dot-31-12.md) cùng sửa hộp Phục hồi và sổ phục hồi: bên gộp sau lấy `main`. Bảng B4 mục 2 chưa vẽ câu này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07, MHT-09; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** gói tệp `.lilikan` do tác giả tự xuất ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md)); trộn hai kho đều đang được viết.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5 đỏ trước khi sửa.
- [ ] **Người kiểm:** trên Windows, viết hai buổi trong một ngày, phục hồi ở máy khác từ USB.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp sao lưu; đổi dạng gói.

## Bàn giao

Điền trước khi mở PR.
