# P-B61 · Sao lưu tự động khi rời phiên viết và tạo bù khi mở kho

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** `lenh_nen_v0.toml` (`vault_backup_auto`, thêm 22/12), Cài đặt › Dữ liệu, Thư viện, `vi.json` (hai câu của UX-01), [P-B28](P-B28-noi-man-sao-luu-lenh-that.md).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-03, UX-01 của PR #532 (rà soát app 21/12 20:44, #521). Sửa 22/12 (TL) theo mô phỏng #578, chủ dự án đồng ý 20:03: thêm lệnh `vault_backup_auto`, định nghĩa «rời Studio», đổi kho, thứ tự với lượt tay, chỗ hiện lỗi. Sửa 22/12 (TL) theo mô phỏng #595, chủ dự án cho duyệt 22:47: giữ lỗi của lượt tự động, nhớ nhiều phạm vi, một vòng tạo bù mỗi phiên kho, quy tắc rời Studio theo phần bù, kho mất thư mục.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Mô phỏng** #595 đã duyệt 22/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-A53](P-A53-tao-bu-sao-luu-khong-sot-khong-trung.md) đã gộp 22/12 #556; [P-B28](P-B28-noi-man-sao-luu-lenh-that.md) đã gộp 22/12 #547, cùng màn Cài đặt và adapter); **Mở khóa** —

## Mục lục đọc

