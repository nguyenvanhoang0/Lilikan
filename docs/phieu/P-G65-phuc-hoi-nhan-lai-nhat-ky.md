# P-G65 · Phục hồi kho trên máy mới thì có lại nhật ký viết

- **Tạo lúc** 2026-12-31 11:15 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, Hành trình viết.
- **Bản sửa của** Không có. [Báo cáo định kỳ 31/12 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md), mục 1 (đỏ). TL đã tìm trong mã: sao lưu ghi `journal.sqlite3` vào gói, hộp Phục hồi ghi «Có kèm», còn `crates/lilikan-core/src/foundation/n1_vault/rebuild/` không đọc tệp đó. Trái dòng 575 của đặc tả lưu trữ. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). TL sửa 31/12 theo mô phỏng [#1647](https://github.com/nguyenvanhoang0/Lilikan/pull/1647). TL sửa 31/12 theo mô phỏng [#1654](https://github.com/nguyenvanhoang0/Lilikan/pull/1654). TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Mô phỏng** #1654 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) đã gộp #1545); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md)

## Mục lục đọc

**11 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G65`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 566–580 | 566–580 | 316 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 260–352 | 260–352 | 309 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 560–580 | 560–580 | 88 |
| 4 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 1–30 | 1–30 | 199 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications/coverage.rs` | dòng 1–113 | 1–113 | 411 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 350–391 | 350–391 | 143 |
| 7 | `src-tauri/src/vault/restore.rs` | dòng 20–90 | 20–90 | 276 |
| 8 | `src-tauri/src/backup.rs` | dòng 92–240 | 92–240 | 531 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/local.rs` | dòng 120–186 | 120–186 | 268 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 48–90 | 48–90 | 155 |
| 11 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 540–560 | 540–560 | 80 |

## Mục tiêu

Máy cũ hỏng. Tác giả cài Lilikan ở máy mới, phục hồi từ USB: truyện về đủ, và Hành trình viết cũng còn 214 phiên, mục tiêu, ba cột mốc, ghi chú phiên như ở máy cũ. Nay truyện về đủ còn nhật ký trống, app không nói gì, dù hộp Phục hồi ghi «Nhật ký cá nhân: Có kèm».

## Bất biến

1. Nhật ký hỏng, thiếu hay sai băm **không** làm hỏng lượt phục hồi truyện; app nói rõ nhật ký chưa về và vì sao.
2. Không bao giờ ghi đè hay trộn vào nhật ký của kho đang viết.
3. Bản sao lưu nguồn không đổi một byte.
4. Hộp không nói «có nhật ký» khi tệp nhật ký thiếu hoặc đã biết là hỏng.
5. Phiên cũ giữ nguyên ngày, giờ, máy ghi; không sinh số của những ngày không viết.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: vùng dữ liệu của app trống | — | đủ phiên, mục tiêu, cột mốc, ghi chú, Sản lượng bằng máy cũ |
| 1b | Đặt mục tiêu, ghi chú ba phiên, không gõ chữ nào; gói Toàn Thư viện trước **đã quá 24 giờ**; rời Hành trình viết, đóng app, rồi phục hồi | — | mục tiêu và ghi chú còn. Xét sao lưu ở hai lúc: khi rời Hành trình viết, và khi ngừng tay 10 phút mà vẫn ở đó; không xét sau từng lượt ghi. Đóng app **ngay khi còn ở màn đó** thì vào gói ở lần mở sau (Quyết định TL 1/1 11:35). Giữ nhịp 24 giờ như nay; phần chưa kịp vào gói thì dòng ở ca 1c nói thật. «Thay đổi» chỉ tính mục tiêu, cột mốc, ghi chú, việc ghi tay và phiên có chữ. Gói tạo chỉ vì nhật ký **thay** gói **tự động** liền trước có cùng nội dung truyện, không đẩy mất gói cũ hơn. Gói liền trước do tác giả **bấm sao lưu** thì giữ nguyên cả hai |
| 1c | Hộp Phục hồi | — | ghi «Nhật ký tới 29/12 17:40» |
| 1d | Tệp nhật ký ở máy bị mất, app dựng tệp trống; đặt một mục tiêu rồi sao lưu | — | gói cũ có 214 phiên **còn nguyên** cạnh gói mới. Chỉ thay gói cũ khi nhật ký mới nối tiếp nhật ký trong đó: cùng `created_utc_ms` ở `journal_info`, không thiếu phiên nào ngoài phần tự dọn theo thiết lập |
| 2 | Kho phục hồi nhận mã kho mới | — | mã trong `journal_info` theo kho mới; mở lại không bị từ chối |
| 3 | Bản không kèm nhật ký (tác giả tắt) | — | hộp ghi «Không kèm»; phục hồi như nay |
| 4 | Nhật ký sai băm, cắt cụt, không đọc được | — | truyện về đủ; kết quả ghi «Nhật ký chưa phục hồi được, còn trong bản sao lưu» kèm lý do. Chưa đọc được tệp (ổ bị rút, tệp đang bị khóa) thì không nói tệp hỏng |
| 4b | Bản sao lưu có truyện tốt, riêng nhật ký sai băm | — | khi **chọn để phục hồi**: vẫn trong danh sách, kèm dấu «nhật ký hỏng». Khi **so trùng**: chưa đủ, tới nhịp kế thì tạo gói mới có nhật ký tốt dù truyện không đổi. Khi **dọn**: nhường chỗ cho gói lành |
| 4c | Máy mới dò thư mục, tệp nhật ký không còn | — | hộp ghi «Không có nhật ký», không ghi «Có kèm» |
| 5 | Nhật ký do bản app cũ tạo | — | nâng định dạng khi mở, như nhật ký thường |
| 6 | Nhật ký do bản app **mới hơn** tạo | — | như ca 4, lý do nói cần cập nhật app |
| 7 | Bị ngắt; hết ổ đĩa giữa lúc chép nhật ký | trước và sau khi đổi tên tệp | thử lại cùng `op_id` ra một kết quả; không để lại nhật ký dở |
| 7b | Nhật ký hỏng, tắt app ngay sau khi công bố kho, gửi lại cùng `op_id` | sau công bố | vẫn trả đúng lý do nhật ký chưa về |
| 8 | Phục hồi khi máy này đang có kho khác ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md)) | — | kho đang viết giữ nhật ký của nó; kho phục hồi có nhật ký riêng |
| 9 | Phiên trong nhật ký trỏ tới bài không có trong gói | — | giữ phiên, ghi như bài đã xóa |
| 10 | Nhật ký 100.000 phiên | — | ghi số đo; tiến độ của lượt phục hồi có tính bước này |
| 11 | Ở máy cũ đang tắt ghi hoạt động cho cả Thư viện, cho một Truyện, hay một Quyển | — | máy mới vẫn tắt ở đúng mức đó, trước khi bộ ghi mở phiên nào. Tắt rồi sao lưu ngay trong cùng lần mở app cũng vậy: đổi `journal.enabled` thì báo bộ ghi ngay (Quyết định TL 1/1 11:35) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/`, `crates/lilikan-core/src/foundation/n1_vault/storage/` (đổi mã kho trong nhật ký), `crates/lilikan-core/src/foundation/n1_vault/backup/` (đọc nhật ký của gói; hai ca cũ ở `tests/catch_up.rs`, `tests/workflow.rs` đổi kỳ vọng theo ca 1b), `crates/lilikan-core/src/foundation/n6_framework/configuration/` và `session_recorder/` (ca 11, dấu phiên có chữ), `crates/lilikan-core/src/modules/m08_journey/` (một hàm đọc dấu thay đổi, ca 1b) và bộ thử; `src-tauri/src/` (lượt phục hồi); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (biên nhận ở `vault_job_status` thêm kết quả nhật ký; danh sách bản sao lưu trả tình trạng nhật ký: không kèm, có, thiếu tệp, hỏng, và giờ ghi cuối; phiếu cho phép); `docs/phat-trien/sqlite/danh_muc_ma.toml` (mã lý do nếu cần); `app/src/lib/features/settings/` (`RestoreDialog.svelte` và câu kết quả), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4), kèm bảng: bảng nào của nhật ký gắn với mã kho, mã máy; đổi hay giữ.
- Chép vào tệp tạm, kiểm băm theo kê khai, đổi mã kho, đóng, rồi mới đổi tên thành tệp thật; dùng lối ghi bền sẵn có.
- Phục hồi **một Truyện** hay nhập gói không đụng nhật ký, như nay.
- [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) dựng lại bản làm việc trên cùng máy: nhật ký tại máy còn thì giữ, không lấy của bản sao lưu.
- Ít nhất một ca sao lưu rồi phục hồi bằng lệnh thật, đọc lại qua lệnh của Hành trình viết.
- Sổ phục hồi thêm kết quả nhật ký (đã về, không kèm, lý do chưa về), ghi **trước** lúc công bố kho; hàng cũ không có thì đọc là «chưa biết».
- Tách kết quả kiểm gói truyện và kiểm nhật ký ở `n1_vault/backup/publications.rs`; phần xét «không có gì mới» ở `publications/coverage.rs`.
- **Ca 1b, N1 không biết Hành trình viết:** bên gọi truyền vào `BackupRequest` một hàm riêng đọc dấu thay đổi trên kết nối của **nhật ký**. `DependencyStamp` không dùng được vì chỉ đọc bản làm việc. Adapter ghép dấu của N6 (phiên có chữ) và của M8 (mục tiêu, cột mốc, ghi chú, việc ghi tay).
- **Một chủ ghi:** nhật ký thuộc N6. N1 chỉ đổi mã kho trên tệp **tạm chưa công bố**; đọc khoảng tắt và đặt `journal.enabled` (ca 11) qua hàm của N6.
- **Kết quả trả ở đâu:** `vault_backup_restore` chạy nền, nên kết quả nhật ký nằm ở biên nhận của `vault_job_status` và ở sổ phục hồi (`src-tauri/src/vault/restore.rs`). `RestoreVaultRequest` nhận thêm thư mục của bản sao lưu, vì `journal.sqlite3` và `publication.json` nằm ngoài thư mục `package/`.
- Ca 11: nhật ký có khoảng tắt chưa khép ở mức nào thì đặt `journal.enabled` tắt ở mức đó; lựa chọn này nằm ở thiết lập máy nên không đi theo gói.
- Giờ ghi cuối của nhật ký ghi vào `publication.json` lúc tạo gói; gói cũ không có thì ghi theo giờ của bản sao lưu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07, MHT-09.
- **Ngoài miền:** trộn nhật ký của hai máy; chọn từng phần nhật ký để lấy.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Lõi, lượt phục hồi
- [x] Hộp và câu kết quả
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4, 8 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1679 đã duyệt Đạt.
- [ ] **Người kiểm:** phục hồi trên một máy Windows khác từ USB.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đồng bộ nhật ký giữa các máy.

