# P-B22 · Màn Chưa mở kho theo canvas A19

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) (câu `vault.locked` mới) · **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B22`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A19 trên canvas gốc.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | Màn Chưa mở kho | 147–172 | 258 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Bàn giao › khối B05-R3. | 68–68 | 77 |
| 3 | `app/src/app/VaultStatusPage.svelte` | toàn tệp | 1–122 | 297 |

Ngoài bảng: `src-tauri/src/vault.rs` (`Registry::most_recent` và `open_vault`) để dựng lệnh `vault_last_get`; không đọc cả tệp.

## Mục tiêu

Thay trang trạng thái tạm hiện nay bằng màn Chưa mở kho theo canvas A19 mục 4 (B05-R3). Thanh điều hướng chỉ còn Cài đặt và Trợ giúp.

1. **4a · Chưa mở kho nào** (hủy hộp chọn, lần đầu dùng): giải thích kho là gì, nút Mở kho… (chính) và Tạo kho mới…; dòng "Kho lần trước: <đường dẫn> · Mở lại" nếu có.
2. **4b · Kho đang bị một chương trình khác giữ** (`vault.locked`): Thử lại (chính, giữ `op_id`), Mở kho khác…, liên kết Mở thư mục kho.
3. **4c · Không thấy thư mục kho** (`vault.not_found` hoặc thư mục `missing`): Chỉ chỗ mới… (chính), Để sau, vẫn viết.

Ví dụ: kho `D:\Viết\Kho Lilikan` bị OneDrive giữ → 4b; đóng OneDrive, bấm Thử lại → mở kho, vào Thư viện.

## Đã chốt (11/12, TL)

- **"Chỉ chỗ mới…" ở 4c.** **Chốt: v0 chỉ có "Để sau, vẫn viết" và liên kết mở thư mục cha;** nút Chỉ chỗ mới chờ phiếu A17 (`vault_folder_relink`), theo quyết định mặc định 11/12.
- **Khung tạm.** Chế độ khung tạm ([phien-code.md](../quy-trinh/phien-code.md) §1, 11/12): tài khoản không mở được canvas nhận được phiếu này. Dựng theo bản sao A19 mục 4 trong `docs/thiet-ke/` (canvas `1796799738-66d6`), ghi phiên bản đã chép vào Bàn giao. Nghiệm thu bằng ca đo vị trí và kích thước; phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md).

## Đã chốt (11/12 chiều, sửa 12/12 theo duyệt vòng 1 của #154, TL)

- **Không thêm thiết lập N6, không thêm mã.** Hai đường dẫn khác nhau, hai nguồn khác nhau, đều không lưu thêm gì trên đĩa:
  - **"Kho lần trước" ở 4a** = mục **sổ đăng ký kho** (MHT-05) có `open_seq` lớn nhất, như `most_recent()` của adapter. Sổ trống hoặc mục lớn nhất có `folder_exists = false` thì không hiện dòng.
  - **Đích của 4b và 4c** = **kho của lượt mở vừa lỗi**, không phải kho mở thành công gần nhất. Adapter nhớ trong bộ nhớ (một trường trong `AppState`, mất khi tắt ứng dụng) thư mục đích của lượt `vault_open` gần nhất đã xác định được đích, kể cả đích do hộp chọn gốc trả về. Mỗi lượt ghi đè giá trị cũ; **không xóa khi mở thành công** (giao diện chỉ đọc trường này ở các màn lỗi 4b, 4c, nên giá trị cũ không gây hại). Ghi ngay khi đích đã biết, trước khi mở bản làm việc, nên lượt mở trả lỗi hay trả `opened` với `folder_exists = false` đều để lại đích. Ví dụ: sổ có A (`open_seq` 5) và B (`open_seq` 7); tự mở B mất thư mục thì rơi về hộp chọn, tác giả chọn A, A bị chương trình khác giữ → `vault.locked`: 4b trỏ **A**, dù 4a vẫn nói kho lần trước là B.
- **Một lệnh đọc mới, làm trong phiếu này (thay phiếu C14, đã bỏ).** `vault_last_get` (query, đã ghi ở `lenh_nen_v0.toml`): không tham số; trả `{ last_opened, last_attempt }`, mỗi phần là `Option` của `{ vault_folder, folder_exists }` (kiểu `VaultLastGetReq`, `VaultLastGetRes`). `last_opened` cho 4a, `last_attempt` cho 4b, 4c. "Mở lại" ở 4a và "Thử lại" ở 4b gọi `vault_open` với `vault_folder` của phần tương ứng; Thử lại giữ nguyên `op_id` của lượt lỗi (do giao diện giữ).
- **`folder_exists` là kiểm trực tiếp, không đọc từ sổ.** `RegistryEntry` không có trường này. Lệnh kiểm thư mục thật lúc gọi (`Path::is_dir()` trên đường dẫn đã chuẩn hóa); ổ rời chưa cắm cho `false`.
- **Lệnh chỉ đọc.** Thêm `Registry::peek` (lấy khóa sổ ngắn `vaults.lock`, đọc `vaults.json`, **không** gọi `recover()` của P-B11, không ghi). Không dùng `Registry::lock`, vì nó chạy phục hồi dựng kho dở. Không tăng `open_seq`, không mở kho nào, không đụng khóa của kho khác.

## Phạm vi sửa

`app/src/app/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `src-tauri/src/vault.rs` chỉ phần lệnh `vault_last_get`, `Registry::peek`, dòng ghi đích trong `open_vault` và `open_entry` (chữ ký IPC của `vault_open` giữ nguyên) và bộ thử của chúng; `src-tauri/src/main.rs` chỉ dòng đăng ký lệnh trong `register_commands`; `src-tauri/src/state.rs` chỉ trường nhớ đích lượt mở gần nhất; phần nối cầu `WritingCommands` (mẫu giả và bản Tauri thật) cho lệnh này; kiểu TS sinh ra (`VaultLastGetReq`, `VaultLastGetRes`) commit cùng PR.