**15 mục · khoảng 5.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B61`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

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
| 9 | `crates/lilikan-core/src/foundation/n1_vault/backup/runner.rs` | dòng 32–117 | 32–117 | 278 |
| 10 | `src-tauri/src/editor.rs` | dòng 124–160 | 124–160 | 148 |
| 11 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 272–300 | 272–300 | 124 |
| 12 | `app/src/lib/workspace/writing-session.ts` | dòng 93–160 | 93–160 | 389 |
| 13 | `app/src/app/App.svelte` | dòng 247–255 | 247–255 | 26 |
| 14 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 296–330 | 296–330 | 120 |
| 15 | `app/src/app/VaultGate.svelte` | dòng 110–131 | 110–131 | 43 |

## Mục tiêu

Nơi lưu đã chọn. Tác giả viết Chương 12 rồi về trang Truyện: app tự sao lưu Truyện đó trong nền, vẫn thao tác được. Viết tiếp rồi đóng thẳng cửa sổ: cửa sổ đóng ngay như hiện nay; lần mở sau, Chương 12 hiện ra trước, rồi app tạo bù trong nền. Chưa chọn nơi lưu thì app nói rõ là chưa có sao lưu tự động và có nút chọn.

## Bất biến

1. **Chỉ chạy sau khi lưu bền.** Lượt lưu cuối lỗi thì không sao lưu; nội dung lỗi lưu xử lý như 17 §5.2.
2. **Khi nào chạy.** Rời Studio là tới **mọi tuyến khác** Studio, trừ Cài đặt và Tìm kiếm (gồm Truyện, Quyển, Thư viện và các màn `feature` của P-B62), sau lượt lưu cuối thành công. Đổi Chương trong Studio **không** tính. Cài đặt và Tìm kiếm là chỗ ghé: ghé rồi quay lại viết thì không tính; ghé rồi đi tiếp thì tính một lần cho mọi phạm vi vừa viết. Ví dụ: sửa Truyện A, qua Tìm kiếm mở Truyện B, sửa B rồi về trang Truyện B thì sao lưu cả A và B, lần lượt. Mở kho khác thì **hủy** lượt tự động của kho cũ, không mở lượt mới cho kho cũ; phần chưa kịp do lượt tạo bù làm khi mở lại kho đó.
3. **Không giữ cửa sổ.** Đóng cửa sổ hủy lượt đang chạy, không chờ sao lưu xong; hạn đóng của nhóm ca b17, b33 giữ nguyên. Phần chưa kịp do lượt tạo bù làm.
4. **Mở là viết được ngay.** Tạo bù chỉ bắt đầu sau khi Viết tiếp đã mở và sửa được, hoặc sau khi Thư viện đã hiện; một lần cho mỗi lượt mở kho, kể cả kho thứ hai mở trong cùng một lần chạy. Adapter giữ cờ «đã tạo bù» trong phiên kho: giao diện báo `opened` hai lần với hai `op_id` khác nhau vẫn chỉ một vòng. Mở nguội không chậm hơn hiện nay quá sai số đo.
5. **Không tự hỏi, không tự chọn nơi lưu.** Lượt tự động không mở hộp chọn. Chưa có `backup.destination` thì không chạy. Thư mục kho đang mất (bản làm việc vẫn mở) thì cũng không chạy và không báo lỗi, đúng câu «sao lưu tạm dừng».
6. **Không nói quá.** Chữ trên màn chỉ nói «đã sao lưu» khi độ phủ đọc ra như vậy; lỗi thì nói lỗi. Sao lưu lỗi không chặn viết và lưu, không bật hộp thoại; lỗi và nút «Thử lại» chỉ hiện ở thẻ sao lưu của Cài đặt › Dữ liệu. **Lỗi còn đó sau khi lượt kết thúc:** `Queue.failed` của lõi mất khi `Backup` cuối cùng bị bỏ, nên adapter giữ tập phạm vi có lượt tự động lỗi trong phiên kho; một lượt thành công của phạm vi đó (tay hay tự động) hoặc đổi nơi lưu thì xóa.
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
| 8 | Ổ lưu bị rút, thư mục thành OneDrive; mở Cài đặt **sau khi** lượt tự động đã kết thúc | thẻ hiện «Sao lưu lỗi» và «Thử lại»; không hộp thoại; viết và lưu bình thường. Bấm «Thử lại» chạy lượt tay, lý do cụ thể hiện theo đường lỗi của lượt tay |
| 9 | Kho chỉ đọc | không chạy, không báo lỗi |
| 10 | Đang tạo bù phạm vi A, còn phạm vi B; tác giả bấm Sao lưu ngay | A xong, lượt tay chạy, rồi mới tới B; không chồng (giữ lượt A bằng codec thử, không dựa vào thời gian) |
| 11 | Mở kho khác khi đang sao lưu kho cũ | lượt cũ hủy, kho cũ mở lại được ngay; kho cũ không có thế hệ `session_end` mới |
| 12 | Studio → Cài đặt → «Trở lại chỗ đang viết»; Studio → Tìm kiếm → Studio | không sao lưu |
| 13 | Studio → Cài đặt → trang Truyện | một thế hệ `session_end` |
| 14 | Đóng cửa sổ khi đang ở Cài đặt sau khi viết | không sao lưu lúc đóng; mở lại có thế hệ `catch_up` |
| 15 | Mở kho thứ hai trong cùng lần chạy, kho đó có phần chưa sao lưu | có thế hệ `catch_up` của kho thứ hai, không cần tải lại trang |
| 16 | Gửi lại `vault_backup_auto` cùng `op_id`, cả khi lượt đầu đã xong | trả kết quả cũ, không thêm lượt vào hàng |
| 17 | Studio Truyện A → Tìm kiếm → Studio Truyện B → trang Truyện B, cả hai đã sửa | một thế hệ `session_end` cho A và một cho B, không chồng |
| 18 | Viết tiếp sửa được rồi về Thư viện: hai lần `opened`, hai `op_id` | một vòng tạo bù |
| 19 | Thư mục kho mất, bản làm việc vẫn mở | không chạy, không «Sao lưu lỗi» |
| 20 | Mở kho khác khi kho cũ đang sao lưu tự động và đang có việc khác (phục hồi, xuất gói) | chỉ việc tự động bị hủy |

## Phạm vi sửa

`src-tauri/src/` (`backup/`, `state.rs`, `vault.rs`, `editor.rs` để nhớ Doc của lượt lưu cuối, `main.rs` để đăng ký lệnh, `jobs.rs` khi cần, bộ thử), `app/src/app/App.svelte`, `app/src/app/StudioPage.svelte` và cổng kết phiên để báo rời Studio và đã sửa được, `app/src/lib/bridge/`, kiểu TS sinh lại, `app/src/lib/features/settings/`, `app/src/lib/features/library/LibraryPage.svelte` (dòng nhắc), `app/src/lib/i18n/vi.json`, `app/tests/`. Không SQL ở adapter; danh sách phạm vi lấy từ `Backup::automatic_scopes()` (P-A53).

## Hợp đồng

- Dùng `Backup::after_save` và chính sách `SessionEnd`, `CatchUp` đã có. Codec, dấu Wiki và nơi lưu dùng chung đường với `vault_backup_now`.
- **Lệnh mới `vault_backup_auto`** (mutation): Req `{ op_id, trigger }`, `trigger` là `left_studio` hoặc `opened`. Res `{ no_destination }`: `true` khi kho chưa có nơi lưu **và** `automatic_scopes()` khác rỗng; giao diện dùng đúng cờ này cho dòng nhắc. Lệnh trả ngay, không chờ sao lưu xong. Kho chỉ đọc: không chạy, `no_destination = false`.
- **Giao diện chỉ báo lúc nào, không gửi phạm vi.** Adapter nhớ **tập phạm vi** có lượt lưu `session_end` thành công kể từ lần `left_studio` trước, trong phiên kho; nhận `left_studio` thì chạy lần lượt từng phạm vi (Bất biến 8) rồi quên cả tập. Phạm vi suy từ `Editor::doc_scope`: có Truyện thì là Truyện, không thì là mục Thư viện của chính Doc đó, không phải cả Thư viện. Mỗi lượt sao lưu dùng `job_id` mới; `op_id` đã nhận nhớ trong phiên kho. `opened` gửi sau khi trình soạn nhận được chữ hoặc Thư viện đã hiện.
- Không dùng `cfg_diag_mark` (mỗi mốc chỉ gửi một lần mỗi lượt tải trang) và không coi riêng lượt lưu `session_end` là rời Studio (lượt này chạy cả khi đổi Chương).
- **Chữ:** `settings.page.lead` thành «Lilikan lưu trên máy và tự sao lưu theo Truyện khi bạn rời trang viết. Thay đổi áp ngay, không có nút Lưu.» khi đã có nơi lưu; chưa có thì khóa mới `settings.page.lead_no_backup`: «Lilikan lưu trên máy. Chưa có nơi sao lưu nên chưa tự sao lưu.» Dòng nhắc ở Thư viện, chỉ khi `no_destination = true`: «Chưa có bản sao lưu.» kèm nút «Chọn nơi lưu…» mở Cài đặt › Dữ liệu; tác giả ẩn được trong lần mở đó.
- `shell.vault.missing_hint` giữ câu hiện nay khi kho có `backup.destination` (đọc bằng `cfg_local_get` như trang Cài đặt); không có thì hiện «Bản làm việc vẫn mở được.», khóa mới `shell.vault.missing_hint_no_backup`. Không dùng cờ `no_destination` ở màn này vì chưa có lượt `opened` nào.
- `vault_backup_list` không đổi hình dạng: trạng thái lỗi của lượt tự động trả qua `state` sẵn có. Lỗi của lượt tự động không đi về giao diện theo đường hiện lỗi chung (`io.unreadable` vốn hiện hộp thoại).

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-09, MHT-10, MHT-11.
- Ngoài miền: hai máy cùng sao lưu vào một thư mục; nơi lưu trên ổ mạng ngắt giữa lượt chỉ cần báo lỗi, không cần tự nối lại.

## Tiến độ

- [x] Kế hoạch (tự động II không cần nộp, lam-tu-dong.md §4)
- [x] Ca đỏ theo Bảng ca
- [x] Lượt rời Studio, lượt tạo bù, hủy khi đóng
- [x] Chữ và dòng nhắc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai mươi ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 6, 9 có thể là ca hồi quy).
- [x] Đo mở nguội trước và sau trên kho 20 Truyện: cùng một máy, bản phát hành, năm lượt mỗi bản, so trung vị; ghi đủ số từng lượt và máy đo vào Bàn giao.
- [ ] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` và ba lệnh pnpm đạt và CI xanh.
- [ ] **Người kiểm:** viết, đóng, mở lại trên Windows, xem thư mục sao lưu có thế hệ mới.

