# P-B24 · Lệnh Tauri nhập, xuất, sao lưu và hộp chọn tệp

- **Làn** B · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A36](P-A36-nhap-zip-qua-vung-tam.md) (nhập ZIP), [P-M34](P-M34-codec-goi-wiki.md) (sao lưu và phục hồi Wiki), [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md) (chỉ cho phần `vault_backup_now`/`vault_backup_list`: hàm dấu Wiki Dùng chung), [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A18](P-A18-nhap-goi-co-xem-truoc.md), [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), [P-A19](P-A19-xuat-chuong-markdown.md), [P-C13](P-C13-khoi-phuc-va-dung-lai-chi-muc.md) (dựng chỉ mục sau phục hồi); **Mở khóa** P-B28

## Mục lục đọc

**4 mục · khoảng 7.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B24`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B22-man-chua-mo-kho-theo-a19.md` | Đã chốt (11/12 chiều, sửa 12/12 theo duyệt vòng 1 của #154, TL) | 33–41 | 392 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | toàn tệp | 1–135 | 3.533 |
| 3 | `src-tauri/src/vault.rs` | toàn tệp | 1–564 | 2.269 |
| 4 | `docs/quy-trinh/quy-uoc-ma.md` | toàn tệp | 1–99 | 1.496 |

Ngoài bảng: Bàn giao của P-A16, P-A17, P-A18, P-A25, P-A26, P-A19 và P-C13 sau khi gộp (chữ ký hàm lõi); `src-tauri/src/state.rs`; `docs/phat-trien/hop-dong/loi.toml` cho `hien` của từng mã.

## Mục tiêu

Nối hàm lõi vào lệnh Tauri: `vault_backup_now`, `vault_backup_list`, `vault_backup_restore`, `vault_import_preview`, `vault_import`, `vault_export`, `vault_job_status`, `vault_rebuild_folder`, `vault_folder_relink`, kèm hộp chọn tệp hoặc thư mục của hệ điều hành. Lệnh chỉ chuyển đổi: không SQL, không nghiệp vụ. Kiểm bằng: gọi mỗi lệnh qua Tauri với bản giả hàm lõi, `job_id` trả về và `vault_job_status` báo tiến độ.

## Nội dung cần làm

1. Mỗi lệnh đúng tên, một `Req` một `Res`, `Result<Res, AppError>`, mutation có `op_id`, theo `lenh_nen_v0.toml` (không đổi tên). Chín lệnh B24 cộng `vault_job_cancel` (TL thêm 16/12, mục 3).
2. Dùng hộp chọn gốc cho tệp ZIP hoặc thư mục. Giữ lệnh `vault_folder_pick` hiện có, không thêm lệnh chọn mới.
3. Việc nền: lệnh mutation trả `job_id` ngay; tiến độ và lỗi qua `vault_job_status`; hủy qua `vault_job_cancel`, theo Quyết định TL mục 1, 3 và mô tả hai lệnh trong `lenh_nen_v0.toml`.
4. Ánh xạ lỗi từ lõi sang `AppError` đúng mã ở `loi.toml` (`io.disk_full`, `io.unreadable`, `io.legacy_encoding`, `vault.id_mismatch`, `vault.format_newer`, `vault.locked`, `op.cancelled`, …).
5. Đăng ký lệnh ở `main.rs`; nối cầu `app/src/lib/bridge/` nếu lệnh dùng giao diện (kiểu TS sinh bằng `python3 tools/gen_ts.py`, commit kèm).
6. Nối đúng trạng thái adapter theo quy tắc "trạng thái ở adapter" của `phieu-viec.md`: mọi đường ghi và xóa trạng thái nhớ (ví dụ đích lượt mở gần nhất) được liệt kê trong kế hoạch.
7. Sau khi P-A17 dựng và kho mới đã đăng ký thành công, gọi điểm lõi dựng chỉ mục của P-C13 cho kho đã đăng ký. Trong miền MHT-02/05, kho phục hồi có ID bền, thiếu Index → nhận việc dựng và `search_status.updating = true` trong khi việc đang chạy. Nếu đăng ký lỗi → 0 lượt dựng. Lỗi khi bắt đầu dựng chỉ mục sau đăng ký giữ kho đã đăng ký để thử lại.
8. Nối trình kiểm và hàm nạp Wiki của P-M13 vào đường dựng P-A17. Nối giao diện đăng ký P-A17 vào sổ đang có theo MHT-05. Tra `job_id` cùng dấu kê khai và đích trước khi cấp kho hoặc dựng lại. Dưới khóa sổ, ý định phục hồi ghi bền ID trước đổi tên, chỉ cho phép hoàn tất từ bản đã đọc kiểm đủ. Chốt mục kho và kết quả `job_id` trong cùng lần thay `vaults.json`. Chốt giữ `open_seq = 0` và giờ mở `null`. Đường mở thông thường giữ hành vi P-B11. Ví dụ: tiến trình ngắt sau công bố J1 → lần sau đọc lại sổ trả V1, chỉ một mục và một bản làm việc. Nếu lần sau đưa J1 với gói hoặc đích khác → `conflict.state` trước ghi. Dùng lại khóa tệp và đường công bố của sổ hiện tại.
9. Chuyển nguyên trường lỗi `destination/synced_destination` từ A16 cho bên hiển thị hướng dẫn chọn NTFS cục bộ. Ví dụ: đích OneDrive → có khóa cảnh báo, ổ bị rút → giữ chẩn đoán P-A23. Nối nhà cung cấp dấu Wiki Dùng chung của lõi vào yêu cầu A16 và giữ giao dịch chụp của bên gọi. Khi thế hệ 41 đang chạy, danh sách vẫn trả thế hệ 40 đã xác thực và độ phủ 40.

## Phạm vi sửa

`src-tauri/src/` (tệp mới `backup.rs`, `import_export.rs`; `main.rs` để đăng ký; `state.rs` nếu cần trạng thái việc nền); `app/src/lib/bridge/gen/commands.ts` (sinh lại). Không chạm `crates/` (ngoài việc gọi), `app/src/` giao diện, migration.

## Hợp đồng

Theo quyết định TL 18–21/12 trên #279, giữ tên lệnh và mã lỗi.

- `vault_backup_now` và `vault_backup_list` dùng phiên bản chính sách và cấu hình 1 của v0 tại adapter. Khi thiếu đích hoặc nhận `null`, đọc `backup.destination` qua N6. Nếu chưa có, Sao lưu ngay mở hộp chọn và chỉ lưu thư mục sau khi A16 kiểm, trước khi chạy. Hủy, OneDrive, Dropbox hoặc đích truyền riêng không thay thiết lập. Danh sách trả đích cấu hình hoặc `null` và giờ công bố `published_utc_ms` của từng thế hệ.
- Biên nhận phục hồi có `vault_folder` sau đăng ký. `vault_backup_restore` trả ID ngay, `diagnostic` là `null` khi chưa có kết quả. Gửi lại cùng việc trong phiên nhận được chẩn đoán đã biết. Đọc `vault_job_status.receipt.diagnostic` khi nhập hoặc phục hồi xong để báo `legacy_revision_order` cho gói v2 cũ. Lỗi giữ nguyên cả `fields`.
- `journal.in_backup` ghi qua `cfg_local_set`. `vault_export.replace_existing` mặc định `false`, sau xác nhận dùng ID việc mới.

## Điểm nối

Điểm nối đối chiếu với `main` tại `ad5fb543` ngày 21/12. Các hàm N1 nằm trong `crates/lilikan-core/src/foundation/n1_vault/`.

- **Sao lưu (P-A16):** `Backup::new(&Vault, &dyn Clock)`; `status(&BackupRequest, &CodecRegistry) -> BackupStatus { state, generations: Vec<BackupGeneration>, coverage }` cho `vault_backup_list`; `run(job_id, &BackupRequest, &CodecRegistry, &AtomicBool) -> BackupGeneration` cho `vault_backup_now`. `BackupRequest { destination, scope: PackageScope, policy: BackupPolicy, policy_version, config_version, shared_dependencies: Option<&DependencyStamp> }`; `BackupPolicy` gồm `SessionEnd`, `CatchUp`, `Manual`, `FullLibrary`: lệnh tay dùng `Manual`, bản Toàn Thư viện dùng `FullLibrary`. `after_save` và `after_resume` nhận hàng đợi nền do adapter cấp. `DependencyStamp` là hàm `Fn(&Transaction) -> Result<Option<String>, AppError>` (kiểu ở `backup/mod.rs`): adapter dùng `m02_wiki::shared_wiki_stamp(tx, story_id)` của P-M15 trong đúng giao dịch A16 cho phạm vi Truyện. Mục cấp Thư viện và Toàn Thư viện dùng mốc của phạm vi, không có dấu tham chiếu riêng theo Truyện. Lỗi `destination` hoặc `synced_destination` đi nguyên theo mục 9.
- **Phục hồi (P-A17):** `vault_backup_restore(&RestoreVaultRequest { job_id, package_directory, vault_folder, staging_root }, &RestoreCodecRegistry, &dyn RestoreRegistry) -> RestoredVault { vault_id, unsupported_codecs, diagnostic }`. Adapter cài `RestoreRegistry` (`lookup`, `reserve`, `publish(VerifiedWorkspace)`) trên sổ `vaults.json` của P-B11 dưới khóa sổ hiện có. Các mã lỗi và thứ tự thao tác tệp nằm ở Bàn giao P-A17. Chỗ kho: `vault_folder_relink(&Vault, &Path, &CodecRegistry) -> Uuid` (sai ID trả `vault.id_mismatch`) và `vault_rebuild_folder(&Vault, &RebuildFolderRequest { destination, job_id, policy_version, config_version }, &CodecRegistry) -> PackageManifest`.
- **Lập lại chỉ mục (P-C13):** sau khi `publish` đăng ký thành công, `n5_search::start_search_after_restore(&SearchIndex, NonZeroU32, UtcMs) -> Option<Uuid>` (None nếu đã có Index hợp lệ). Theo dõi bằng `Vault::job_status`, hủy bằng `cancel_search_rebuild(&SearchIndex, Uuid)`; màn tìm đọc `search_status.updating`. Đăng ký lỗi thì không gọi.
- **Nhập gói (P-A18, P-A25, P-A26, P-A28, P-A36):** `import::vault_import_preview(&Vault, &Path, &CodecRegistry, &RestoreCodecRegistry) -> ImportPreview` (nhận gói thư mục; ZIP gửi thẳng vào lệnh đi qua bộ kiểm ở `import/archive.rs`). Rồi `stage_import_package_with_cancel(&Vault, &Path, job_id, &RestoreCodecRegistry, &AtomicBool) -> StagedImport` và `vault_import(&Vault, StagedImport, &RestoreCodecRegistry, &ImportRequest { decisions: BTreeMap<Uuid, ImportDecision>, allow_partial }) -> ImportResult { scope, unsupported_codecs, status, diagnostic }`; `vault_import_with_cancel(..., &AtomicBool)` nhận cờ hủy. Gửi lại cùng `job_id` tiếp tục từ biên nhận đã commit (P-A26). **Cảnh báo về `ImportMatch.can_reuse` (15/12, TL):** với đối tượng không phải revision, `can_reuse = false` kèm `conflict = None` nghĩa là «chưa so» (P-A25 so ở vùng tạm), không phải «không dùng lại được»; chỉ revision có `conflict.state` (`detail.kind = "identity"`) mới là «khác». Adapter chuyển nguyên hai trường, không suy ra cờ hay chữ «không dùng lại». Ví dụ: xem trước gói của chính kho, Chương `c1` không đổi → `Res` mang `can_reuse: false`, `conflict: null`. P-B24 đọc `JobStatus.receipt.unresolved_items`.
- **Xuất Markdown (P-A19):** `Vault::enqueue_markdown_export(MarkdownExportRequest { job_id, story_id, context_id, scope: ExportScope, include_archived, replace_existing, directory }) -> Uuid`, rồi `run_markdown_export(job_id, &AtomicBool) -> JobStatus`. `ExportScope` là `Chapter`, `Volume` hoặc `Story`. Chương cũ thiếu Doc chính trả `notfound.object` trước khi ghi: TL chốt giữ nguyên cách báo này (16/12), adapter chuyển mã.
- **Việc nền:** `Vault::job_status(job_id) -> JobStatus { phase: JobPhase, item_count, receipt }` cho `vault_job_status`; `JobPhase` gồm `Queued`, `Running`, `Done`, `Failed`, `Cancelled`. Cờ hủy là `AtomicBool` mà lõi đọc ở biên lô (`op.cancelled`): adapter giữ một cờ theo `job_id` trong `state.rs`. Lệnh hủy: Quyết định TL mục 3.
- **Hộp chọn** Hai lệnh nhập gọi `AppState::pick_zip` khi thiếu đường dẫn. Có thể gửi thẳng thư mục hoặc ZIP. Hủy trả `cancelled` trước khi gọi lõi.
- **Wiki** Hàm `backup::package_codecs` đăng ký `WikiPackageCodec` và bộ đọc cũ `LegacyWikiCodec` vào cả hai registry. Mỗi codec mới thêm một dòng `register` tại đây.

### Quyết định TL (16/12, trả lời ba Cần chốt ở kế hoạch #279)


1. **Lỗi sau `job_id`.** Lệnh chỉ trả `Err` trực tiếp khi lỗi xảy ra trước khi có `job_id` (đường dẫn sai, `input.invalid`, `vault.locked` lúc nhận việc). Từ khi đã trả `job_id`, mọi lỗi và việc hủy đến qua `vault_job_status`, thêm trường `error: Option<AppError>` giữ nguyên `code`, `retry`, `detail`, `fields` mà lõi trả (kể cả `io.unreadable` kèm `field=destination`, `reason_key=synced_destination`; `io.disk_full`; `op.cancelled`). Adapter giữ kết cục trong bộ nhớ theo `job_id` (không ghi đĩa) tới khi việc được gửi lại cùng `op_id` hoặc ứng dụng đóng; khi mở lại, áp dụng vòng đời ID việc đã chốt ngày 17/12 bên dưới. Không có kênh sự kiện mới. Mô tả `vault_job_status` trong `lenh_nen_v0.toml` đã nêu điều này; kiểu `Res` do phiếu này khai.
2. **Dấu Wiki Dùng chung.** Dùng `m02_wiki::shared_wiki_stamp` của [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md) trên giao dịch do A16 cấp cho Truyện.
3. **Hủy.** Thêm `vault_job_cancel` (Req `{ job_id, op_id }`, Res `{ cancelled: bool }`): adapter đặt cờ `AtomicBool` của lượt chạy theo `job_id`, lõi dừng ở biên lô với `op.cancelled`; việc dựng chỉ mục C13 gọi `cancel_search_rebuild`. `job_id` lõi không biết → `notfound.object`; `job_id` lõi còn biết nhưng adapter không còn cờ (ví dụ sau khi mở lại ứng dụng) → `cancelled = false`, không lỗi. `cancelled = false` khi việc đã xong, đã dừng hoặc thuộc loại không có biên hủy (phục hồi, dựng thư mục kho); gọi lặp vẫn thành công. Hủy sau khi lõi đã công bố một kết quả thì kết cục là `Done`, không phải `Cancelled`.

### Quyết định TL (17/12, [PR #279](https://github.com/nguyenvanhoang0/Lilikan/pull/279#issuecomment-7798863363))

Biên nhận phục hồi có `vault_folder` lấy từ mục đã chốt trong sổ, kể cả khi đọc lại trên đĩa. `journal.in_backup` ghi qua `cfg_local_set` với `target = None`, giá trị bool và `op_id`; Res là `{ value }`.

A16 cấp giờ công bố, N6 sở hữu thiết lập đích và M2 cấp codec Wiki. P-B24 nối cả ba theo quyết định 18–21/12.

### Chốt miền P-B24 (17/12, [PR #279](https://github.com/nguyenvanhoang0/Lilikan/pull/279#issuecomment-7809141611))

- ID việc xuất, nhập và dựng chỉ mục chỉ dùng trong lần chạy v0. Sau khi mở lại ứng dụng, tác giả chạy lại việc dở theo MHT-06. Phục hồi giữ ngoại lệ A17: cùng `job_id`, gói và đích dùng lại kết quả đã đăng ký.
- B26 và B28 dùng giờ thế hệ và nơi lưu qua hợp đồng trên.
- N5 phụ trách chi tiết lỗi bất đồng bộ, N1/Tauri phụ trách vòng đời handle sau khi nối lại.

### Phạm vi sau khi P-A36 gộp

- Xem trước và nhập cùng ZIP qua IPC, gửi lại cùng ID theo MHT-06 và MHT-13.
- Lượt kiểm Windows áp dụng [quy tắc tạm 18/12](../quy-trinh/duyet-pr.md#1-máy-kiểm) tới khi P-B52 gộp.

## Dữ liệu

Không migration. Không SQL ở adapter.

## Miền hỗ trợ

- Trong miền: Windows cục bộ, thư mục NTFS, tên có dấu (MHT-07 đến MHT-11) theo hàm lõi.
- **Ngoài miền:** thư mục OneDrive, Dropbox (lõi từ chối, adapter chỉ chuyển mã lỗi); hộp chọn trên ổ mạng; đo hiệu năng; nhập `.docx`, `.md`, `.txt` (lõi chưa có hàm nhập tệp, thuộc phiếu nhập tệp riêng).

## Tiến độ

- [x] Kế hoạch (danh sách lệnh, hộp chọn, trạng thái adapter, Cần chốt nếu có)
- [x] Lệnh sao lưu và phục hồi, xuất
- [x] Lệnh nhập có xem trước, dựng lại và chỉ chỗ mới
- [x] Hộp chọn, ánh xạ lỗi, đăng ký IPC, kiểu TS sinh
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Mỗi lệnh có ca qua Tauri với hàm lõi giả: thành công, lỗi đúng mã, hủy
- [x] `vault_job_cancel`: việc đang chạy → `cancelled = true` và `Cancelled` ở biên lô; việc đã xong → `false` và `Done` giữ nguyên; `job_id` lạ → `notfound.object`. Lỗi sau `job_id` đọc đúng mã và `fields` qua `vault_job_status.error`
- [x] Ca thật của `vault_backup_restore` qua P-A17: đăng ký thành công mới khởi động đúng một việc dựng chỉ mục C13, quan sát `updating`; đăng ký lỗi thì không khởi động
- [x] Lặp ca 3–4 của A17 với gói thật, `vaults.json` thật và trạng thái adapter mở lại từ đĩa. Ngắt trước công bố → chưa có mục kho; thử lại công bố đúng một mục. Ngắt sau công bố trước trả kết quả → cùng `job_id` trả đúng ID đã lưu, không thêm bản làm việc. Kiểm ca kề đổi gói hoặc đích và chạy lại các ca P-B11 (kể cả sổ cũ).
- [x] Mọi lệnh đã đăng ký ở `main.rs`
- [x] ZIP hợp lệ qua xem trước, nhập và gửi lại cùng ID. ZIP hỏng báo `io.unreadable`.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #279, Hà Đạt vòng 3 duyệt hạn chế, CI 5/5 sau một lần chạy lại b17, b33, gộp `83ee8a0` 21/12)
  Kết quả CI theo PR #279 và [quy tắc tạm cho Tauri Windows](../quy-trinh/duyet-pr.md#1-máy-kiểm).

## Không làm

Màn giao diện sao lưu, nhập, xuất (P-B26, P-B28); hàm lõi (P-A16 đến P-A19); lệnh tìm (P-B29).

## Bàn giao

- Đã đọc 6/6 mục bước + 4/4 mục phiếu. Đọc thêm Hợp đồng, Điểm nối, Nghiệm thu và Bàn giao để cập nhật phiếu, các dòng P-B26/B28 về đích và phiên bản để kiểm bên gọi, `duyet-pr.md` §1 và trạng thái P-B52 để đối chiếu CI. Chủ dự án cho phép bỏ điều kiện báo cáo mới hơn commit cuối.
- **Bất biến** Giờ của thế hệ khớp biên nhận. N6 chỉ lưu đích đã kiểm. Hai registry giữ ID hồ sơ Wiki. Gửi lại ZIP không nhân bản. Ghi đè cần xác nhận và ID mới. Lỗi và chẩn đoán theo đúng việc, không đổi đường mở và đóng kho.
- **Đỏ trước sửa** Sau rebase và chỉ nối chữ ký để biên dịch, `cargo test -p lilikan tests::package_jobs` đạt 13/18. Năm ca đỏ do thiếu giờ thế hệ, thiếu `policy_version`, `missing_codec` của M2, từ chối ZIP và nhận lại ID cũ khi đổi cờ ghi đè. B1 vòng 2 từng đỏ sáu ca B16 trên Windows ở `bb22495`, đã xanh ở `6c3dce9`.
- **Đã làm** Rebase lên `ad5fb543`, sinh lại cầu và kiểu TS, nối các quyết định TL 18–21/12 theo Hợp đồng. Giữ ca Chương cũ và hủy C13. Ca Wiki dùng codec thật, bộ thử chỉ chặn ở biên chụp. Không thêm phụ thuộc, tệp hay feature.
- **Kiểm** Linux đạt 10/10 mục `quick_check.py`, 18/18 ca IPC gói, 1.491 ca Rust (3 bỏ qua), fmt và Clippy. SQLite 2.335, hợp đồng 338, ranh giới 312, phiếu 179, kiểm tệp sinh và ba lệnh pnpm đều đạt. Bộ thử gói v2 cũ dùng Python có sẵn để bỏ write_seq, tính lại hash và tạo ZIP. B1 chờ CI commit mới, kiểm riêng restored_workspace_is_registered_once_across_processes trên Windows trước khi mời duyệt vòng 3.
- **Tiêu hao** 9 phiên làm phiếu. Chưa có số đo hạn mức 5 giờ và ngữ cảnh cao nhất.
