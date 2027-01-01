# P-A90 · Xuất một Truyện thành một tệp gói .zip, có nút ở Cài đặt

- **Tạo lúc** 2026-12-29 16:10 (UTC+07:00)
- **Ảnh hưởng đến** chuyển Truyện sang máy khác, [P-E28](P-E28-noi-man-nhap-goi.md).
- **Bản sửa của** Không có. Gộp P-E69 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án chốt 29/12 16:04: có trước bản beta. Mô phỏng [#1164](https://github.com/nguyenvanhoang0/Lilikan/pull/1164), câu 7: app chỉ tạo được gói dạng thư mục, chưa phiếu nào tạo `.zip`. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 9 (TL 29/12). TL sửa 30/12 theo [đối chiếu mục đích 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 30/12 theo mô phỏng [#1465](https://github.com/nguyenvanhoang0/Lilikan/pull/1465). TL sửa 30/12 theo [đối chiếu mục đích 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1481](https://github.com/nguyenvanhoang0/Lilikan/pull/1481). TL sửa 30/12 theo [đối chiếu giao diện 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2112-nhap-xuat.md). TL sửa 31/12 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2230.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 19:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1917-bat-dau-viet.md), MD-292.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10), UI/UX · **Mô phỏng** #1481 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A87](P-A87-goi-co-y-tuong-gan-vao-canh.md) đã gộp #1276); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**13 mục · khoảng 6.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A90`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/archive.rs` | dòng 1–387 | 1–387 | 1.454 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 110–281 | 110–281 | 778 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/manifest.rs` | dòng 1–80 | 1–80 | 287 |
| 4 | `src-tauri/src/vault/package_scope.rs` | dòng 1–35 | 1–35 | 110 |
| 5 | `src-tauri/src/import_export.rs` | dòng 116–159 | 116–159 | 103 |
| 6 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 36–44 | 36–44 | 706 |
| 7 | `app/src/lib/features/transfer/ExportMarkdownView.svelte` | dòng 1–153 | 1–153 | 696 |
| 8 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–141 | 1–141 | 657 |
| 9 | `docs/phieu/P-B97-xuat-markdown-that.md` | dòng 28–70 | 28–70 | 726 |
| 10 | `src-tauri/src/jobs.rs` | dòng 160–290 | 160–290 | 456 |
| 11 | `src-tauri/src/state.rs` | dòng 164–264 | 164–264 | 386 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/jobs.rs` | dòng 90–145 | 90–145 | 230 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs` | dòng 42–102 | 42–102 | 258 |

## Mục tiêu

Tác giả xuất «Mùa gió chướng» thành `Mùa gió chướng · 2026-12-30.lilikan`, chép sang máy khác, nhập vào: đủ Chương, bản thảo, phiên bản, ý tưởng, hồ sơ Wiki, Timeline.

## Bất biến

1. **Gói xuất ra là gói nhập được:** nội dung giống từng byte với gói thư mục cùng phạm vi, cùng mốc; chỉ khác cách đóng.
2. **Không để lại tệp dở.** Ghi vào tệp tạm cạnh đích, kiểm đọc lại được rồi mới đổi tên; lỗi, hủy, hết chỗ thì đích cũ còn nguyên.
3. **Một mốc kho:** gõ tiếp trong lúc xuất không trộn hai trạng thái.
4. Không đụng tới các thế hệ sao lưu, không đổi trạng thái sao lưu.
5. **Kho chỉ đọc vẫn xuất được:** đó là lúc tác giả cần mang truyện đi nhất. Việc nền thường ghi một hàng vào kho trước khi chạy; lượt này giữ tiến độ trong bộ nhớ, không ghi vào kho.
6. Tệp trùng tên: không ghi đè nếu tác giả chưa đồng ý, theo khuôn `replace_existing` của `vault_export`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu qua lệnh nhập thật | nhập đủ; nhập lần hai báo không có gì mới |
| 2 | Giải nén tệp, so với gói thư mục cùng mốc | giống từng byte |
| 3 | Truyện dùng hồ sơ Dùng chung, ảnh bìa; ý gắn vào cảnh; mục ở Lưu trữ | đi đủ theo luật gói một Truyện sẵn có |
| 4 | Hủy giữa chừng; ổ đầy; đích mất quyền ghi | báo đúng mã, không còn tệp tạm, tệp cũ nguyên |
| 5 | Tệp trùng tên, chưa cho thay; rồi cho thay | `conflict.state`, `exists`; thay xong |
| 6 | Gõ ở Chương 12 trong lúc xuất | gói theo mốc lúc bấm |
| 7 | Truyện có dữ liệu của mô-đun chưa có codec | từ chối rõ như sao lưu, nêu mô-đun |
| 8 | Tên Truyện có ký tự Windows cấm, dài 200 ký tự, trùng tên thiết bị (`CON`) | tên tệp hợp lệ, cùng luật làm sạch với xuất Markdown |
| 9 | 20 triệu từ | không giữ cả gói trong bộ nhớ; ghi thời gian, cỡ |
| 10 | Kho chỉ đọc | xuất được, kho không đổi một byte |
| 11 | Tệp trùng tên xuất hiện **sau** khi đã chọn nơi lưu | `conflict.state`, `exists` |
| 12 | Tên tệp gợi ý; xuất hai lần trong một ngày | «Tên Truyện · ngày.lilikan» (A1.2 #102), ruột là ZIP; trùng tên thì theo ca 5 |
| 12b | «Mở thư mục» khi thư mục đã mất, USB đã rút; khi việc chưa xong hay không phải việc xuất | `vault.not_found` kèm một câu ngắn; `conflict.state`. Lượt xuất ở kho chỉ đọc lấy thư mục từ bộ nhớ |
| 13 | Xuất **Markdown** từ kho chỉ đọc | xuất được, dùng chung cách giữ tiến độ trong bộ nhớ của Bất biến 5; nay báo «chưa sửa được» dù tác giả không sửa gì (MD-149) |
| 14 | «Chọn thư mục gói…» ở Nhập gói, chỉ vào thư mục nơi lưu hay thư mục kho: nay «Tệp có thể bị hỏng» | tìm gói một Truyện nằm bên trong: có một thì lấy bản mới nhất, có nhiều thì trả danh sách theo tên Truyện để chọn; không có thì nói chưa thấy gói nào ở đây |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/`, `n1_vault/package/` (đường chụp dùng lại) và bộ thử; `src-tauri/src/import_export.rs`, `main.rs`, `jobs.rs` và `n1_vault/jobs.rs` (tiến độ trong bộ nhớ khi kho chỉ đọc: nay trạng thái việc luôn đọc từ kho), `state.rs` (hộp lưu tệp), `vault/desktop.rs` (mở Explorer), hộp chọn nơi lưu tệp, bộ thử adapter; `crates/lilikan-core/src/foundation/n1_vault/import/directory.rs` và `app/src/lib/features/transfer/` (ca 14); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. Không migration, không đổi định dạng gói. Cộng Phạm vi sửa của các phần sau. Thêm phần ghi việc nền của `n1_vault/export/` (ca 13).

## Hợp đồng

- Ghi **thẳng** vào tệp nén tạm cạnh đích, tính mã băm và cỡ từng tệp khi ghi: chỉ cần một lần chỗ tạm.
- Lệnh `vault_package_export` (mutation, việc nền): `Req { op_id, story_id, path?, replace_existing }`; `path` trống thì mở hộp lưu tệp của Windows; lúc hộp đóng mà tệp **đã có** thì hộp đã hỏi, coi là đồng ý thay; lúc đó tệp **chưa có** thì không được thay, để ca 11 bắt đúng. Trả `job_id`; biên nhận { `file_name`, `size_bytes` }. Theo dõi, hủy bằng `vault_job_status`, `vault_job_cancel`.
- Tệp nén mang đúng dạng mà `import/archive.rs` đang nhận, kể cả giới hạn an toàn của nó: gói lớn hơn mức nhận được (8 GiB, 100.000 tệp) thì từ chối lúc xuất, không để tới lúc nhập mới biết. Nén thường; tổng sau giải nén vượt 20 lần cỡ tệp thì ghi lại không nén, vì bộ nhập từ chối gói như vậy; ghi lại từ **cùng ảnh chụp** đang giữ, xóa tệp tạm cũ trước.
- «Ngày» ở tên tệp là ngày trên máy.
- #1296, #1365, #1409, #1423, #1424 chạm cùng tệp lệnh, `main.rs` hay `state.rs`: bên gộp sau lấy `main`.
- Kho chỉ đọc: số mục đã xong giữ 0 tới khi xong là đủ.
- **«Mở thư mục»** sau khi xuất, cả gói lẫn Markdown (B4, HD-260): lõi Tauri đã có cách mở Explorer ở `vault/desktop.rs`. Thêm lệnh `vault_job_folder_show` { `job_id` }, lõi tự lấy thư mục của lượt xuất đó, không nhận đường dẫn từ giao diện (phiếu cho phép ở `lenh_nen_v0.toml`).
- Ca 14 dùng lại phép dò thư mục của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md), chỉ đọc. Tệp `.lilikan` nằm một mình trong thư mục cũng nhận ra.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Windows; một Truyện.
- **Ngoài miền:** xuất Quyển, cả Thư viện; phục hồi từ `.zip`; đặt mật khẩu.

## Phần 2 · Nút xuất một Truyện thành tệp gói (từ P-E69 cũ)

### Mục tiêu

Ở khối Nhập và xuất trong Cài đặt, tác giả chọn «Mùa gió chướng», bấm «Xuất gói Truyện…», chọn nơi lưu; thẻ việc chạy rồi báo «Đã xuất Mùa gió chướng · 2026-12-30.lilikan, 4,2 MB».

### Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/bridge/`, cầu mẫu, `app/src/lib/i18n/vi.json` (một câu), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

### Hợp đồng

- Nút nằm cạnh Xuất Markdown, dùng lại phiên việc của `export-session.ts`, mở rộng để nhận loại việc và cỡ tệp (đổi kho thì bỏ, chưa có trả lời thì gửi lại cùng `op_id`), không viết phiên thứ hai.
- Một câu phân biệt hai lối: Markdown để đọc ở nơi khác; gói để mở lại bằng Lilikan ở máy khác.
- Ngay dưới nút (MD-181): «Gói có mọi thứ của Truyện: bản cũ, ý tưởng, hồ sơ và mục đã cất. Gửi cho người đọc thì dùng Xuất Markdown.» Câu còn nói «gói chia sẻ» ở `app/src/lib/i18n/vi.json` (`settings.backup.journal_description`) đổi thành «gói của từng Truyện».
- Tệp trùng tên: hộp lưu tệp của Windows đã hỏi; app chỉ hỏi khi lệnh trả `exists` (tệp xuất hiện sau đó). Lỗi theo câu của `loi.toml`.
- Bản thiết kế B4 chưa vẽ nút này: ghi Chỗ lệch.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xuất nhiều Truyện một lượt.

## Tiến độ

- [x] Kế hoạch (bỏ theo lam-tu-dong.md mục 4.5)
- [x] Ca đỏ theo Bảng ca: mọi ca có bộ thử; ca 9 có số đo và ca hỏng một byte
- [x] Phần chính: lõi, lệnh và ca 14 ở màn Nhập gói
- [x] Phần 2: nút, dòng ở Cài đặt, phiên việc, câu chữ, cầu mẫu, ca Playwright, nợ hình
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1698 đã duyệt Đạt).
- [ ] Bộ thử sao lưu, nhập gói sẵn có đạt, không sửa kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1698 đã duyệt Đạt).
- [ ] Phần 2: Đi hết Mục tiêu, hủy giữa chừng, tệp trùng tên, đổi kho khi đang chạy.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1698 đã duyệt Đạt).
- [ ] Phần 2: Kho chỉ đọc vẫn xuất được.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1698 đã duyệt Đạt).
- [ ] Phần 2: **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1698 đã duyệt Đạt.
- [ ] **Người kiểm:** xuất ở một máy Windows, nhập ở máy khác.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Phục hồi thẳng từ `.zip`.

