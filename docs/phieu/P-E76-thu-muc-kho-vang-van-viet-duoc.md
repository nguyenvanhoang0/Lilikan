# P-E76 · Ổ chứa kho chưa cắm vẫn mở được Truyện và viết tiếp

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** khởi động app, màn 4c của A19.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 18:17, câu 1 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md): thay quyết định 07/12 «thư mục kho không còn thì hiện hộp chọn», về đúng đặc tả 02/12 §5 và F7. TL sửa theo mô phỏng [#1212](https://github.com/nguyenvanhoang0/Lilikan/pull/1212) 29/12. TL sửa theo mô phỏng [#1232](https://github.com/nguyenvanhoang0/Lilikan/pull/1232) 29/12.

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Mô phỏng** #1232 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B22](P-B22-man-chua-mo-kho-theo-a19.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp); **Mở khóa** [P-E90](P-E90-noi-lai-thu-muc-kho.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**11 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E76`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 156–196 | 156–196 | 206 |
| 2 | `src-tauri/src/vault.rs` | dòng 228–262 | 228–262 | 156 |
| 3 | `app/src/app/App.svelte` | dòng 258–278 | 258–278 | 90 |
| 4 | `app/src/app/App.svelte` | dòng 1043–1132 | 1043–1132 | 299 |
| 5 | `app/src/app/VaultGate.svelte` | dòng 120–228 | 120–228 | 178 |
| 6 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 163–175 | 163–175 | 247 |
| 7 | `src-tauri/src/tests.rs` | dòng 595–640 | 595–640 | 194 |
| 8 | `src-tauri/src/tests.rs` | dòng 745–790 | 745–790 | 149 |
| 9 | `app/src/app/App.svelte` | dòng 1402–1413 | 1402–1413 | 23 |
| 10 | `app/src/app/App.svelte` | dòng 1118–1150 | 1118–1150 | 103 |
| 11 | `app/tests/vault-gate.spec.js` | dòng 640–665 | 640–665 | 75 |

## Mục tiêu

Kho ở ổ `E:` chưa cắm. Mở Lilikan: màn «Không thấy thư mục kho» nêu đúng `E:\Kho Lilikan`. Bấm «Để sau, vẫn viết» thì về đúng Chương, đúng con trỏ, gõ và lưu được. Hôm sau cắm ổ lại, mở app: không hỏi gì, sao lưu chạy tiếp. Nay app hiện hộp chọn thư mục; bấm Hủy thì không có lối nào vào bản đang viết.

## Bất biến

1. **Mất thư mục kho không chặn viết.** Bản làm việc nằm ở vùng dữ liệu của app, không phụ thuộc thư mục kho.
2. Không tự đổi, không tự dựng thư mục kho khi tác giả chưa chọn.
3. Đã từng mở một kho thì không bật hộp chọn thư mục khi tác giả chưa bấm nút nào; chưa từng có kho là việc của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md).
4. Bản làm việc không mở được (đang bị giữ, hỏng, định dạng mới hơn) thì **không** coi là mất thư mục: báo đúng lỗi đó.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Có hai kho, kho gần nhất mất thư mục | vẫn mở kho gần nhất, không nhảy sang kho kia |
| 3 | «Để sau, vẫn viết», đóng, mở lại khi ổ vẫn vắng | màn 4c hiện lại một lần, không nhiều hơn |
| 4 | Cắm lại ổ trong lúc đang mở màn 4c, bấm «Thử lại» (nút thêm, ghi Chỗ lệch) | vào thẳng, không hỏi |
| 5 | Bản làm việc bị tiến trình khác giữ; hỏng; định dạng mới hơn | màn 4b; màn lỗi đúng mã, có «Mở kho khác…»; hộp chọn không tự bật lần nào |

## Phạm vi sửa

