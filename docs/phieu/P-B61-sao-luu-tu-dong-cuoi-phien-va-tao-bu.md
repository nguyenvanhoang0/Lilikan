# P-B61 · Sao lưu tự động khi rời phiên viết và tạo bù khi mở kho

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** `lenh_nen_v0.toml` (`vault_backup_auto`, thêm 22/12), Cài đặt › Dữ liệu, Thư viện, `vi.json` (hai câu của UX-01), [P-B28](P-B28-noi-man-sao-luu-lenh-that.md).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-03, UX-01 của PR #532 (rà soát app 21/12 20:44, #521). Sửa 22/12 (TL) theo mô phỏng #578, chủ dự án đồng ý 20:03: thêm lệnh `vault_backup_auto`, định nghĩa «rời Studio», đổi kho, thứ tự với lượt tay, chỗ hiện lỗi.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A53](P-A53-tao-bu-sao-luu-khong-sot-khong-trung.md) đã gộp 22/12 #556; [P-B28](P-B28-noi-man-sao-luu-lenh-that.md) đã gộp 22/12 #547, cùng màn Cài đặt và adapter); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B61`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/manual.rs` | toàn tệp | 1–287 | 721 |
| 2 | `src-tauri/src/state.rs` | dòng 30–215 | 30–215 | 693 |
| 3 | `src-tauri/src/jobs.rs` | dòng 105–337 | 105–337 | 683 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 136–312 | 136–312 | 705 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/candidates.rs` | dòng 14–60 | 14–60 | 236 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/queue.rs` | toàn tệp | 1–80 | 211 |
| 7 | `app/src/app/App.svelte` | dòng 302–415 | 302–415 | 534 |
| 8 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 630–643 | 624 |

## Mục tiêu

Nơi lưu đã chọn. Tác giả viết Chương 12 rồi về trang Truyện: app tự sao lưu Truyện đó trong nền, vẫn thao tác được. Viết tiếp rồi đóng thẳng cửa sổ: cửa sổ đóng ngay như hiện nay; lần mở sau, Chương 12 hiện ra trước, rồi app tạo bù trong nền. Chưa chọn nơi lưu thì app nói rõ là chưa có sao lưu tự động và có nút chọn.

## Bất biến

1. **Chỉ chạy sau khi lưu bền.** Lượt lưu cuối lỗi thì không sao lưu; nội dung lỗi lưu xử lý như 17 §5.2.
2. **Khi nào chạy.** Từ Studio sang trang Truyện, Quyển hoặc Thư viện, sau lượt lưu cuối thành công. Đổi Chương trong Studio **không** tính. Cài đặt và Tìm kiếm là chỗ ghé: ghé rồi quay lại viết thì không tính; ghé rồi đi tiếp sang Truyện, Quyển hoặc Thư viện thì tính một lần cho lượt viết vừa rời. Mở kho khác thì **hủy** lượt tự động của kho cũ, không mở lượt mới cho kho cũ; phần chưa kịp do lượt tạo bù làm khi mở lại kho đó.
3. **Không giữ cửa sổ.** Đóng cửa sổ hủy lượt đang chạy, không chờ sao lưu xong; hạn đóng của nhóm ca b17, b33 giữ nguyên. Phần chưa kịp do lượt tạo bù làm.
4. **Mở là viết được ngay.** Tạo bù chỉ bắt đầu sau khi Viết tiếp đã mở và sửa được, hoặc sau khi Thư viện đã hiện; một lần cho mỗi lượt mở kho, kể cả kho thứ hai mở trong cùng một lần chạy. Mở nguội không chậm hơn hiện nay quá sai số đo.
5. **Không tự hỏi, không tự chọn nơi lưu.** Lượt tự động không mở hộp chọn. Chưa có `backup.destination` thì không chạy.
6. **Không nói quá.** Chữ trên màn chỉ nói «đã sao lưu» khi độ phủ đọc ra như vậy; lỗi thì nói lỗi. Sao lưu lỗi không chặn viết và lưu, không bật hộp thoại; lỗi và nút «Thử lại» chỉ hiện ở thẻ sao lưu của Cài đặt › Dữ liệu.
7. **Đóng kho sạch.** Lượt tự động không giữ kho sau khi phiên đóng; mở lại ngay không gặp `vault.locked`.
8. **Lượt tay chen được.** Mỗi lúc adapter chỉ gửi vào hàng **một** phạm vi tự động, xong mới gửi phạm vi kế. Lượt tay chờ nhiều nhất một phạm vi tự động đang chạy.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Viết rồi về trang Truyện | một thế hệ `session_end` của Truyện đó; phạm vi khác không có thế hệ mới |
| 2 | Chuyển Chương 12 → 13 → 14 | không sao lưu; rời Studio thì một thế hệ |
| 3 | Đóng cửa sổ ngay sau khi gõ | đóng trong hạn hiện có; mở lại có thế hệ `catch_up` |
| 4 | Đóng cửa sổ khi đang sao lưu | lượt bị hủy, thế hệ cũ còn nguyên; mở lại tạo bù |
| 5 | Viết bản thảo độc lập rồi rời Studio | một thế hệ của mục Thư viện đó |
| 6 | Mở kho, chưa đổi gì từ lần trước | không có thế hệ mới (P-A53) |
| 7 | Chưa chọn nơi lưu | không chạy, không hộp chọn, có dòng nhắc |
| 8 | Ổ lưu bị rút, thư mục thành OneDrive | thẻ sao lưu ở Cài đặt có câu lỗi và nút; không hộp thoại; viết và lưu bình thường |
| 9 | Kho chỉ đọc | không chạy, không báo lỗi |
| 10 | Đang tạo bù phạm vi A, còn phạm vi B; tác giả bấm Sao lưu ngay | A xong, lượt tay chạy, rồi mới tới B; không chồng (giữ lượt A bằng codec thử, không dựa vào thời gian) |
| 11 | Mở kho khác khi đang sao lưu kho cũ | lượt cũ hủy, kho cũ mở lại được ngay; kho cũ không có thế hệ `session_end` mới |
| 12 | Studio → Cài đặt → «Trở lại chỗ đang viết»; Studio → Tìm kiếm → Studio | không sao lưu |
| 13 | Studio → Cài đặt → trang Truyện | một thế hệ `session_end` |
| 14 | Đóng cửa sổ khi đang ở Cài đặt sau khi viết | không sao lưu lúc đóng; mở lại có thế hệ `catch_up` |
| 15 | Mở kho thứ hai trong cùng lần chạy, kho đó có phần chưa sao lưu | có thế hệ `catch_up` của kho thứ hai, không cần tải lại trang |
| 16 | Gửi lại `vault_backup_auto` cùng `op_id` | không thêm lượt vào hàng |

