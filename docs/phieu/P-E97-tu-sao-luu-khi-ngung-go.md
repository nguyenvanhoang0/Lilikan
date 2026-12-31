# P-E97 · Tự sao lưu: ngừng gõ 10 phút thì chụp, không có chữ mới thì không chụp lại

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu tự động.
- **Bản sửa của** Không có. Gộp P-G17 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án chốt 29/12 19:55, câu 1 của [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md). Thêm một lúc chạy vào Bất biến 2 của [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md). TL sửa 30/12 theo mô phỏng [#1332](https://github.com/nguyenvanhoang0/Lilikan/pull/1332). TL chốt 30/12 theo mô phỏng vòng 2 [#1343](https://github.com/nguyenvanhoang0/Lilikan/pull/1343).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N7) · **Mô phỏng** #1343 đã duyệt 30/12 (Phần 2: #1372) · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) đã gộp) ([P-G15](P-G15-ngung-go-chi-giu-ban-moi-nhat-trong-ngay.md) đã gộp #1400); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**11 mục · khoảng 5.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E97`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/automatic.rs` | dòng 1–528 | 1–528 | 2.168 |
| 2 | `docs/phieu/P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md` | dòng 36–60 | 36–60 | 748 |
| 3 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 33–51 | 33–51 | 619 |
| 4 | `src-tauri/src/state.rs` | dòng 44–153 | 44–153 | 486 |
| 5 | `src-tauri/src/state.rs` | dòng 280–344 | 280–344 | 236 |
| 6 | `src-tauri/src/editor.rs` | dòng 212–258 | 212–258 | 172 |
| 7 | `src-tauri/src/journal/worker.rs` | dòng 285–345 | 285–345 | 270 |
| 8 | `src-tauri/src/backup/automatic.rs` | dòng 96–120 | 96–120 | 136 |
| 9 | `src-tauri/src/backup/automatic.rs` | dòng 351–379 | 351–379 | 116 |
| 10 | `src-tauri/src/tests/package_jobs/automatic/library.rs` | dòng 310–336 | 310–336 | 95 |
| 11 | `src-tauri/src/tests/wiki_volumes.rs` | dòng 10–41 | 10–41 | 103 |

## Mục tiêu

Tác giả để app mở ở Chương 12 ba ngày liền, mỗi tối viết một lúc rồi gập máy. Mỗi tối, 10 phút sau chữ cuối, Truyện được sao lưu trong nền. Nay chỉ rời trang viết mới sao lưu, nên ba ngày đó không có bản nào.

## Bất biến

1. Bất biến khác của P-B61 giữ nguyên: sau khi lưu bền, không giữ cửa sổ, không chặn gõ, lượt tay chen được, chưa có nơi lưu thì không chạy và không hỏi.
2. **Chỉ chạy khi còn phần chưa sao lưu,** và mỗi lần ngừng gõ chỉ chạy một lượt.
3. Gõ lại giữa lúc đang sao lưu: lượt đó chạy tiếp trên mốc đã chụp, chữ mới chờ lần ngừng kế; độ trễ lưu không đổi thấy được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Viết, ngừng 10 phút | một thế hệ mới của Truyện |
| 2 | Ngừng 9 phút rồi gõ tiếp | chưa chạy, tính lại từ chữ cuối |
| 3 | Để yên 3 giờ sau lượt đó | không chạy thêm |
| 4 | Chỉ mở đọc, không sửa | không chạy |
| 5 | Sửa Truyện A rồi đổi sang Truyện B trong Soạn thảo, ngừng | cả A và B, lần lượt |
| 7 | Máy ngủ khi mới ngừng 3 phút, dậy sau 8 giờ | một lượt trong vòng 10 phút sau khi dậy, không dồn |
| 8 | Lượt lưu cuối đang lỗi | không sao lưu, tới khi lưu được |
| 8b | Nơi lưu đang mất lúc tới hạn | thẻ sao lưu hiện lỗi, không hộp thoại; **phần đó vẫn tính là chưa sao lưu**; hẹn giờ không tự chạy lại |
| 8c | Như 8b, cắm lại ổ rồi rời trang viết, hoặc gõ tiếp rồi ngừng | được sao lưu, như nay (mô phỏng: `take_written` lấy hết tập vừa viết nên mất lượt này) |
| 9 | Rời trang viết đúng lúc lượt này đang chạy | không chạy trùng cho cùng mốc |
| 10 | Đóng cửa sổ khi đang chạy | đóng trong hạn hiện có |

## Phạm vi sửa

`src-tauri/src/backup/automatic.rs`, `src-tauri/src/state.rs`, `editor.rs` và bộ thử; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép); 17 §7.3 (một câu); tệp sinh. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Tham số `[goi] sao_luu_khi_ngung = 10` phút, `thu`, nguồn «Chủ dự án chốt 29/12 19:55, P-E97».
- Hẹn giờ đặt trọn ở adapter, tính từ lượt lưu bền sau cùng; giao diện không gửi gì, **không** thêm mã vào `VaultBackupTrigger`. Lượt này lưu chính sách `session_end` (cột chỉ nhận bốn mã).
- Một luồng riêng của phiên kho theo khuôn `src-tauri/src/search/worker.rs`: báo dừng trong `close()`, ngủ tới hạn, không quay vòng, không giữ kho khi ngủ.
- Phần quyết định là một hàm thuần: giờ lưu cuối, giờ hiện tại, cờ lỗi, còn phần chưa sao lưu hay không; trả «chạy» hoặc «chờ thêm bao lâu». Đồng hồ giả chỉ đưa vào hàm này.
- Lượt ngừng gõ lỗi vì nơi lưu thì trả Doc về tập vừa viết, không đặt lại giờ.
- `ed_doc_save` lỗi thì dựng cờ ở `AutomaticBackup`, lưu được thì hạ. Chỉ bắt đầu khi có Truyện vừa viết; nhịp Toàn Thư viện theo P-A92.
- Giờ «Lần sao lưu» ở thanh trạng thái đổi ngay hay không là việc của [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md).
- Sửa Timeline, hồ sơ, ý tưởng rồi ngừng ở màn đó: **ngoài phiếu**, vì tín hiệu ghi của P-B54 không nói Truyện nào vừa đổi. Lượt tạo bù khi mở app lần sau vẫn sao lưu phần này.
- Cùng sửa `automatic.rs` với P-E75, P-E94: bên gộp sau lấy `main`.