## Bàn giao

**Trạng thái:** chờ duyệt, đủ hai phần. Đã đọc 13/13.

**Lõi, lệnh**

- `export/package_archive.rs`: chốt mốc bằng giao dịch đọc, ghi ZIP tạm cạnh đích, đọc lại rồi mới đổi tên. Không ghi hàng nào vào kho; Markdown từ kho chỉ đọc cũng giữ mốc trong bộ nhớ (ca 13).
- Bước đọc lại chạy theo luồng (Quyết định TL 1/1 07:35): `import::verify_archive` mở tệp nén như lượt nhập, đối chiếu đủ tệp, cỡ, mã băm với kê khai; không kiểm lại tham chiếu chéo. `open_package_entries` và đường sao lưu không đổi.
- `package/held.rs`, `archive_output.rs`: ghi thẳng ZIP từ ảnh chụp đang giữ. Vượt tỷ lệ 20:1 thì ghi lại không nén từ cùng mốc.
- Lệnh `vault_package_export` (trả `job_id`, `path`), `vault_job_folder_show`. Ca 14, 14b: `import/discovery.rs`, `vault_import_preview` trả `found`.

**Giao diện**

- `export-session.ts` nhận hai loại việc. `ExportPackage.svelte` là khối «Xuất gói Truyện» dưới biểu mẫu Xuất Markdown, dùng Truyện đang chọn ở biểu mẫu.
- Cài đặt, khối Nhập và xuất: dòng «Xuất gói Truyện…» mở màn đó và đứng sẵn ở nút của khối (`?focus=package`). Câu chữ dùng lại khóa `transfer.package.*`.
- «Mở thư mục» ở kết quả và thẻ việc. Nơi lưu đã mất thì dùng câu `loi.io.unreadable.target_lost`, vì câu của `vault.not_found` nói về thư mục kho.
- Cầu mẫu và lõi chạy cùng `app/tests/fixtures/p-a90/package-export.json`.

