# P-B22 · Màn Chưa mở kho theo canvas A19

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) (câu `vault.locked` mới) · **Mở khóa** [P-B36](P-B36-man-4c-mo-kho-khac-khi-chua-co-ban-lam-viec.md) (phần 4c còn lại)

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
3. **4c · Không thấy thư mục kho** (`vault.not_found` hoặc thư mục `missing`): **phạm vi hẹp của phiếu này** (xem Đã chốt 12/12 dưới đây): bản làm việc đã mở được thì có **Để sau, vẫn viết**; chưa có bản làm việc thì nút viết tiếp khóa. Cả hai đều có liên kết Mở thư mục cha. Nút **Mở kho khác…** ở 4c không thuộc phiếu này mà thuộc P-B36; 4c chỉ hoàn tất khi P-B36 đạt.

Ví dụ: kho `D:\Viết\Kho Lilikan` bị OneDrive giữ → 4b; đóng OneDrive, bấm Thử lại → mở kho, vào Thư viện.

## Đã chốt (11/12, TL)

- **"Chỉ chỗ mới…" ở 4c.** **Chốt: v0 chỉ có "Để sau, vẫn viết" và liên kết mở thư mục cha;** nút Chỉ chỗ mới chờ phiếu A17 (`vault_folder_relink`), theo quyết định mặc định 11/12. (15/12: nút này nay thuộc [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) mục 7, sửa màn 4c đã gộp ở phiếu này.)
- **Khung tạm.** Chế độ khung tạm ([phien-code.md](../quy-trinh/phien-code.md) §1, 11/12): tài khoản không mở được canvas nhận được phiếu này. Dựng theo bản sao A19 mục 4 trong `docs/thiet-ke/` (canvas `1796799738-66d6`), ghi phiên bản đã chép vào Bàn giao. Nghiệm thu bằng ca đo vị trí và kích thước; phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md).

## Đã chốt (11/12 chiều, sửa 12/12 theo duyệt vòng 1 của #154, TL)

- **Không thêm thiết lập N6, không thêm mã.** Hai đường dẫn khác nhau, hai nguồn khác nhau, đều không lưu thêm gì trên đĩa:
  - **"Kho lần trước" ở 4a** = mục **sổ đăng ký kho** (MHT-05) có `open_seq` lớn nhất, như `most_recent()` của adapter. Sổ trống hoặc mục lớn nhất có `folder_exists = false` thì không hiện dòng.
  - **Đích của 4b và 4c** = **kho của lượt mở vừa lỗi**, không phải kho mở thành công gần nhất. Adapter nhớ trong bộ nhớ (một trường trong `AppState`, mất khi tắt ứng dụng) thư mục đích của lượt `vault_open` gần nhất đã xác định được đích, kể cả đích do hộp chọn gốc trả về. Mỗi lượt ghi đè giá trị cũ; **không xóa khi mở thành công** (giao diện chỉ đọc trường này ở các màn lỗi 4b, 4c, nên giá trị cũ không gây hại). Ghi ngay khi đích đã biết, trước khi mở bản làm việc, nên lượt mở trả lỗi hay trả `opened` với `folder_exists = false` đều để lại đích. Ví dụ: sổ có A (`open_seq` 5) và B (`open_seq` 7); tự mở B mất thư mục thì rơi về hộp chọn, tác giả chọn A, A bị chương trình khác giữ → `vault.locked`: 4b trỏ **A**, dù 4a vẫn nói kho lần trước là B.
- **Một lệnh đọc mới, làm trong phiếu này (thay phiếu C14, đã bỏ).** `vault_last_get` (query, đã ghi ở `lenh_nen_v0.toml`): không tham số; trả `{ last_opened, last_attempt }`, mỗi phần là `Option` của `{ vault_folder, folder_exists }` (kiểu `VaultLastGetReq`, `VaultLastGetRes`). `last_opened` cho 4a, `last_attempt` cho 4b, 4c. "Mở lại" ở 4a và "Thử lại" ở 4b gọi `vault_open` với `vault_folder` của phần tương ứng; Thử lại giữ nguyên `op_id` của lượt lỗi (do giao diện giữ).
- **`folder_exists` là kiểm trực tiếp, không đọc từ sổ.** `RegistryEntry` không có trường này. Lệnh kiểm thư mục thật lúc gọi (`Path::is_dir()` trên đường dẫn đã chuẩn hóa); ổ rời chưa cắm cho `false`.
- **Lệnh chỉ đọc.** Thêm `Registry::peek` (lấy khóa sổ ngắn `vaults.lock`, đọc `vaults.json`, **không** gọi `recover()` của P-B11, không ghi). Không dùng `Registry::lock`, vì nó chạy phục hồi dựng kho dở. Không tăng `open_seq`, không mở kho nào, không đụng khóa của kho khác.

## Đã chốt (12/12, thu hẹp 4c sau Dừng vá vòng 3, TL, chủ dự án chọn)