- **Hai mục Nên sửa của P-E94** ([#1322](https://github.com/nguyenvanhoang0/Lilikan/pull/1322)), làm kèm vì cùng tệp: ca `moving_a_failed_draft_drops_its_failure` thêm phép kiểm lỗi đã hết **ngay sau** khi ổ có lại, trước lượt lưu kế (nay ca xanh cả khi bỏ mã); thẻ Thư viện ở Cài đặt không để lỗi cũ của một bản thảo che lỗi mới của chính Thư viện (`first_failure` ở `automatic.rs`, `SettingsPage.svelte`; phiếu cho phép).

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** chọn số phút ở Cài đặt; sao lưu khi app đã đóng.

## Phần 2 · Sao lưu không chụp lại khi không có chữ mới (lõi) (từ P-G17 cũ)

### Mục tiêu

Thư viện có gói sao lưu 25 giờ tuổi, tác giả mở app rồi đi qua ba Chương mà không gõ gì: app chụp kho để so đúng một lần rồi thôi. Nay mỗi lần rời một Chương là một lần chụp lại, bốn lần cho không có chữ mới nào; kho lớn thì máy chậm hẳn mỗi lần.

### Bất biến

1. Toàn Thư viện quá hạn mà không có revision mới: chụp để so nhiều nhất một lần.
2. Có chữ mới thì không bao giờ bỏ qua lượt sao lưu.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Gói quá hạn 25 giờ; mở Chương, gõ rồi xóa đúng chỗ đó trước khi tự lưu, rời trang; làm ba lần | chụp đúng một lần; nay bốn lần |
| 2 | Như ca 1 nhưng lần ba có chữ mới | lần ba chụp và có gói mới |
| 3 | Doc lưu xen giữa lúc đang chụp | lượt sau vẫn chụp, như nay |
| 4 | Tạo, đổi, xóa phiên bản (`version.rs`) | vẫn xóa dấu đã so như nay: ba nơi này luôn có thay đổi thật |

### Phạm vi sửa

`src-tauri/src/backup/automatic.rs`, `src-tauri/src/backup/automatic/library.rs`, chỗ gọi `note_saved` ở `src-tauri/src/editor.rs`, `src-tauri/src/tests/` (`package_jobs`, `wiki_volumes.rs`). Không lệnh mới, không bảng mới.

### Hợp đồng

- Chỉ xóa `compared_at` khi lượt lưu ra revision mới. [P-F44](P-F44-khep-phien-luon-co-moc.md) có thể cho lượt khép phiên tạo mốc mà không có chữ mới: mốc đó cũng không xóa dấu, nên xét theo nội dung, không theo loại lượt `session_end`.
- Ở ca `an_overdue_library_without_changes_is_compared_at_most_once`, đưa `ed_doc_open` vào vòng lặp để ca đỏ được khi bỏ `compared_at` (mô phỏng: nay bỏ phép kiểm mà ca vẫn xanh). Ca này cũng từng hết hạn chờ trên Windows ở đợt gộp 30/12: đừng tăng số lượt chờ.
- `Shelf` ở `wiki_volumes.rs` khai `app` trước `root`, để kho đóng trước khi xóa thư mục.

### Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** nhịp và số bản giữ lại của sao lưu.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Phần 2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, dùng đồng hồ giả; ca 1, 5 đỏ trước khi sửa.
- [x] Hai mươi ca của P-B61 đạt, không sửa kỳ vọng.
- [ ] **Người kiểm:** ca 1 và 7 trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [x] Phần 2: Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [x] Phần 2: Chạy trọn bộ thử Tauri không còn dòng `Search index update failed: io.unreadable` lạc ở `wiki_volumes`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1637 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 11/11. Đọc thêm: `search/worker.rs` (khuôn luồng), `manual.rs` (`vault_backup_list` gọi `first_failure`), `save_doc` của N3 (khi nào có revision mới), `sample-backup.ts`, báo cáo mô phỏng #1343, #1372, lượt duyệt #1322.
- **Đã xong**
  - Ngừng gõ 10 phút thì sao lưu mọi Truyện vừa viết, mỗi lần ngừng một lượt. Luồng hẹn giờ ở `src-tauri/src/backup/automatic/idle.rs` (tệp mới, tách khỏi `automatic.rs` cho gọn), ngủ tới hạn, không giữ kho, dừng trong `close()`.
  - Nơi lưu lỗi thì Doc trở lại tập vừa viết; hẹn giờ không tự chạy lại. Bản thảo dời Truyện giữa lượt lỗi thì trả về theo chỗ mới.
  - Khép phiên không có chữ mới không xóa `compared_at`: ba lần rời trang chụp để so một lần (mã cũ: ba lần).
  - Hỏi dòng Toàn Thư viện thì lỗi của chính nó đi trước lỗi của bản thảo. Sửa ở `first_failure` và cầu mẫu; `SettingsPage.svelte` không phải đổi.
- **Ngoài Phạm vi sửa:** `vault.rs` (`vault_open` nối sự kiện báo màn, vì lượt này không do lệnh nào gọi), `manual.rs` (truyền dòng đang hỏi), `sample-backup.ts` và một ca Playwright.
- **Kiểm:** `cargo fmt`, `clippy` đạt; `cargo test` đạt, trừ ba ca `rebuild_faults::p_c13_round_…` chỉ đỏ khi chạy bằng root (chạy lại bằng người dùng thường: đạt); `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_*.py` đạt; `backup-failure.spec.js` 12/12, ca mới 10/10. Bốn lượt phá mã làm đỏ đúng ca tương ứng: bỏ luồng, bỏ trả Doc, đặt lại giờ khi lỗi, bỏ cờ lưu lỗi, bỏ `compared_at`. Hồi quy, xanh trên mã cũ: ca 4, Phần 2 ca 2, 3, 4. Trọn bộ Playwright để CI chạy.
- **Còn chờ Người kiểm:** ca 1 và 7 trên Windows.
- **Còn mở:** dòng `Search index update failed: io.unreadable` hết ở `wiki_volumes`, còn ở `archive_doc` và `relation` do cùng thứ tự khai trường, ngoài phiếu. Rời trang mà màn gửi lượt `session_end` không có chữ mới thì mốc cuối phiên mới vẫn ra thêm một thế hệ, như trước phiếu; [P-F44](P-F44-khep-phien-luon-co-moc.md) sẽ gặp thường hơn.
- **Tiêu hao:** không đo được hạn mức; một phiên.

**Câu hỏi cho TL:** cờ lưu lỗi là một cờ chung theo Hợp đồng, nên Doc khác lưu được cũng hạ cờ. Có cần giữ theo từng Doc không?

**Đóng phiếu (TL, 1/1):** PR #1637 đã gộp vào `main` qua PR ghép #1680. Ngừng gõ 10 phút thì tự sao lưu. Hai mục Nên sửa ở hàng 4 của P-F94.