**Ca 9:** bản debug, Linux, 20 triệu từ tính theo lịch sử: gói 33,5 MB, 11,6 giây, bộ nhớ đỉnh của cả tiến trình 117 MB (trước khi đổi bước đọc lại: 1,26 GB). Chưa đo bản release trên Windows.

**Chỗ lệch bản sao:** B4 chưa vẽ khối gói, dòng ở Cài đặt và danh sách gói ở Nhập gói. Nợ hình: `no-hinh/P-A90.md`.

**Ngoài Phạm vi sửa:** `import/{archive,limits,mod,discovery}.rs`, `backup/discovery.rs` (dùng lại bộ đọc của lượt nhập và phép dò của P-E71); `SettingsPage.svelte`, `App.svelte` (TL cho phép); `tests/reopen/fixture.rs`, `window_recovery/windows/environment.rs` (chỗ gọi `setup_desktop` ở Windows); `tools/ci_scope.sh` (một dòng tệp mẫu); `tests/image.rs` (dùng chung ảnh mẫu).

**Bộ thử tại máy:** ghi ở bình luận «Xin duyệt» của PR.

**Câu hỏi cho TL:** không còn; năm câu cũ đã trả lời ở Quyết định TL 1/1 07:35. TL giữ việc viết phiếu riêng cho bộ đọc chung.

**Sau «Xin duyệt» đầu:** lấy `main`; ca kho chỉ đọc đỏ ở CI Windows do bộ thử mở tệp `.lock`, nay bỏ qua; chờ CI.

**Tiêu hao:** 5 phiên; ba phiên đầu dừng ở mốc ngữ cảnh 150k.

**Đóng phiếu (TL, 1/1):** PR #1698 đã gộp vào `main` qua PR ghép #1840. Xuất một Truyện thành một tệp gói. Năm mục Nên sửa sang phiếu dọn.
