# P-B26 · Cài đặt › Dữ liệu: kho, sao lưu và phục hồi theo canvas B4

- **Tạo lúc** 2026-12-15 15:40 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/app/` (trang Cài đặt mới, thanh điều hướng, màn 4c), `app/src/lib/bridge/` (cầu sao lưu và bản mẫu), `app/src/lib/i18n/vi.json`, [P-T05](P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md) (nguồn thiết kế).
- **Bản sửa của** Không có.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-T05](P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md) (đã đạt 15/12 16:17); **Mở khóa** P-B28 (nối lệnh thật, sau [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md)) và phiếu dựng màn nhập, xuất

## Mục lục đọc

**8 mục · khoảng 6.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B26`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao. Bản sao bảng B4 ở `docs/thiet-ke/bang/B4-Cai-dat.dc.html` (có từ 15/12, PR #257); chữ của bảng ở mục 1.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | toàn tệp | 1–324 | 3.205 |
| 2 | `docs/phieu/P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md` | Việc cần vẽ | 24–39 | 366 |
| 3 | `docs/phieu/P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md` | Bàn giao | 64–72 | 335 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 630–643 | 624 |
| 5 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích › khối Phục hồi Toàn Thư viện. | 652–656 | 274 |
| 6 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 26–39 | 26–39 | 571 |
| 7 | `app/src/lib/bridge/commands.ts` | toàn tệp | 1–61 | 207 |
| 8 | `app/src/app/Navbar.svelte` | toàn tệp | 1–322 | 808 |

Ngoài bảng: `docs/phieu/P-B36-man-4c-mo-kho-khac-khi-chua-co-ban-lam-viec.md` Bàn giao (tên tệp màn 4c sau khi gộp, cách giữ quyền lượt mở); `docs/quy-trinh/mien-ho-tro.md` MHT-06, MHT-09.

## Mục tiêu

Tác giả vào Cài đặt › Dữ liệu › Kho và sao lưu, thấy trạng thái sao lưu (bốn trạng thái) và độ phủ từng phạm vi, bấm Sao lưu ngay, Thử lại, Đổi nơi lưu, bật tắt nhật ký trong bản sao lưu, phục hồi Toàn Thư viện thành một kho mới qua ba bước, và theo dõi việc ở thẻ việc nền; màn 4c khi đã có bản làm việc có thêm «Chỉ chỗ mới…» và «Dựng lại bộ tệp từ bản làm việc…». Kiểm bằng ca Playwright trên cầu mẫu và bảng Nghiệm thu.

## Việc cần làm

1. **Trang Cài đặt.** Tuyến `settings` (`#/settings/data`) và đích cho nút Cài đặt ở thanh điều hướng (ghi chú ở `Navbar.svelte` nói Cài đặt chưa có đích). Chỉ dựng nhóm **Dữ liệu** và tab **Kho và sao lưu**; các nhóm và tab khác trong B4 là khung chạy thử, không dựng và không hiện mục «sắp có». Nút «Trở lại <chỗ đang viết>» giữ chỗ cũ.
2. **Thẻ trạng thái sao lưu** theo `backup_state` (`up_to_date`, `pending`, `running`, `failed`): chữ, hình dạng và nút khác nhau, không chỉ màu. `pending` có «Sao lưu ngay»; `running` không nút và độ phủ vẫn là gói trước; `failed` có «Thử lại» (lượt mới với `op_id` mới: `failed` là kết quả đã trả, có thể từ lượt tự sao lưu không có `op_id` của giao diện; MHT-06 chỉ gửi lại cùng `op_id` khi lượt đầu chưa trả kết quả) và «Đổi nơi lưu…». Chưa có gói nào: «Chờ sao lưu», cột gói gần nhất ghi «Chưa có».
3. **Bảng độ phủ** mỗi phạm vi một dòng (Toàn Thư viện và từng Truyện): gói hoàn chỉnh gần nhất, trạng thái, «Sao lưu ngay» theo phạm vi (vô hiệu khi đang chạy).
4. **Nơi lưu gói, giữ thế hệ, nhật ký.** Nơi lưu gói và «Đổi nơi lưu…» (hộp chọn thư mục); «Giữ thế hệ» chỉ hiển thị «5 gói mỗi Truyện» (tham số `the_he_sao_luu`, không có điều khiển); công tắc «Đưa nhật ký vào bản sao lưu kho» ứng với thiết lập `journal.in_backup`.
5. **Phục hồi Toàn Thư viện** ba bước: chọn thế hệ (2–3 gói: thẻ chọn; từ 4 gói: danh sách thả xuống, mỗi mục ghi ngày giờ và mốc) → xem lại (thế hệ, mốc, phạm vi, có kèm nhật ký, kết quả «một kho mới») → đã phục hồi (kho mới thêm vào danh sách, «Mở kho mới», chỉ mục «Đang cập nhật…»). Chưa có gói Toàn Thư viện: khung riêng với «Sao lưu toàn Thư viện». Luôn tạo kho mới; không có đường ghi đè kho đang mở. Gói hỏng hoặc thiếu ảnh: không thêm kho.
6. **Thẻ việc nền dùng chung** (một thành phần cho sao lưu, phục hồi; nhập và xuất dùng lại ở phiếu sau): chờ, đang chạy (thanh chạy **không** phần trăm), xong, lỗi, đã dừng. Thu gọn thành một ô trên thanh trạng thái; lỗi sao lưu vẫn hiện ở thanh trạng thái sau khi đóng thẻ. Tiến độ đọc bằng `vault_job_status`.
7. **Màn 4c mở rộng** (khi đã có bản làm việc): «Chỉ chỗ mới…» là nút chính và nhận focus đầu (`vault_folder_relink`; thư mục thuộc kho khác → `vault.id_mismatch`, chưa ghi gì); liên kết «Dựng lại bộ tệp từ bản làm việc…» (`vault_rebuild_folder`, chọn nơi tạo); hộp «Đã nối lại thư mục kho». Chưa có bản làm việc: giữ nguyên P-B36, không thêm hai đường.
8. **Câu lỗi phần sao lưu và phục hồi**, mỗi mã một câu và một nút theo bảng lỗi B4: `io.disk_full` (Đổi nơi lưu…), `op.timeout` / `share_violation` (Thử lại), `io.unreadable` / `target_lost` (Chọn lại nơi lưu…), `input.invalid` / `path_rejected` (Chọn thư mục khác…), `io.permission` (Chọn thư mục khác…), `io.unreadable` / `synced_destination` (Chọn thư mục trên máy…), `vault.format_newer` (Đóng), `conflict.state`, `vault.id_mismatch`, `op.cancelled` (Chạy lại). Chữ lấy từ `vi.json` qua `t()`; không hiện mã cho tác giả.
9. **Cầu và bản mẫu.** Thêm vào `app/src/lib/bridge/` một bộ lệnh sao lưu (đã sinh sẵn ở `gen/commands.ts`) cùng bản mẫu trả đủ bốn trạng thái, lỗi và việc nền cho Playwright; bản Tauri thật chỉ đăng ký tên, nối lệnh thật là P-B28.

Ví dụ: kho có gói hôm nay 11:44, Mùa gió chướng sửa thêm → thẻ «Chờ sao lưu», dòng Mùa gió chướng có «Sao lưu ngay», bấm → thẻ việc nền «Đang chạy», độ phủ còn 11:44 tới khi gói mới đủ.

## Phạm vi sửa

`app/src/app/` (trang Cài đặt, tuyến, thanh điều hướng, màn 4c), `app/src/lib/features/settings/` (mới), `app/src/lib/ui/` (chỉ thành phần dùng chung còn thiếu: nút đoạn, thẻ chọn, thẻ việc nền, theo catalog), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`. Không chạm `src-tauri/`, `crates/`, `docs/phat-trien/`.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu hay schema; không thêm mã. Chỗ B4 ghi Cần chốt (xem Miền hỗ trợ) không tự giải bằng cách thêm trường hay lệnh.

## Dữ liệu

Không migration, không bảng mới. Bản mẫu chỉ ở `app/`.

## Miền hỗ trợ

- Trong miền: đường dẫn kho và nơi lưu tiếng Việt có dấu và dài (cắt giữa, đủ chữ ở gợi ý khi rê); 0 đến 5 thế hệ; Truyện chưa có gói; gửi lại cùng `op_id` khi lượt trước chưa có kết quả (MHT-06); thư mục OneDrive, Dropbox bị từ chối làm nơi lưu (MHT-09).
- Ngoài miền: kho và nơi lưu trên ổ mạng; phần trăm tiến độ (lệnh chưa trả tổng số mục); chuyển kho sang chỗ khác (chưa có lệnh).
- **Đã chốt 18/12 (chủ dự án đồng ý đề xuất TL; trước là dòng Cần chốt của B4):**
  - (a) Giờ từng thế hệ: `vault_backup_list` trả `published_utc_ms` cho mỗi thế hệ (lõi ở [P-A35](P-A35-gio-cong-bo-the-he-sao-luu.md)). Phiếu này dựng trên cầu mẫu có trường đó; hiện «HH:mm, dd/MM/yyyy» theo giờ máy.
  - (b) Nơi lưu gói: thiết lập máy `backup.destination` (`[setting.local]`, rỗng là hỏi khi sao lưu), đọc ghi qua `cfg_local_get`, `cfg_local_set`. «Đổi nơi lưu» ghi thiết lập; Sao lưu ngay gửi đích đã lưu, rỗng thì không gửi để adapter mở hộp chọn.
  - (c) Số Truyện trong thế hệ: bỏ ở v0, không hiện dòng này.
  - (d) Đường dẫn kho mới trong biên nhận phục hồi và (h) lệnh ghi `journal.in_backup` (`cfg_local_set`): P-B24 đã làm (PR #279). Cầu mẫu theo đúng hình dạng đó.
  - (e) Hủy như TL chốt 16/12. Chu kỳ hỏi `vault_job_status`: `[goi] chu_ky_hoi_tien_do` = 500 ms khi thẻ việc nền đang hiện; dừng khi việc xong hoặc thẻ đóng.
  - (f) Không thêm lệnh `pick_*` (TL 16/12). Nút «Mở thư mục» chưa có lệnh: ẩn ở v0.
  - (g) «Mở thư mục kho» và «Chuyển kho…» chưa có lệnh: ẩn ở v0.
  - (i) Khóa `vi.json` cho lý do phụ: `loi.<mã>.<lý do>` (ví dụ `loi.io.unreadable.limit`); thiếu khóa lý do thì dùng câu của `loi.<mã>`.

## Tiến độ

- [x] Trang Cài đặt, thẻ sao lưu, bảng độ phủ, nơi lưu, công tắc nhật ký
- [x] Phục hồi ba bước và thẻ việc nền
- [x] Màn 4c mở rộng, câu lỗi, cầu mẫu
- [x] `vi.json`, ca Playwright, Bàn giao

## Nghiệm thu

- [x] Ca: bốn giá trị `backup_state` → đúng chữ, hình dạng và nút của mục 2; `failed` có Thử lại và Đổi nơi lưu; Thử lại sau `op.timeout` khi lượt đầu chưa trả kết quả gửi lại cùng `op_id`; Thử lại sau `failed` đã trả dùng `op_id` mới.
- [x] Ca: chưa có gói → «Chưa có», «Chờ sao lưu»; đang chạy → Sao lưu ngay vô hiệu, độ phủ giữ gói cũ.
- [x] Ca: phục hồi từ 3 gói (thẻ chọn) và từ 5 gói (danh sách thả xuống); gói hỏng → không thêm kho, có câu lỗi; kho đang mở không đổi.
- [x] Ca: mỗi mã lỗi ở mục 8 hiện đúng một câu và một nút; không hiện mã; `synced_destination` → «Chọn thư mục trên máy…».
- [x] Ca: 4c có bản làm việc có hai đường mới, nút chính nhận focus đầu; `vault.id_mismatch` → «Chưa ghi gì»; chưa có bản làm việc → giữ nguyên P-B36.
- [x] Ca: bàn phím tới đủ nút; năm chủ đề (Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối) đọc được; trạng thái có chữ và hình, không chỉ màu.
- [ ] **Người kiểm:** chủ dự án xem trên Windows (hộp chọn thư mục tiếng Việt, hình theo B4); phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md). Chuyển sang nợ hình (quyết định 16/12 của chủ dự án, phien-code.md §1).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Màn nhập gói, mục trùng, xuất Markdown và bảng lỗi của chúng (phiếu riêng, TL mở sau); nối lệnh thật (P-B28, chưa có phiếu, sau P-B24); lệnh Tauri và hộp chọn hệ điều hành (P-B24); các nhóm và tab khác của Cài đặt; chuyển kho; phần trăm tiến độ; đổi hợp đồng.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 8/8 mục phiếu. Đọc thêm Nghiệm thu P-B28 về lưu đích, duyệt PR §1 về CI. Vòng trước tra Hợp đồng P-B28 và loi.toml.
- **Đã xong** Rebase giữ Tìm kiếm P-B27. Cầu mẫu lưu đích hợp lệ lần đầu, đọc độ phủ và gói phục hồi tại đó, gửi lại cùng việc khi mất phản hồi. [Ảnh Chromium](../../app/tests/fixtures/p-b26).
- **Kiểm** Hai ca B6 đỏ sau «Xong». Ca B7 đỏ khi quay lại nhầm Cài đặt. Sau sửa, 44 ca P-B26 đạt. Rust, SQLite, hợp đồng, check_*.py, pnpm và 149 ca Node đạt. [CI của PR #378](https://github.com/nguyenvanhoang0/Lilikan/pull/378/checks).
- **Đã gộp** PR #378 (`9dd4bf1`), lethihaha Đạt vòng 3 trên `fef2fc6`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50301403468).
- **Còn mở** P-B28 nối lệnh thật. Nợ hình B4 1797323672-45cb, chờ Người kiểm trên Windows. [Ca tách đoạn B04-1 I3 tái hiện trên main](https://github.com/nguyenvanhoang0/Lilikan/pull/378#issuecomment-7830045150).
- **Tiêu hao** 3 phiên. Hạn mức 5 giờ trước/sau và ngữ cảnh cao nhất thiếu số đo.

| Khối B4 | Cha | Hình học / thành phần |
|---|---|---|
| Dải tiêu đề, điều hướng | Vỏ | 36 px, TitleBar, Navbar |
| Tiêu đề → Dữ liệu → trở lại | Cột trái | 272 px, token khoảng cách |
| Dữ liệu → tab → Kho → Sao lưu | Trang | Tabs, đệm ngang 40 px |
| Thẻ → bảng → đích → giữ → nhật ký → phục hồi | Sao lưu | Biểu tượng 34 px, bảng cột 200/170/130 px, Switch |
| Chọn → xem lại → kết quả | Phục hồi | Dialog, thẻ chọn, Dropdown |
| Thẻ việc, ô trạng thái | Vùng làm việc | 340 px, cách phải 20 px, đáy 44 px |
| Nối lại, dựng lại | 4c | VaultGate, Dialog |

### Chỗ lệch bản sao

- Vỏ hiện hành chỉ hiện nhóm Dữ liệu. Tab/hộp thoại dùng thành phần chung. Nút quay lại giữ tuyến, chưa có tên Chương.
- B4 §7 vẽ nút Hủy khi phục hồi. Theo chốt P-B24, việc phục hồi không có biên hủy nên thẻ chỉ hiện tiến độ. Chọn đích và đăng ký kho qua cầu mẫu.

**Câu hỏi cho chủ dự án** Đã chốt trên #378. P-B28 dùng pickVaultFolder khi đổi nơi lưu, ghi backup.destination rồi tải lại danh sách. Đích rỗng do vault_backup_now mở hộp chọn, lưu đích hợp lệ và giữ đích của lượt chưa trả.
