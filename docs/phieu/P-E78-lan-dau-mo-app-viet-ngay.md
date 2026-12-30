# P-E78 · Lần đầu mở app: có sẵn kho, viết được ngay

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** màn đầu tiên người mới thấy.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 18:17, câu 3 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md): không hỏi chỗ đặt kho ở lần đầu. TL sửa 30/12 theo [đối chiếu mục đích 18:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1813-bat-dau-viet.md). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md). TL sửa 30/12 theo mô phỏng [#1509](https://github.com/nguyenvanhoang0/Lilikan/pull/1509). TL chốt 30/12 theo mô phỏng vòng 2 [#1516](https://github.com/nguyenvanhoang0/Lilikan/pull/1516). Chủ dự án chốt 30/12 22:42 theo [đối chiếu mục đích 30/12 20:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2018-giu-ban-thao.md), câu 1: nhắc một lần ở Thư viện khi bản sao lưu cùng ổ. TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** UI/UX · **Mô phỏng** #1516 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) đã gộp #1283) ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) đã gộp #1412); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**12 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E78`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 240–285 | 240–285 | 218 |
| 2 | `docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md` | dòng 38–54 | 38–54 | 175 |
| 3 | `src-tauri/src/vault.rs` | dòng 423–520 | 423–520 | 329 |
| 4 | `src-tauri/src/state.rs` | dòng 156–191 | 156–191 | 168 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 85–175 | 85–175 | 329 |
| 6 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 115–150 | 115–150 | 157 |
| 7 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 258–302 | 258–302 | 91 |
| 8 | `app/src/app/App.svelte` | dòng 1350–1434 | 1350–1434 | 293 |
| 9 | `app/src/app/VaultGate.svelte` | dòng 1–67 | 1–67 | 251 |
| 10 | `src-tauri/src/tests/vault_discovery.rs` | dòng 195–210 | 195–210 | 75 |
| 11 | `src-tauri/src/vault.rs` | dòng 82–101 | 82–101 | 80 |
| 12 | `app/src/app/App.svelte` | dòng 1292–1311 | 1292–1311 | 88 |

## Mục tiêu

Cài xong, mở Lilikan lần đầu: thấy ngay «Viết câu đầu tiên đi.», bấm «Tạo nháp» và gõ. Không hộp chọn thư mục, không màn Chưa mở kho. Dưới đó có một dòng: «Kho của bạn ở `C:\Users\Hạnh\Documents\Lilikan` · Đổi chỗ…».

## Bất biến

1. Chỉ tự tạo khi **chưa từng** có kho nào trên máy này: sổ kho không có mục nào, kể cả mục đang dựng hay đang phục hồi, **và** thư mục `vaults/` trống. Khác đi thì về màn Chưa mở kho, trừ ca 7b.
2. Không tạo ở nơi đồng bộ (OneDrive, Dropbox), không tạo đè lên thư mục đã có nội dung.
3. Người có truyện ở máy khác thấy lối vào ngay ở màn đầu, không phải tìm trong Cài đặt.
4. Tạo không được thì về màn Chưa mở kho của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md), không vòng lặp, không màn trắng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Documents nằm trong OneDrive | tạo ở `%USERPROFILE%\Lilikan` |
| 3 | `Documents\Lilikan` đã có và có bản sao lưu Lilikan | hỏi như ca 1 của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) |
| 4 | `Documents\Lilikan` đã có, chứa tệp lạ | dùng `Lilikan 2`, `Lilikan 3`…, tới 100 thì thôi, về màn Chưa mở kho như ca 5; gặp thư mục có bản sao lưu Lilikan thì dừng lại hỏi như ca 3 |
| 5 | Không ghi được cả hai nơi | màn Chưa mở kho kèm lý do |
| 6 | Bị ngắt giữa lúc tạo, mở lại | một kho, theo phục hồi của [P-B11](P-B11-phuc-hoi-tao-kho.md) |
| 7 | Đã từng có kho, nay không mở được | không tự tạo kho mới |
| 7b | Kho vừa tạo, lần mở đầu bị lỗi, mở lại app | làm nốt đúng kho đó, không tạo «Lilikan 2» |
| 7c | Tệp sổ kho mất, bản làm việc cũ còn trong `vaults/` | màn Chưa mở kho, không tạo kho trống |
| 8 | Kho trống, tác giả bấm «Đã có truyện ở máy khác?» | «Mở kho…», «Phục hồi từ bản sao lưu…» |
| 9 | Bản sao lưu nằm cùng ổ với bản đang viết, từ **ngày thứ ba** mở app với kho này | dòng nhắc sẵn có của Thư viện ghi «Bản sao lưu đang cùng ổ với bản đang viết: hỏng ổ là mất cả hai.», nút «Chọn nơi khác…», nút ẩn. Không hiện ở Soạn thảo hay thanh trạng thái |
| 10 | Ẩn dòng nhắc; mở lại app; đổi nơi lưu sang ổ khác rồi về lại ổ cũ | không bao giờ hiện lại ở kho đó |
| 11 | Đang có dòng nhắc khác: sao lưu lỗi, chưa có bản sao lưu, thư mục kho bị đồng bộ; chưa biết có cùng ổ hay không | dòng kia được ưu tiên; không hiện ca 9. Mỗi lúc một dòng: dòng cùng ổ **thay** dòng về chỗ đặt kho |
| 11b | Kho mang dấu bản sao ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md)) | không nhắc cùng ổ |

