# P-B28 · Nối màn Cài đặt › Dữ liệu với lệnh thật

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** màn của [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md), cầu `app/src/lib/bridge/`, adapter sao lưu của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md).
- **Bản sửa của** Không có. Dự kiến từ kế hoạch đợt 2 (09/12), viết 18/12. Sửa 20/12 theo mô phỏng [#446](https://github.com/nguyenvanhoang0/Lilikan/pull/446), chủ dự án đồng ý 10:55 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo mô phỏng #502: chỗ hở của `backup-text.ts` (tham số `{module}`, tên mô-đun, bảng tiền tố, nút khi phục hồi). Sửa 21/12 theo mô phỏng #502 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: bảng `ideas` vào bảng tiền tố.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp 21/12 #279; [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md), [P-A35](P-A35-gio-cong-bo-the-he-sao-luu.md), [P-A40](P-A40-loi-thieu-codec-co-ly-do.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B28`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md` | Hợp đồng | 49–52 | 32 |
| 2 | `docs/phieu/P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 61–69 | 220 |
| 3 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 33–41 | 33–41 | 458 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Thẻ việc nền | 231–254 | 164 |
| 5 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Bảng lỗi | 255–275 | 350 |
| 6 | `app/src/lib/features/settings/backup-text.ts` | dòng 1–130 | 1–130 | 448 |

## Mục tiêu

Màn Cài đặt › Dữ liệu chạy trên lệnh thật: Sao lưu ngay tạo thế hệ mới và thẻ sao lưu hiện đúng giờ công bố; Phục hồi, Hủy, công tắc nhật ký và nơi lưu đi qua adapter, không còn cầu mẫu ở luồng thật.

## Phạm vi sửa

`app/src/lib/bridge/` (thay cầu mẫu bằng lệnh sinh), `app/src/app/` phần màn của P-B26 chỉ khi cần đổi chỗ gọi, `app/src/lib/features/settings/`, `app/src/lib/i18n/vi.json` (tên mô-đun nếu thiếu), `src-tauri/src/` phần sao lưu chỉ để truyền `published_utc_ms` của P-A35 ra Res (P-B24 đã truyền ở `VaultBackupGeneration`, nên thường không cần sửa). Ngoại lệ có tên (TL 21/12, chủ dự án đồng ý 17:44): P-B24 chỉ nối `cfg_local_set`, nên phiếu này thêm lệnh `cfg_local_get` ở `src-tauri/src/configuration.rs` (một hàm gọi `n6_framework::configuration::cfg_local_get`, khuôn `cfg_local_set` cùng tệp), đăng ký ở `register_commands` của `src-tauri/src/main.rs`, và kiểu sinh của lệnh này ở `app/src/lib/types/gen/` (bản do `cargo test` sinh lại).

## Điểm nối

- [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (#279) → lệnh đã đăng ký ở `register_commands` (`src-tauri/src/main.rs`): `vault_backup_now`, `vault_backup_list` (`src-tauri/src/backup/manual.rs`, Res `VaultBackupGeneration` có `published_utc_ms`), `vault_backup_restore`, `vault_folder_relink`, `vault_rebuild_folder` (`src-tauri/src/backup.rs`), `vault_job_status`, `vault_job_cancel` (`src-tauri/src/jobs.rs`), `cfg_local_set` (`src-tauri/src/configuration.rs`). Chữ ký TS ở `app/src/lib/bridge/gen/commands.ts`, kiểu ở `app/src/lib/types/gen/Vault*.ts`. Bộ thử adapter làm khuôn: `src-tauri/src/tests/package_jobs/backup.rs`.
- [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) → cầu mẫu cần thay: `app/src/lib/bridge/backup-commands.ts`, `sample-backup.ts`; màn ở `app/src/lib/features/settings/`.
- `cfg_local_get` lõi: `foundation/n6_framework/configuration/local.rs` (`cfg_local_get(vault, CfgLocalGetReq)`).

## Hợp đồng

- Lệnh `vault_backup_now`, `vault_backup_list`, `vault_backup_restore`, `vault_job_status`, `vault_job_cancel`, `cfg_local_get`, `cfg_local_set` như P-B24 và `lenh_nen_v0.toml`.
- Nơi lưu: thiết lập máy `backup.destination`; rỗng thì không gửi đích để adapter mở hộp chọn. «Đổi nơi lưu…» mở hộp chọn bằng `vault_folder_pick` (đã có ở adapter, ghi vào `lenh_nen_v0.toml` 18/12), rồi ghi `backup.destination` qua `cfg_local_set`. Chu kỳ hỏi tiến độ `[goi] chu_ky_hoi_tien_do`.
- Lỗi hiện theo bảng lỗi B4 và khóa `loi.<mã>.<lý do>`.
- Sao lưu chỉ công bố được khi mọi mô-đun có dữ liệu trong phạm vi đã có codec gói (quy tắc 18/12 ở `phieu-viec.md`); thiếu codec thì lõi trả `io.unreadable` với `fields[]` `reason_key = missing_codec`, `field` là mô-đun (P-A40). Thẻ hiện câu riêng nêu tên mô-đun, không có nút Thử lại.

**Chốt 20/12** (mô phỏng [#446](https://github.com/nguyenvanhoang0/Lilikan/pull/446), chủ dự án đồng ý 10:55):

- `policy_version`, `config_version` và lưu `backup.destination` sau khi hộp chọn trả thư mục hợp lệ là việc của adapter P-B24 (Quyết định TL trên #279); giao diện gửi `destination: null` khi thiết lập rỗng.
- `backup.destination` rỗng: giao diện không gọi `vault_backup_list` (coi như chưa có thế hệ); danh sách Truyện ở luồng thật lấy từ `lib_shelf_list`, không từ cầu mẫu.
- Mở hộp chọn qua `pickVaultFolder()` (`app/src/lib/bridge/vault.ts`), không gọi thẳng wrapper sinh của `vault_folder_pick` (chữ ký lệch, ghi cho phiếu dọn sau).
- Thiếu codec: câu `loi.io.unreadable.missing_codec` (TL thêm vào `vi.json` 20/12) với `{module}` là tên mô-đun dịch qua `t()` từ `field`; thẻ chỉ có nút Đóng, không Thử lại, không «Chọn gói khác…». **Sửa 20/12 19:26:** `reason_key = unsupported_table` (P-M38, P-M36: `field` là tên bảng) dùng cùng câu `missing_codec`, tên mô-đun suy từ chủ của bảng trong `so_chu_so_huu.toml` (`tr_terms` → `m10_tr`, `pub_*` → `m09_pub`); `missing_record` (P-A40) dùng câu chung của `io.unreadable`, không Thử lại.
- **Chỗ hở trong mã hiện có** (sửa 21/12, mô phỏng #502), làm trong phiếu này: (1) `backupError` (`backup-text.ts`) gọi `t()` cho `missing_codec` không truyền `{ module }`, nên câu hiện nguyên chữ `{module}`; truyền tên mô-đun đã dịch. (2) Tên mô-đun lấy khóa `module.<mã>` trong `vi.json` (thêm nếu thiếu), chữ theo `[mo_dun]` của `danh_muc_ma.toml` («Ý tưởng»…«Đối chiếu bản dịch»), không hiện mã `m10_tr` hay «M10». (3) `unsupported_table` đổi tên bảng ra mô-đun bằng bảng tiền tố tĩnh trong `backup-text.ts` (`idea_` và bảng `ideas` → `m01_idea` … `tr_` → `m10_tr`, theo `so_chu_so_huu.toml`; tên bảng chính không theo tiền tố thì ghi riêng); tiền tố lạ dùng câu chung `loi.io.unreadable`, không in tên bảng. (4) Nhiều mục trong `fields[]` thì gom tên mô-đun không trùng, nối bằng dấu phẩy. (5) Ba lý do `missing_codec`, `unsupported_table`, `missing_record` chỉ có nút Đóng **kể cả khi đang phục hồi** (`restoring = true` hiện trả nút «Chọn bản khác…»).

**Chốt 21/12** (mô phỏng #502, chủ dự án đồng ý 09:03):

- Một câu `loi.io.unreadable.missing_codec` dùng cho cả sao lưu và phục hồi, chỉ nút Đóng. `vault_backup_now` gửi `destination: null` hoặc bỏ khóa khi rỗng đều được, theo chữ ký của P-B24 khi gộp.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-05, MHT-06).

## Tiến độ

- [x] Ca Playwright đỏ trên cầu mẫu cho từng lệnh
- [x] Nối sao lưu, danh sách thế hệ, nơi lưu, nhật ký
- [x] Nối phục hồi, tiến độ, hủy
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Sao lưu ngay khi `backup.destination` rỗng: adapter mở hộp chọn; chọn xong thì thiết lập ghi đúng đường dẫn, lần sau không hỏi lại.
- [x] Thẻ sao lưu hiện giờ công bố của thế hệ hiện hành từ `vault_backup_list`, không dùng giờ máy lúc bấm.
- [x] Thẻ việc nền hỏi `vault_job_status` mỗi 500 ms khi đang hiện; việc xong hoặc thẻ đóng thì ngừng hỏi (đếm lần gọi bằng đồng hồ giả P-B19).
- [x] Hủy trả `cancelled = false`: thẻ giữ tiến độ đang có, không báo lỗi.
- [x] Lõi trả `missing_codec` cho `m01_idea`: thẻ hiện câu nêu tên Ý tưởng, chỉ có nút Đóng; `unsupported_table` với `field = tr_terms`: câu nêu tên «Đối chiếu bản dịch», không hiện chuỗi `tr_terms`; `missing_record`: câu chung, không Thử lại (cầu mẫu).
- [x] `unsupported_table` với `field = ideas`: câu nêu tên Ý tưởng.
- [ ] **Người kiểm:** trên Windows, sao lưu ra thư mục mới, đóng mở ứng dụng, thẻ vẫn hiện đúng giờ; phục hồi vào thư mục trống mở được kho mới.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #547, Hà Đạt vòng 2, CI 5/5 sau hai lần chạy lại Windows theo `duyet-pr.md` §1, gộp `f4b879f` 22/12).

## Không làm

Màn nhập gói và xuất (phiếu dựng màn riêng); «Mở thư mục», «Mở thư mục kho», «Chuyển kho…» (ẩn ở v0).

## Bàn giao

- Đã đọc: 6/6. Đọc thêm để đối chiếu chữ ký, chủ bảng và tên mô-đun: `bridge/{backup-commands,sample-backup,sample-commands,commands,vault,tauri-search,runtime,gen/commands}.ts`, `types/gen/{Vault*,CfgLocalSet*,JobSubmission,LibShelfListRes,Story,EdResumeGetRes}.ts`, `features/settings/*.svelte`, `app/{main.ts,App.svelte,VaultGate.svelte,router.ts}`, `i18n/{vi.json,translate.ts}`, `tests/{backup-settings,search-b29}.spec.js`, `src-tauri/src/{configuration,main,backup,backup/manual,jobs}.rs`, `src-tauri/src/tests/package_jobs.rs`, `n6_framework/configuration/{local,scope}.rs`, `so_chu_so_huu.toml`, `danh_muc_ma.toml`, `mien-ho-tro.md` (MHT-02), `check_generated_ts.py`.
- Đã xong:
  - **Rust (ngoại lệ TL 21/12):** thêm `cfg_local_get` (`CfgLocalGetRes` chỉ `{ value }` theo khuôn `cfg_local_set`) ở `src-tauri/src/configuration.rs`, đăng ký ở `main.rs`, sinh `CfgLocalGet{Req,Res}.ts` và `bridge/gen/commands.ts`; thêm ca thử ở `src-tauri/src/tests/package_jobs.rs`.
  - **Cầu thật:** tách giao diện `BackupSettingsSource` / `BackupRecoverySource` ở `backup-commands.ts`; tạo `app/src/lib/bridge/tauri-backup.ts` trả `BackupSettingsSource` (wrapper sinh, `pickVaultFolder()`, `lib_shelf_list` phân trang; `destination === ""` không gọi `vault_backup_list`; `cfgLocalSet` xác thực `backup.destination` khác rỗng qua `vault_backup_list` thư viện trước khi ghi; `vaultBackupList` đảo bản sao `[...res.generations].reverse()` giữ nguyên `coverage` theo ID; `vault_backup_now` gửi `destination: null`; bỏ wrapper 4c chưa dùng). Nối `SettingsPage` (`BackupSettingsSource`) trong `App.svelte` khi `isTauri()`; `VaultFolderRecovery` nhận `BackupRecoverySource`. `BackupSample.folder()` trả `string | null`, thêm `loadStories?`; `sample-commands.ts` nhận `fields[]`.
  - **Lỗi codec & `RestoreDialog`:** thêm 10 khóa `module.*` từ `[mo_dun]` vào `vi.json`; sửa `backup-text.ts` (bảng tĩnh theo `so_chu_so_huu.toml`, gom tên không trùng, tiền tố/mã lạ về `loi.io.unreadable`, chỉ nút Đóng kể cả khi `restoring = true`). Sửa lỗi thật ở `RestoreDialog.svelte`: chụp `target = folder` trước `onclose()` để `onopen` không nhận `null`.
  - **Ca đỏ → xanh:** `backup-b28.spec.js` (11/11 đỏ → xanh; 3 ca sửa vòng 1: OneDrive, 3 thế hệ 290/355/412, `pickerResult: null`), `local_setting_is_read_through_cfg_local_get` (đỏ → xanh).
- Kiểm: `cargo fmt --check`, `kiem_tra.py` 2361/0, `kiem_hop_dong.py` 338/0, `check_boundaries.py` 315/0, `check_generated_ts.py` khớp, `check_phieu_doc.py` 183/0 (chỉ cảnh báo stale); `svelte-check` 0 lỗi/0 cảnh báo, `eslint`, `prettier` đạt; Playwright `backup-b28` + `backup-settings` 55/55. Vòng này không sửa Rust (CI commit trước 5/5; chờ CI 5/5 cho commit mới). Không đổi bố cục P-B26 (không ảnh chụp mới; chưa ghi `Lilikan-No-hinh.md` do ngoài tệp phiếu). Còn chờ: **Người kiểm** Windows.
- Còn mở: `VaultGate` 4c giữ cầu mẫu vì `backup.rs` trả `{ vault_id }`, chưa có `vault_folder` (đã tách khỏi `tauriBackup`).
- Tiêu hao: không đo được % hạn mức; 2 phiên.

**Câu hỏi cho TL:**
1. `VaultRebuildFolderReq` (`backup.rs:217`) đòi `policy_version`/`config_version` (đã gỡ khỏi `tauriBackup`, để lại cho việc 4c). Chuyển vào adapter ở phiếu sau?
2. `CfgLocalGetRes` chỉ trả `{ value }` (`ScopeSource` chưa xuất `ts-rs`). Có cần thêm `source` sau?
3. Tách phiếu nối `VaultGate` 4c khi `backup.rs` trả `vault_folder`?