## Bàn giao

- **Đã đọc:** 11/11. **Đã xong:** mọi ca của Bảng ca, vòng 1, Nên sửa vòng 2, và phần lấy `main` có P-G11.
- **Lấy `main` có P-G11 (Quyết định TL 1/1 16:50):** biên nhận giữ đủ trường của hai phiếu. Lượt thay kho hỏng:
  - Nhật ký tại máy còn đọc được và có nội dung thì giữ, biên nhận ghi `restored`. Trống, hỏng hay mất thì lấy của bản sao lưu và ghi đúng kết quả của nó.
  - Lựa chọn «Ghi hoạt động» đang dùng trên máy thắng lựa chọn tắt cũ trong gói (`cfg_machine_settings_restore`).
  - Ca: `a_replaced_vault_has_its_journal_and_reports_it` (sáu tổ hợp), `a_replaced_vault_keeps_the_current_recording_choice`. Cả hai đỏ khi chỉ ghép mã.
- **Nên sửa vòng 2:** `leaving_the_journey_during_a_comparison_…` giữ lượt sau khi nhật ký đã chép; đỏ khi bỏ `library.asked` ở `stop()`.
- **Bộ thử khác:** `rebuild/tests/restore/journal.rs`, `backup/tests/journal.rs`, `m08_journey/tests.rs`; `restore_journal.rs`, `recording_setting.rs`, `package_jobs/automatic/` (IPC thật); `backup-auto.spec.js`, `backup-b28.spec.js`, `damaged-vault.spec.js`.
- **Điểm nối:** `GenerationJournal` là tình trạng nhật ký của một thế hệ; `BackupRequest.journal_mark` đọc giờ ghi cuối và dấu thay đổi; `Publication.replaces` ghi gói bị thay; `JournalSettler` chờ bộ ghi ghi bền trước khi chụp.
- **Ca 10 (bản release, Linux):** 100.000 phiên, nhật ký 62 MB, phục hồi mất 0,70 giây; nhật ký trống 0,30 giây.
- **Lệch với phiếu:**
  - `RestoreVaultRequest` không thêm trường: lõi lấy thư mục thế hệ từ thư mục cha của gói.
  - Giờ ghi cuối không tính lượt sửa hay ẩn một mục, vì bảng không có giờ đó; dấu thay đổi thì có tính.
  - Hai ca cũ ở `catch_up.rs`, `workflow.rs` giữ nguyên kỳ vọng vì chỉ sửa `journal_info`.
