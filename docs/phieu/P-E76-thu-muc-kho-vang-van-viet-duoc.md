# P-E76 · Ổ chứa kho chưa cắm vẫn mở được Truyện và viết tiếp

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** khởi động app, màn 4c của A19.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 18:17, câu 1 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md): thay quyết định 07/12 «thư mục kho không còn thì hiện hộp chọn», về đúng đặc tả 02/12 §5 và F7.

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B22](P-B22-man-chua-mo-kho-theo-a19.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**9 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E76`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 156–196 | 156–196 | 206 |
| 2 | `src-tauri/src/vault.rs` | dòng 228–262 | 228–262 | 156 |
| 3 | `src-tauri/src/backup.rs` | dòng 178–290 | 178–290 | 271 |
| 4 | `src-tauri/src/vault/relink.rs` | dòng 1–96 | 1–96 | 277 |
| 5 | `app/src/app/App.svelte` | dòng 256–276 | 256–276 | 90 |
| 6 | `app/src/app/App.svelte` | dòng 1036–1125 | 1036–1125 | 299 |
| 7 | `app/src/app/VaultGate.svelte` | dòng 120–228 | 120–228 | 178 |
| 8 | `app/src/lib/features/settings/VaultFolderRecovery.svelte` | dòng 1–258 | 1–258 | 646 |
| 9 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 163–175 | 163–175 | 247 |

## Mục tiêu

Kho ở ổ `E:` chưa cắm. Mở Lilikan: màn «Không thấy thư mục kho» nêu đúng `E:\Kho Lilikan`. Bấm «Để sau, vẫn viết» thì về đúng Chương, đúng con trỏ, gõ và lưu được. Hôm sau cắm ổ lại, mở app: không hỏi gì, sao lưu chạy tiếp. Nay app hiện hộp chọn thư mục; bấm Hủy thì không có lối nào vào bản đang viết.

## Bất biến

1. **Mất thư mục kho không chặn viết.** Bản làm việc nằm ở vùng dữ liệu của app, không phụ thuộc thư mục kho.
2. Không tự đổi, không tự dựng thư mục kho khi tác giả chưa chọn.
3. Không bật hộp chọn thư mục khi tác giả chưa bấm nút nào.
4. Nối lại, dựng lại lỗi giữa chừng thì đường dẫn cũ còn nguyên.
5. Bản làm việc không mở được (đang bị giữ, hỏng, định dạng mới hơn) thì **không** coi là mất thư mục: báo đúng lỗi đó.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Có hai kho, kho gần nhất mất thư mục | vẫn mở kho gần nhất, không nhảy sang kho kia |
| 3 | «Để sau, vẫn viết», đóng, mở lại khi ổ vẫn vắng | màn 4c hiện lại một lần, không nhiều hơn |
| 4 | Đang viết sau «Để sau» | thanh trạng thái ghi «Sao lưu tạm dừng · không thấy thư mục kho», bấm mở lại lựa chọn |
| 5 | «Chỉ chỗ mới…» đúng thư mục đã dời | nối lại, sao lưu chạy tiếp, màn hiện đường dẫn mới |
| 6 | «Chỉ chỗ mới…» vào thư mục của kho khác, hoặc chưa từng có bản sao lưu | báo đúng lý do, không ghi gì |
| 7 | «Dựng lại thư mục…» vào thư mục trống; vào thư mục có tệp | dựng xong thành thư mục kho mới; thư mục có tệp thì từ chối, nói rõ |
| 8 | Cắm lại ổ trong lúc đang mở màn 4c, bấm Thử lại | vào thẳng, không hỏi |
| 9 | Bản làm việc bị tiến trình khác giữ | màn 4b, không phải 4c |
| 10 | Ổ `E:` là ổ khác, có thư mục trùng tên của kho khác | như ca 6 khi nối; mở bản làm việc vẫn viết được, không sao lưu đè |

## Phạm vi sửa

`src-tauri/src/vault.rs`, `vault/relink.rs`, `backup.rs` (biên nhận thêm `vault_folder`) và bộ thử; `app/src/app/VaultGate.svelte`, `App.svelte`, `app/src/lib/features/settings/VaultFolderRecovery.svelte`, `app/src/lib/bridge/`; `app/tests/vault-gate.spec.js`; dòng «Khởi động không chỉ định kho» ở `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` (phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- `vault_open` không kèm thư mục: kho mở gần nhất mà bản làm việc mở được thì trả `opened` với `folder_exists = false`; vỏ đã có sẵn đường vào màn 4c và «Để sau, vẫn viết». Bỏ `require_folder` ở lượt tự mở.
- **Nối thật hai lệnh** `vault_folder_relink`, `vault_rebuild_folder` ở màn 4c và Cài đặt: hai nút này trong app thật chưa hiện, vì biên nhận chưa trả `vault_folder`. Thêm trường đó, cập nhật sổ kho cùng lượt.
- `vault_folder_relink` nay đòi gói Toàn Thư viện có sẵn ở thư mục mới. Chỉ có gói Truyện của cùng kho (thư mục con mang đúng `vault_id`) thì cũng nhận.
- Dựng lại xong thì thư mục đó là thư mục kho mới.
- Thứ tự với [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md): cùng sửa `vault.rs`, `VaultGate.svelte`; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-11.
- **Ngoài miền:** bộ tệp bị sửa từ bên ngoài (luồng nhập có xem trước); ổ mạng.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt qua IPC thật; ca 1, 2, 5, 7 đỏ trước khi sửa. Ca `startup_shows_the_picker_when_the_recent_vault_folder_is_gone` đổi kỳ vọng theo ca 1 (phiếu cho phép).
- [ ] **Người kiểm:** ca 1, 3, 5 với ổ USB thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chuyển kho khi thư mục cũ còn ([P-A93](P-A93-chuyen-thu-muc-kho.md)).

## Bàn giao

Điền trước khi mở PR.