- **Hướng.** Phiếu dùng hết ba vòng, còn 1 Chặn về 4c (ca tái hiện của người duyệt: từ 4a chọn kho A vừa mất thư mục, nhận `vault.not_found`, 4c có 0 nút **Mở kho khác…**). Theo `duyet-pr.md` §7 mục 4: **gộp phần đã qua kiểm, tách phần còn lỗi thành phiếu mới.** Nguyên nhân thực: chốt 4c (Mở kho khác… làm nút chính khi chưa có bản làm việc) được ghi ở bình luận TL 07:54, sau commit `2d681a4` đang duyệt, trong khi phiếu và Bàn giao của commit ấy vẫn theo chốt 11/12.
- **Phần P-B22 làm và qua kiểm:** 4a, 4b, lệnh `vault_last_get`, `Registry::peek`, đích lượt mở gần nhất, quyền giữ lượt (ca B1), và 4c ở dạng hẹp: dựng đúng theo `2d681a4` (liên kết Mở thư mục cha dùng đích `last_attempt`; **Để sau, vẫn viết** chỉ khi bản làm việc đã mở; chưa có bản làm việc thì nút viết tiếp khóa). Ca nghiệm thu 4c của phiếu này chỉ gồm hai ca hiện có trên `2d681a4`.
- **Phần chuyển sang P-B36:** nút **Mở kho khác…** ở 4c khi chưa có bản làm việc (nút chính, nhận focus đầu), hủy hộp chọn giữ 4c với đích cũ, chọn kho B thì mở B. Người duyệt P-B22 **không** ghi Chặn cho phần này nữa.
- **Hệ quả đã biết, chấp nhận:** giữa lúc P-B22 vào `main` và P-B36 vào `main`, 4c khi chưa có bản làm việc chỉ còn liên kết Mở thư mục cha. Ứng dụng chưa phát hành, nên chấp nhận; P-B36 mở khóa ngay khi P-B22 gộp.
- **Việc kỹ thuật cho người nhận tiếp P-B22:** PR #167 đang xung đột với `main` ở `app/src/app/App.svelte` (P-B21 đã gộp). Gộp `main` vào nhánh, giữ cả hai bên, chạy lại ca B1 và bộ Playwright trước khi chuyển sang sẵn sàng duyệt. Người duyệt xét lại đúng phần đổi, không tính thêm vòng cho phần 4c đã chuyển.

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
- [x] Ca: hủy hộp chọn → 4a (có dòng Kho lần trước khi sổ có mục); `vault.locked` → 4b trỏ đích `last_attempt`, Thử lại gửi lại cùng `op_id` và cùng thư mục (kể cả khi đích do hộp chọn trả về); thư mục `missing` (kể cả `opened` với `folder_exists = false`) hoặc `vault.not_found` → 4c trỏ đích `last_attempt` (liên kết Mở thư mục cha; **Để sau, vẫn viết** chỉ dùng được khi bản làm việc đã mở; nút Mở kho khác… ở 4c thuộc P-B36, không kiểm ở đây)
- [x] Ca: bàn phím tới đủ các nút; nút chính nhận focus đầu
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Luồng Chỉ chỗ mới đầy đủ (F7, bước 5, lệnh `vault_folder_relink` của A17; nay ở [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) mục 7); tạo kho mới đã có ở P-B11; nút **Mở kho khác…** ở 4c khi chưa có bản làm việc (P-B36).

## Bàn giao

- **Đã đọc** 6/6 mục bước + 3/3 mục phiếu. Đọc thêm `duyet-pr.md` §§1, 7 để đối chiếu CI và Dừng vá, cùng mục Đã chốt và Nghiệm thu từ PR TL #178 để giữ phạm vi khi giải quyết xung đột. Đã đọc báo cáo vòng 3 và các quyết định trên PR #167.
- **Đã xong** Đã rebase và giữ luồng đọc sự cố P-B21 cùng quyền giữ lượt P-B22. Hai nút 4a dùng chung hộp chọn và `vault_open` của P-B11: mở kho tương ứng nếu thư mục đã đăng ký, còn lại đi qua luồng dựng hiện hành. Hủy hộp chọn 4b giữ đích và `op_id` của lượt lỗi. Phạm vi 4c theo PR #178: liên kết mở thư mục cha theo đích của lượt mở, nút viết tiếp chỉ bật khi đã có bản làm việc.
- **Kiểm** Bộ kiểm cục bộ theo AGENTS.md và 202 ca Playwright đạt. Ca `vault-gate.spec.js -g 'attempted directory after opened'` đỏ khi nhấn viết tiếp hai lần trước khi IPC sự cố trả về: hai lần đọc điểm viết tiếp. Sau khi dùng cùng cổng giữ lượt, ca chỉ đọc một lần. Ca B1 kiểm chọn B và hủy rồi thử lại đúng A.
- **Còn mở** P-B36 phụ trách nút **Mở kho khác…** ở 4c khi chưa có bản làm việc. Theo dõi P-B35 cho ca Windows `b33_native_close_latency`. Kiểm Explorer trên Windows thật và đối chiếu hình A19 `1796799738-66d6` theo lô. Ảnh ở `app/screenshots/P-B22/`.
- **Tiêu hao** Không có số đo hạn mức 5 giờ và ngữ cảnh cao nhất. Bốn phiên thực hiện kể cả lượt này.

### Chỗ lệch bản sao

- 4c dùng liên kết mở thư mục cha theo chốt TL. “Để sau, vẫn viết” là nút chính khi bản làm việc đã mở.
- Cỡ chữ 16/13 px của bản sao dùng token 15/14 px. Nút phụ dùng kích cỡ và nền của Button chung. Màn lấp đầy chiều cao sau dải khung.