- **Chạm #1714:** phần báo bộ ghi lấy nguyên từ nhánh đó. Bên gộp sau lấy `main`.
- **Ngoài Phạm vi sửa:** một dòng ở `tools/ci_scope.sh`; `SelectionCards.catalog.svelte`; `App.svelte` (TL cho phép); tệp mẫu `mau-kho/damaged_vault.json` thêm `journal`; một dòng ở `export/package_archive/tests.rs` (P-A90).
- **Còn mở:** Người kiểm phục hồi trên máy Windows khác; phần hình ở nợ hình. Danh sách vẫn ghi «Nhật ký hỏng» khi chưa đọc được tệp, vì Hợp đồng chỉ có bốn tình trạng.
- **Câu hỏi cho TL:** nhật ký ở máy từng mất rồi dựng lại, đã có vài phiên mới, sau đó kho hỏng: nay giữ nhật ký mới theo Hợp đồng, nhật ký cũ còn trong bản sao lưu. Có nên nói cho tác giả? Câu thứ hai ở bình luận PR 1/1.
- **Tiêu hao:** 7 phiên.

**Đóng phiếu (TL, 2/1):** PR #1679 đã gộp vào `main` qua PR ghép #1949. Phục hồi trên máy mới có lại nhật ký viết. Mục còn lại ở P-C50 hàng 16.
