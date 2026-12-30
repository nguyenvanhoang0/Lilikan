# P-E78 · Lần đầu mở app: có sẵn kho, viết được ngay

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** màn đầu tiên người mới thấy.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 18:17, câu 3 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md): không hỏi chỗ đặt kho ở lần đầu. TL sửa 30/12 theo [đối chiếu mục đích 18:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1813-bat-dau-viet.md). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) đã gộp #1283) ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) đã gộp #1412); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E78`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 240–285 | 240–285 | 218 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 85–135 | 85–135 | 210 |
| 3 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 269–302 | 269–302 | 57 |
| 4 | `docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md` | dòng 38–54 | 38–54 | 175 |

## Mục tiêu

Cài xong, mở Lilikan lần đầu: thấy ngay «Viết câu đầu tiên đi.», bấm «Tạo nháp» và gõ. Không hộp chọn thư mục, không màn Chưa mở kho. Dưới đó có một dòng: «Kho của bạn ở `C:\Users\Hạnh\Documents\Lilikan` · Đổi chỗ…».

## Bất biến

1. Chỉ tự tạo khi **chưa từng** có kho nào trên máy này: sổ kho không có mục nào, kể cả mục đang dựng hay đang phục hồi, **và** thư mục `vaults/` trống. Khác đi thì về màn Chưa mở kho.
2. Không tạo ở nơi đồng bộ (OneDrive, Dropbox), không tạo đè lên thư mục đã có nội dung.
3. Người có truyện ở máy khác thấy lối vào ngay ở màn đầu, không phải tìm trong Cài đặt.
4. Tạo không được thì về màn Chưa mở kho của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md), không vòng lặp, không màn trắng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Documents nằm trong OneDrive | tạo ở `%USERPROFILE%\Lilikan` |
| 3 | `Documents\Lilikan` đã có và có bản sao lưu Lilikan | hỏi như ca 1 của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) |
| 4 | `Documents\Lilikan` đã có, chứa tệp lạ | dùng `Lilikan 2`, `Lilikan 3`… |
| 5 | Không ghi được cả hai nơi | màn Chưa mở kho kèm lý do |
| 6 | Bị ngắt giữa lúc tạo, mở lại | một kho, theo phục hồi của [P-B11](P-B11-phuc-hoi-tao-kho.md) |
| 7 | Đã từng có kho, nay không mở được | không tự tạo kho mới |
| 7b | Kho vừa tạo, lần mở đầu bị lỗi, mở lại app | làm nốt đúng kho đó, không tạo «Lilikan 2» |
| 7c | Tệp sổ kho mất, bản làm việc cũ còn trong `vaults/` | màn Chưa mở kho, không tạo kho trống |
| 8 | Kho trống, tác giả bấm «Đã có truyện ở máy khác?» | «Mở kho…», «Phục hồi từ bản sao lưu…» |

## Phạm vi sửa

`src-tauri/src/vault.rs`, `main.rs` (thư mục Documents, hồ sơ người dùng) và bộ thử; `app/src/app/App.svelte`, `app/src/lib/features/library/LibraryPage.svelte`, `app/src/lib/bridge/`, `vi.json`; `app/tests/vault-gate.spec.js`, `library.spec.js`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Nằm trong `vault_open` không kèm thư mục, không thêm lệnh. Kiểm nơi đồng bộ bằng đúng hàm đang dùng cho nơi sao lưu.
- Dòng về chỗ đặt kho hiện ở Thư viện tới khi tác giả ẩn; «Đổi chỗ…» chỉ hiện khi [P-A93](P-A93-chuyen-thu-muc-kho.md) đã gộp; chưa có thì ghi đường dẫn, bên gộp sau nối.
- «Đã có truyện ở máy khác?» chỉ hiện khi kho trống, theo cùng nghĩa với [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md): chưa có Truyện, bản thảo, hồ sơ, ý tưởng, Timeline. Mở kho khác từ đây thì kho trống vừa tạo ở lại, không bị xóa.
- Chưa có trong bản thiết kế: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-09; tên người dùng có dấu.
- **Ngoài miền:** hỏi cách viết, giới thiệu app ở lần đầu.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2 đỏ trước khi sửa.
- [ ] **Người kiểm:** cài trên máy sạch bằng bộ cài của [P-C29](P-C29-dong-goi-cai-dat-windows.md), một máy có Documents trong OneDrive.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thiết kế lại màn kho trống.

## Bàn giao

Điền trước khi mở PR.