## Không làm

Chọn nơi lưu mặc định; sao lưu Toàn Thư viện tự động; nhắc theo lịch; trạng thái sao lưu ở thanh trạng thái (app chưa có thanh này).

## Bàn giao

**Đã làm.** Rời Studio thì app sao lưu nền từng Truyện hay bản thảo độc lập vừa viết; mở kho xong thì tạo bù một vòng. Đóng cửa sổ hoặc mở kho khác hủy đúng lượt tự động, không chờ. Lỗi của lượt tự động nằm lại ở thẻ sao lưu. Bảng ca → bộ thử ở thân PR.

**Chỗ khác câu chữ của phiếu, cần TL xem trước**

- Hợp đồng nói nhớ phạm vi có lượt lưu `session_end`. Mã nhớ **mọi lượt lưu có ghi mới**, cộng lượt `session_end`. Lý do: khi vòng tự lưu đã ghi hết, giao diện không gửi lượt `session_end` nào (`autosave.ts`, `#drain`), nên làm đúng câu chữ thì gõ, dừng vài giây rồi rời trang sẽ không được sao lưu. Ca `text_already_autosaved_is_backed_up_when_leaving` giữ điều này.

**Điểm nối**

- `src-tauri/src/backup/automatic.rs`: trạng thái theo phiên kho; không vào bảng `Jobs`, nên không hiện ở thẻ việc nền.
- `vault_backup_list`: nơi lưu hỏng với đúng mã lỗi mà lượt tự động đã gặp thì trả `failed` hoặc `pending`, không trả lỗi. Đường dẫn khác nơi lưu đó vẫn trả lỗi như cũ.
- `App.svelte`: `reportBackup`, `vaultUsable`. Khi chưa có nơi lưu, mỗi lần Kệ hiện lại hỏi lại, nên chọn nơi lưu xong về Thư viện là được tạo bù ngay.