## Phạm vi sửa

`src-tauri/src/` (`backup/`, `state.rs`, `vault.rs`, `editor.rs` để nhớ Doc của lượt lưu cuối, `main.rs` để đăng ký lệnh, `jobs.rs` khi cần, bộ thử), `app/src/app/App.svelte`, `app/src/app/StudioPage.svelte` và cổng kết phiên để báo rời Studio và đã sửa được, `app/src/lib/bridge/`, kiểu TS sinh lại, `app/src/lib/features/settings/`, `app/src/lib/features/library/LibraryPage.svelte` (dòng nhắc), `app/src/lib/i18n/vi.json`, `app/tests/`. Không SQL ở adapter; danh sách phạm vi lấy từ `Backup::automatic_scopes()` (P-A53).

## Hợp đồng

- Dùng `Backup::after_save`, `after_resume` và chính sách `SessionEnd`, `CatchUp` đã có. Codec, dấu Wiki và nơi lưu dùng chung đường với `vault_backup_now`.
- **Lệnh mới `vault_backup_auto`** (mutation): Req `{ op_id, trigger }`, `trigger` là `left_studio` hoặc `opened`. Res `{ no_destination }`: `true` khi kho chưa có nơi lưu **và** `automatic_scopes()` khác rỗng; giao diện dùng đúng cờ này cho dòng nhắc. Lệnh trả ngay, không chờ sao lưu xong. Kho chỉ đọc: không chạy, `no_destination = false`.
- **Giao diện chỉ báo lúc nào, không gửi phạm vi.** Adapter nhớ Doc của lượt lưu `session_end` thành công gần nhất trong phiên kho, tự suy phạm vi khi nhận `left_studio`, dùng xong thì quên. `opened` gửi sau khi trình soạn nhận được chữ hoặc Thư viện đã hiện.
- Không dùng `cfg_diag_mark` (mỗi mốc chỉ gửi một lần mỗi lượt tải trang) và không coi riêng lượt lưu `session_end` là rời Studio (lượt này chạy cả khi đổi Chương).
- **Chữ:** `settings.page.lead` thành «Lilikan lưu trên máy và tự sao lưu theo Truyện khi bạn rời trang viết. Thay đổi áp ngay, không có nút Lưu.» khi đã có nơi lưu; chưa có thì khóa mới `settings.page.lead_no_backup`: «Lilikan lưu trên máy. Chưa có nơi sao lưu nên chưa tự sao lưu.» Dòng nhắc ở Thư viện, chỉ khi `no_destination = true`: «Chưa có bản sao lưu.» kèm nút «Chọn nơi lưu…» mở Cài đặt › Dữ liệu; tác giả ẩn được trong lần mở đó.
- `shell.vault.missing_hint` giữ câu hiện nay chỉ khi sao lưu tự động đang bật cho kho đó; không thì chỉ hiện «Bản làm việc vẫn mở được.» (khóa mới).

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-09, MHT-10, MHT-11.
- Ngoài miền: hai máy cùng sao lưu vào một thư mục; nơi lưu trên ổ mạng ngắt giữa lượt chỉ cần báo lỗi, không cần tự nối lại.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Lượt rời Studio, lượt tạo bù, hủy khi đóng
- [ ] Chữ và dòng nhắc
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười sáu ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 6, 9 có thể là ca hồi quy).
- [ ] Đo mở nguội trước và sau trên kho 20 Truyện; ghi số vào Bàn giao.
- [ ] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` và ba lệnh pnpm đạt và CI xanh.
- [ ] **Người kiểm:** viết, đóng, mở lại trên Windows, xem thư mục sao lưu có thế hệ mới.

## Không làm

Chọn nơi lưu mặc định; sao lưu Toàn Thư viện tự động; nhắc theo lịch; trạng thái sao lưu ở thanh trạng thái (app chưa có thanh này).

## Bàn giao