## Hợp đồng

Thêm một lệnh đọc `vault_last_get` (xem Đã chốt) và đăng ký nó ở `main.rs`; không đổi lệnh có sẵn, không đổi mã lỗi.

## Dữ liệu

Không đổi: "kho lần trước" đọc sổ đăng ký kho có sẵn (`vaults.json`), không thêm bảng, cột, thiết lập hay migration.

## Miền hỗ trợ

- Trong miền: đường dẫn kho tiếng Việt có dấu, dài; ổ đĩa rời chưa cắm.
- Ngoài miền: kho trên ổ mạng.

## Tiến độ

- [x] Lệnh `vault_last_get`, `Registry::peek`, đăng ký IPC, nối cầu và bộ thử Rust (sổ trống, hai mục, mục lớn nhất mất thư mục, đích lượt lỗi khác kho lần trước)
- [x] 4a, 4b, 4c
- [x] Ca Playwright đo vị trí và kích thước 4a, 4b, 4c; ảnh chụp đính vào PR (khung tạm)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Ca Rust: `last_opened` là mục `open_seq` lớn nhất; sổ trống trả hai phần none; không đổi `open_seq`; không chạy phục hồi và không ghi sổ (so sánh `vaults.json` và thư mục `vaults.staging` trước và sau, kể cả khi sổ có mục `pending`)
- [x] Ca Rust: sổ có A (5) và B (7); B mất thư mục, hộp chọn trả A, A bị khóa → `last_attempt` là A với `folder_exists = true`, `last_opened` là B với `folder_exists = false`; sau đó một lượt mở thành công vẫn để `last_attempt` là đích của lượt đó (không xóa)
- [x] Ca Rust: 4a bấm Mở lại B, thư mục B đã đổi tên → `vault_open` trả `opened` với `folder_exists = false`, `last_attempt` là B với `folder_exists = false`; 4c dùng nó cho liên kết mở thư mục cha
- [x] Ca Rust: thư mục của mục lớn nhất bị gỡ sau lần mở cuối → `folder_exists = false` (kiểm thật, không đọc từ sổ)
- [x] Ca qua Tauri: gọi `vault_last_get` bằng `invoke` đã đăng ký (không gọi hàm trực tiếp); sổ rỗng trả `{ last_opened: null, last_attempt: null }`
- [x] Ca: hủy hộp chọn → 4a (có dòng Kho lần trước khi sổ có mục); `vault.locked` → 4b trỏ đích `last_attempt`, Thử lại gửi lại cùng `op_id` và cùng thư mục (kể cả khi đích do hộp chọn trả về); thư mục `missing` (kể cả `opened` với `folder_exists = false`) hoặc `vault.not_found` → 4c trỏ đích `last_attempt`
- [x] Ca: bàn phím tới đủ các nút; nút chính nhận focus đầu
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Luồng Chỉ chỗ mới đầy đủ (F7, bước 5, lệnh `vault_folder_relink` của A17); tạo kho mới đã có ở P-B11.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 3/3 mục phiếu, 1/1 Rust và 1/1 TypeScript. Đọc thêm A19 HTML §4 và CSS liên quan để đo, quyết định PR #117, #134, #154 để đối chiếu phạm vi, danh mục và sổ sở hữu để tra hợp đồng, khung Bàn giao và danh sách duyệt L2 để tự kiểm.
- **Đã xong** 4a đọc mục có `open_seq` lớn nhất và chỉ hiện khi thư mục còn; 4b thử đúng đích, cùng `op_id`; 4c cho viết tiếp khi có bản làm việc. Chủ dự án đã duyệt hai cầu nối desktop riêng cho hộp chọn và Explorer. Explorer chỉ nhận đích lượt mở hiện hành hoặc thư mục cha. Màn chẩn đoán giữ tuyến riêng. Ảnh 4a, 4b, 4c ở `app/screenshots/P-B22/`.
- **Kiểm** 7 ca Rust P-B22, 26 ca Playwright kho và 34 ca khung/luồng viết. Kiểm cục bộ theo AGENTS.md đạt. Môi trường dùng gói có sẵn ở workspace vì script thiết lập thiếu `sudo`. Tự kiểm L2 đã đối chiếu các quyết định, chạy đỏ trước cho hành vi mới, sửa ở nguồn đích và ở cổng khởi động.
- **Còn mở** Đối chiếu hình theo lô với canvas A19 `1796799738-66d6`, ghi nợ hình khi gộp. Kiểm thao tác mở Explorer trên Windows thật.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo. Một lượt kiểm cổng dừng, một lượt thực hiện.

### Chỗ lệch bản sao

- 4c thay “Chỉ chỗ mới…” bằng liên kết mở thư mục cha theo chốt TL; chuyển “Để sau, vẫn viết” thành nút chính khi có bản làm việc.
- Cỡ chữ 16/13 px của bản sao dùng token 15/14 px gần nhất. Nút phụ dùng nền, đệm và bo góc của Button chung. Hộp 420 px trong bảng là khung minh họa; màn thật lấp đầy chiều cao sau dải khung.

**Câu hỏi cho chủ dự án:** Khi nhận `vault.not_found` trước lúc giữ được bản làm việc, 4c khóa nút viết tiếp và vẫn cho mở thư mục cha. Nếu cần đường quay lại hộp chọn ngay tại 4c trong ca này, xin chốt nhãn và vị trí.