**Câu hỏi cho TL**

1. Giữ cách nhớ mọi lượt lưu có ghi mới như trên, và sửa câu Hợp đồng?
2. Nút ẩn dòng nhắc phiếu chưa cho chữ. Đang dùng «Ẩn dòng nhắc», vì «Ẩn» trùng tên nút thu nhỏ cửa sổ.

**Đo mở nguội:** kho 20 Truyện, chưa có bản sao lưu nào, có nơi lưu; mốc `resume_editable`, bản phát hành, đổi thứ tự hai bản mỗi lượt. Trước: 1084, 1049, 1088, 1108, 1099 ms, trung vị 1088. Sau: 1077, 1055, 1095, 1102, 1085 ms, trung vị 1085. Bản sau tạo bù đủ 20 Truyện trong mỗi lượt. Máy đám mây Linux 4 nhân (Xeon 2,1 GHz), WebKitGTK trên Xvfb; chưa đo trên Windows.

**Kiểm:** đạt trên Linux, trừ ba ca lõi `p_c13_round_*` đỏ khi chạy bằng root; cùng ba ca đạt khi chạy bằng người dùng thường, và nhánh này không sửa lõi. `setup_env.sh` hỏng ở bước tải Chromium (403), nên Playwright chạy bằng Chromium cài sẵn, khác bản mà gói ghim.

**Còn mở:** ô Người kiểm (Windows); phần hình ở nợ hình.

**Đọc ngoài mục lục:** `App.svelte`, `StudioPage.svelte`, `autosave.ts`, `backup.rs`, `configuration.rs`, `tests/package_jobs/`, `app/src/lib/bridge/`: nối lệnh và viết bộ thử.

**Tiêu hao:** 2 phiên, ngữ cảnh cao nhất trên 200k token (vượt mốc 150k ở cả hai phiên); không đo được % hạn mức.