`src-tauri/src/vault.rs` và bộ thử; `app/src/app/VaultGate.svelte`, `App.svelte`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; `app/tests/vault-gate.spec.js`; dòng «Khởi động không chỉ định kho» ở `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` (phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- `vault_open` không kèm thư mục: kho mở gần nhất mà bản làm việc mở được thì trả `opened` với `folder_exists = false`; vỏ đã có sẵn đường vào màn 4c và «Để sau, vẫn viết». Bỏ phép kiểm thư mục và bỏ hộp chọn sau **mọi** lỗi tự mở; giữ `record_attempt`, vì màn 4c lấy đường dẫn từ đó.
- Tự mở lỗi khác thì trả đúng lỗi, vỏ hiện màn theo mã; màn lỗi chung thêm «Mở kho khác…», dùng lại `chooseVaultFolder`; hộp chọn lỗi thì hiện lỗi tại màn.
- Ở 4c khi bản làm việc đã mở được có liên kết phụ «Mở kho khác…» sau hai nút chính, dùng lại `chooseVaultFolder` (chủ dự án chốt 29/12, Quyết định TL 22:00 ở #1248). Hủy hộp chọn thì ở lại 4c.
- «Thử lại» ở 4c dùng lại `retryLocked`, giữ `op_id` và nơi đến.
- Thứ tự với [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md): cùng sửa `vault.rs`, `VaultGate.svelte`; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-11.
- **Ngoài miền:** bản làm việc bị xóa hẳn (phục hồi ở P-E71); bộ tệp bị sửa từ bên ngoài (luồng nhập có xem trước); ổ mạng.

## Tiến độ

- [x] Kế hoạch: bỏ qua theo lam-tu-dong.md mục 4 (mô phỏng đã duyệt)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt qua IPC thật; ca 1, 2, 5 đỏ trước khi sửa. Ba ca đổi kỳ vọng (phiếu cho phép): `startup_shows_the_picker_when_the_recent_vault_folder_is_gone`, `locked_vault_does_not_block_the_startup_picker`, `b22_last_attempt_tracks_picker_instead_of_the_recent_vault`.
- [ ] **Người kiểm:** ca 1, 3 với ổ USB thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1248 đã duyệt Đạt.

## Không làm

Nối lại, dựng lại thư mục kho, báo ở thanh trạng thái ([P-E90](P-E90-noi-lai-thu-muc-kho.md)); chuyển kho khi thư mục cũ còn ([P-A93](P-A93-chuyen-thu-muc-kho.md)).

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 mục Rust, 1/1 mục TS, 11/11 mục phiếu, báo cáo #1232. Đọc thêm: `n1_vault/opening.rs` (mã lỗi khi mở, `folder_exists`) và khung của `package_jobs/automatic.rs` để viết bộ thử.
- **Đã xong** `vault_open` không kèm thư mục luôn trả kết quả của kho gần nhất: thư mục vắng thì `opened` với `folder_exists = false`, bản làm việc không mở được thì đúng mã lỗi. Hộp chọn chỉ còn tự bật khi chưa từng mở kho. Màn 4c có «Thử lại» và liên kết phụ «Mở kho khác…» (Quyết định TL 22:00); màn lỗi chung có «Mở kho khác…» và báo lỗi của hộp chọn ngay tại màn. Đã sửa câu hợp đồng.
- **Kiểm** Bảng «ca → bộ thử» và kết quả bộ kiểm đầy đủ ở PR #1248. Ba ca được phép đổi kỳ vọng cũng đổi tên: `startup_opens_the_recent_vault_when_its_folder_is_gone`, `locked_recent_vault_is_reported_without_the_picker`, `b22_last_attempt_tracks_the_chosen_vault_instead_of_the_recent_one`. `B36 4c keeps writing in the open workspace (regression)` bỏ dòng cấm «Mở kho khác…» theo quyết định đó. Chưa thử ổ tháo rời trên Windows: ô Người kiểm.
- **Chỗ lệch bản sao** (A19 4c, canvas `1798520565-0dc5`): thêm «Thử lại» trước nút chính (Bảng ca 4) và «Mở kho khác…» cạnh «Mở thư mục cha»; chỉ hiện khi bản làm việc đã mở được. Nợ hình: `no-hinh/P-E76.md`; ảnh ở `app/screenshots/P-E76/`.
- **Điểm nối** P-E90 thêm nối lại, dựng lại vào 4c. P-E71 bỏ hộp chọn khi chưa từng có kho, còn ở nhánh `pick_folder` của `open_vault`.
- **Tiêu hao** Một phiên. Không có số đo hạn mức và ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
- **Câu hỏi cho TL** Màn lỗi chung: chọn kho khác thì về điểm Viết tiếp của kho đó, như 4b (4c khi chưa mở được bản làm việc thì về Thư viện, P-B36). Giữ như 4b không?

**Đóng phiếu (TL, 30/12):** PR #1248 đã gộp vào `main` qua PR ghép #1298. TL trả lời: giữ như 4b, chọn kho khác thì về điểm Viết tiếp của kho đó. Màn lỗi chung làm tiếp ở [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md).
