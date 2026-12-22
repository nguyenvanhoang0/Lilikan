# P-B61 · Sao lưu tự động khi rời phiên viết và tạo bù khi mở kho

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, Thư viện, `vi.json` (hai câu của UX-01), [P-B28](P-B28-noi-man-sao-luu-lenh-that.md).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-03, UX-01 của PR #532 (rà soát app 21/12 20:44, #521).

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A53](P-A53-tao-bu-sao-luu-khong-sot-khong-trung.md) đã gộp 22/12 #556; [P-B28](P-B28-noi-man-sao-luu-lenh-that.md) đã gộp 22/12 #547, cùng màn Cài đặt và adapter); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B61`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/manual.rs` | toàn tệp | 1–287 | 721 |
| 2 | `src-tauri/src/state.rs` | dòng 30–215 | 30–215 | 693 |
| 3 | `src-tauri/src/jobs.rs` | dòng 105–235 | 105–235 | 373 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 207–252 | 207–252 | 198 |
| 5 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 630–643 | 624 |

## Mục tiêu

Nơi lưu đã chọn. Tác giả viết Chương 12 rồi về trang Truyện: app tự sao lưu Truyện đó trong nền, vẫn thao tác được. Viết tiếp rồi đóng thẳng cửa sổ: cửa sổ đóng ngay như hiện nay; lần mở sau, Chương 12 hiện ra trước, rồi app tạo bù trong nền. Chưa chọn nơi lưu thì app nói rõ là chưa có sao lưu tự động và có nút chọn.

## Bất biến

1. **Chỉ chạy sau khi lưu bền.** Lượt lưu cuối lỗi thì không sao lưu; nội dung lỗi lưu xử lý như 17 §5.2.
2. **Khi nào chạy.** Rời Studio về trang khác, hoặc mở kho khác. Đổi từ Chương này sang Chương khác trong Studio **không** tính, để không sao lưu theo từng lần chuyển Chương.
3. **Không giữ cửa sổ.** Đóng cửa sổ hủy lượt đang chạy, không chờ sao lưu xong; hạn đóng của nhóm ca b17, b33 giữ nguyên. Phần chưa kịp do lượt tạo bù làm.
4. **Mở là viết được ngay.** Tạo bù chỉ bắt đầu sau khi Viết tiếp đã mở và sửa được, hoặc sau khi Thư viện đã hiện. Mở nguội không chậm hơn hiện nay quá sai số đo.
5. **Không tự hỏi, không tự chọn nơi lưu.** Lượt tự động không mở hộp chọn. Chưa có `backup.destination` thì không chạy.
6. **Không nói quá.** Chữ trên màn chỉ nói «đã sao lưu» khi độ phủ đọc ra như vậy; lỗi thì nói lỗi. Sao lưu lỗi không chặn viết và lưu.
7. **Đóng kho sạch.** Lượt tự động không giữ kho sau khi phiên đóng; mở lại ngay không gặp `vault.locked`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Viết rồi về trang Truyện | một thế hệ `session_end` của Truyện đó |
| 2 | Chuyển Chương 12 → 13 → 14 | không sao lưu; rời Studio thì một thế hệ |
| 3 | Đóng cửa sổ ngay sau khi gõ | đóng trong hạn hiện có; mở lại có thế hệ `catch_up` |
| 4 | Đóng cửa sổ khi đang sao lưu | lượt bị hủy, thế hệ cũ còn nguyên; mở lại tạo bù |
| 5 | Viết bản thảo độc lập rồi rời Studio | một thế hệ của mục Thư viện đó |
| 6 | Mở kho, chưa đổi gì từ lần trước | không có thế hệ mới (P-A53) |
| 7 | Chưa chọn nơi lưu | không chạy, không hộp chọn, có dòng nhắc |
| 8 | Ổ lưu bị rút, thư mục thành OneDrive | trạng thái lỗi có câu và nút, viết và lưu bình thường |
| 9 | Kho chỉ đọc | không chạy, không báo lỗi |
| 10 | Tác giả bấm Sao lưu ngay lúc lượt tự động đang chạy | lượt tay chờ rồi chạy, không chồng |
| 11 | Mở kho khác khi đang sao lưu kho cũ | lượt cũ hủy, kho cũ mở lại được ngay |

## Phạm vi sửa

`src-tauri/src/` (`backup/`, `state.rs`, `vault.rs`, `jobs.rs` khi cần, bộ thử), `app/src/app/App.svelte` và cổng kết phiên để báo rời Studio, `app/src/lib/features/settings/`, `app/src/lib/features/library/LibraryPage.svelte` (dòng nhắc), `app/src/lib/i18n/vi.json`, `app/tests/`. Không SQL ở adapter; danh sách phạm vi lấy từ `Backup::automatic_scopes()` (P-A53).

## Hợp đồng

- Dùng `Backup::after_save`, `after_resume` và chính sách `SessionEnd`, `CatchUp` đã có. Codec, dấu Wiki và nơi lưu dùng chung đường với `vault_backup_now`.
- Cách báo «đã rời Studio» và «đã sửa được» cho adapter do kế hoạch chọn: dùng tín hiệu đã có (`cfg_diag_mark` mốc `resume_editable`, lượt lưu `session_end`) hoặc đề xuất một lệnh mới để TL thêm. Không để giao diện quyết phạm vi nào cần sao lưu.
- **Chữ:** `settings.page.lead` thành «Lilikan lưu trên máy và tự sao lưu theo Truyện khi bạn rời trang viết. Thay đổi áp ngay, không có nút Lưu.» khi đã có nơi lưu; chưa có thì «Lilikan lưu trên máy. Chưa có nơi sao lưu nên chưa tự sao lưu.» Dòng nhắc ở Thư viện, chỉ khi chưa có nơi lưu và kho đã có chữ: «Chưa có bản sao lưu.» kèm nút «Chọn nơi lưu…» mở Cài đặt › Dữ liệu; tác giả ẩn được trong lần mở đó.
- `shell.vault.missing_hint` giữ câu hiện nay chỉ khi sao lưu tự động đang bật cho kho đó.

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

- [ ] Mười một ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 6, 9 có thể là ca hồi quy).
- [ ] Đo mở nguội trước và sau trên kho 20 Truyện; ghi số vào Bàn giao.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** viết, đóng, mở lại trên Windows, xem thư mục sao lưu có thế hệ mới.

## Không làm

Chọn nơi lưu mặc định; sao lưu Toàn Thư viện tự động; nhắc theo lịch; trạng thái sao lưu ở thanh trạng thái (app chưa có thanh này).

## Bàn giao