## Phạm vi sửa

`src-tauri/src/vault.rs`, `main.rs`, `state.rs` (thư mục Documents, hồ sơ người dùng; bộ thử tiêm thư mục tạm) và bộ thử; `app/src/app/App.svelte`, `VaultGate.svelte`, `app/src/lib/features/library/LibraryPage.svelte`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; `app/tests/vault-gate.spec.js`, `library.spec.js`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Nằm trong `vault_open` không kèm thư mục, không thêm lệnh. Kiểm nơi đồng bộ bằng đúng hàm đang dùng cho nơi sao lưu.
- **Ca 7b:** kho vừa tạo có `open_seq == 0` nên `most_recent()` không thấy nó. Sổ có đúng một mục như vậy và không có mục nào khác thì mở lại chính mục đó.
- **Ca 5:** `App.svelte` nay chỉ đưa `vault.locked`, `vault.not_found` về màn Chưa mở kho, lỗi ghi thì ra màn hỏng: đưa cả lỗi của lượt tự tạo về đó, `VaultGate` nhận và ghi lý do. Phân biệt với lỗi mở kho cũ (ca 7) bằng `vault_last_get` sẵn có: `last_opened` trống là lượt tự tạo. Không thêm mã lỗi; chưa tạo được thì không ghi lần mở nào vào sổ.
- Bộ thử `first_startup_never_shows_the_picker` đòi `Cancelled` khi sổ trống: đổi theo ca 1.
- Dòng về chỗ đặt kho hiện ở Thư viện tới khi tác giả ẩn (nhớ ở `localStorage`, theo máy); «Đổi chỗ…» chỉ hiện khi [P-A93](P-A93-chuyen-thu-muc-kho.md) đã gộp; chưa có thì ghi đường dẫn, bên gộp sau nối.
- «Đã có truyện ở máy khác?» chỉ hiện khi kho trống, theo cùng nghĩa với [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md): chưa có Truyện, bản thảo, hồ sơ, ý tưởng, Timeline. P-E73 chưa gộp thì tạm dùng điều kiện `empty` sẵn có của `LibraryPage`, bên gộp sau nối. Mở kho khác từ đây thì kho trống vừa tạo ở lại, không bị xóa.
- Chưa có trong bản thiết kế: ghi Chỗ lệch.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Ca 9 đến 11** (chủ dự án chốt 30/12 22:42): chỉ sửa giao diện, vì `same_drive` đã có ở kết quả liệt kê bản sao lưu và Cài đặt đang dùng. Số ngày đã mở và việc đã ẩn nhớ ở `localStorage`, theo `vault_id`, không theo đường dẫn; ngày tính theo lần Kệ hiện ra, để app mở qua đêm vẫn đếm; app nay chỉ đọc `same_drive` khi chưa có nơi lưu, nên thêm một lượt đọc khi đã có; không đọc được thì coi là chưa đủ ngày. Câu ở Cài đặt giữ nguyên.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-09; tên người dùng có dấu.
- **Ngoài miền:** hỏi cách viết, giới thiệu app ở lần đầu.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 5, 7b đỏ trước khi sửa.
- [ ] **Người kiểm:** cài trên máy sạch bằng bộ cài của [P-C29](P-C29-dong-goi-cai-dat-windows.md), một máy có Documents trong OneDrive.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thiết kế lại màn kho trống.

## Bàn giao

Điền trước khi mở PR.
