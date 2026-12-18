# P-B24 · Lệnh Tauri nhập, xuất, sao lưu và hộp chọn tệp

- **Làn** B · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md) (chỉ cho phần `vault_backup_now`/`vault_backup_list`: hàm dấu Wiki Dùng chung), [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A18](P-A18-nhap-goi-co-xem-truoc.md), [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), [P-A19](P-A19-xuat-chuong-markdown.md), [P-C13](P-C13-khoi-phuc-va-dung-lai-chi-muc.md) (dựng chỉ mục sau phục hồi); **Mở khóa** P-B28

## Mục lục đọc

**4 mục · khoảng 5.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B24`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B22-man-chua-mo-kho-theo-a19.md` | Đã chốt (11/12 chiều, sửa 12/12 theo duyệt vòng 1 của #154, TL) | 33–41 | 392 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | toàn tệp | 1–75 | 1.759 |
| 3 | `src-tauri/src/vault.rs` | toàn tệp | 1–564 | 2.269 |
| 4 | `docs/quy-trinh/quy-uoc-ma.md` | toàn tệp | 1–99 | 1.496 |

Ngoài bảng: Bàn giao của P-A16, P-A17, P-A18, P-A25, P-A26, P-A19 và P-C13 sau khi gộp (chữ ký hàm lõi); `src-tauri/src/state.rs`; `docs/phat-trien/hop-dong/loi.toml` cho `hien` của từng mã.

## Mục tiêu

Nối hàm lõi vào lệnh Tauri: `vault_backup_now`, `vault_backup_list`, `vault_backup_restore`, `vault_import_preview`, `vault_import`, `vault_export`, `vault_job_status`, `vault_rebuild_folder`, `vault_folder_relink`, kèm hộp chọn tệp hoặc thư mục của hệ điều hành. Lệnh chỉ chuyển đổi: không SQL, không nghiệp vụ. Kiểm bằng: gọi mỗi lệnh qua Tauri với bản giả hàm lõi, `job_id` trả về và `vault_job_status` báo tiến độ.

## Nội dung cần làm

1. Mỗi lệnh đúng tên, một `Req` một `Res`, `Result<Res, AppError>`, mutation có `op_id`, theo `lenh_nen_v0.toml` (không đổi tên). Chín lệnh B24 cộng `vault_job_cancel` (TL thêm 16/12, mục 3).
2. Hộp chọn tệp hoặc thư mục: không thêm lệnh `pick_*`; theo mặc định TL 16/12 ở Điểm nối «Hộp chọn».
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

Không đổi tên lệnh hay mã lỗi. Nếu cần trường mới trong `Req`/`Res`: ghi **Cần chốt** và dừng ở kế hoạch.

## Điểm nối

Mọi hàm ở `crates/lilikan-core/src/foundation/n1_vault/` (đã đối chiếu với `main` 16/12). Tên kiểu `Req`/`Res` của lệnh chưa có trong mã: người làm đặt theo `quy-uoc-ma.md` ở kế hoạch, có `op_id` cho mutation. Bảng đối chiếu dữ liệu của màn nằm ở `docs/thiet-ke/van-ban/B4-Cai-dat.md` (dòng «Cần chốt» là việc của P-B26, không chặn phiếu này).

- **Sao lưu (P-A16):** `Backup::new(&Vault, &dyn Clock)`; `status(&BackupRequest, &CodecRegistry) -> BackupStatus { state, generations: Vec<BackupGeneration>, coverage }` cho `vault_backup_list`; `run(job_id, &BackupRequest, &CodecRegistry, &AtomicBool) -> BackupGeneration` cho `vault_backup_now`. `BackupRequest { destination, scope: PackageScope, policy: BackupPolicy, policy_version, config_version, shared_dependencies: Option<&DependencyStamp> }`; `BackupPolicy` gồm `SessionEnd`, `CatchUp`, `Manual`, `FullLibrary`: lệnh tay dùng `Manual`, bản Toàn Thư viện dùng `FullLibrary`. `after_save` và `after_resume` nhận hàng đợi nền do adapter cấp. `DependencyStamp` là hàm `Fn(&Transaction) -> Result<Option<String>, AppError>` (kiểu ở `backup/mod.rs`): adapter dùng `m02_wiki::shared_wiki_stamp(tx, story_id)` của P-M15 trong đúng giao dịch A16 cho phạm vi Truyện. Mục cấp Thư viện và Toàn Thư viện dùng mốc của phạm vi, không có dấu tham chiếu riêng theo Truyện. Lỗi `destination` hoặc `synced_destination` đi nguyên theo mục 9.
- **Phục hồi (P-A17):** `vault_backup_restore(&RestoreVaultRequest { job_id, package_directory, vault_folder, staging_root }, &RestoreCodecRegistry, &dyn RestoreRegistry) -> RestoredVault { vault_id, unsupported_codecs }`. Adapter cài `RestoreRegistry` (`lookup`, `reserve`, `publish(VerifiedWorkspace)`) trên sổ `vaults.json` của P-B11 dưới khóa sổ hiện có. Các mã lỗi và thứ tự thao tác tệp nằm ở Bàn giao P-A17. Chỗ kho: `vault_folder_relink(&Vault, &Path, &CodecRegistry) -> Uuid` (sai ID trả `vault.id_mismatch`) và `vault_rebuild_folder(&Vault, &RebuildFolderRequest { destination, job_id, policy_version, config_version }, &CodecRegistry) -> PackageManifest`.
- **Lập lại chỉ mục (P-C13):** sau khi `publish` đăng ký thành công, `n5_search::start_search_after_restore(&SearchIndex, NonZeroU32, UtcMs) -> Option<Uuid>` (None nếu đã có Index hợp lệ). Theo dõi bằng `Vault::job_status`, hủy bằng `cancel_search_rebuild(&SearchIndex, Uuid)`; màn tìm đọc `search_status.updating`. Đăng ký lỗi thì không gọi.
- **Nhập gói (P-A18, P-A25, P-A26, P-A28):** `import::vault_import_preview(&Vault, &Path, &CodecRegistry) -> ImportPreview` (nhận gói thư mục; ZIP gửi thẳng vào lệnh đi qua bộ kiểm ở `import/archive.rs`). Rồi `stage_import_package(&Vault, &Path, job_id, &RestoreCodecRegistry) -> StagedImport` và `vault_import(&Vault, StagedImport, &RestoreCodecRegistry, &ImportRequest { decisions: BTreeMap<Uuid, ImportDecision>, allow_partial }) -> ImportResult { scope, unsupported_codecs, status }`; `vault_import_with_cancel(..., &AtomicBool)` nhận cờ hủy. Gửi lại cùng `job_id` tiếp tục từ biên nhận đã commit (P-A26). **Cảnh báo về `ImportMatch.can_reuse` (15/12, TL):** với đối tượng không phải revision, `can_reuse = false` kèm `conflict = None` nghĩa là «chưa so» (P-A25 so ở vùng tạm), không phải «không dùng lại được»; chỉ revision có `conflict.state` (`detail.kind = "identity"`) mới là «khác». Adapter chuyển nguyên hai trường, không suy ra cờ hay chữ «không dùng lại». Ví dụ: xem trước gói của chính kho, Chương `c1` không đổi → `Res` mang `can_reuse: false`, `conflict: null`. P-B24 đọc `JobStatus.receipt.unresolved_items`.
- **Xuất Markdown (P-A19):** `Vault::enqueue_markdown_export(MarkdownExportRequest { job_id, story_id, context_id, scope: ExportScope, include_archived, directory }) -> Uuid`, rồi `run_markdown_export(job_id, &AtomicBool) -> JobStatus`. `ExportScope` là `Chapter`, `Volume` hoặc `Story`. Chương cũ thiếu Doc chính trả `notfound.object` trước khi ghi: TL chốt giữ nguyên cách báo này (16/12), adapter chuyển mã.
- **Việc nền:** `Vault::job_status(job_id) -> JobStatus { phase: JobPhase, item_count, receipt }` cho `vault_job_status`; `JobPhase` gồm `Queued`, `Running`, `Done`, `Failed`, `Cancelled`. Cờ hủy là `AtomicBool` mà lõi đọc ở biên lô (`op.cancelled`): adapter giữ một cờ theo `job_id` trong `state.rs`. Lệnh hủy: Quyết định TL mục 3.
- **Hộp chọn (mục 2):** `lenh_nen_v0.toml` không có lệnh `pick_*`. Adapter đã có `AppState::pick_folder` (`FolderPicker`, plugin `tauri_plugin_dialog` ở `main.rs`) mà `vault_open` gọi khi `Req` không mang đường dẫn. Theo quyết định TL 18/12, `vault_import_preview` và `vault_import` dùng hộp chọn thư mục này khi `Req` không mang đường dẫn. Hủy trả `cancelled` trước khi gọi lõi.
- **Wiki (P-M13, P-M14):** `m02_wiki::WikiProfileRecord::from_package_record(&Value)` và `load_wiki_profile(&Transaction, &WikiProfileRecord)` do đường dựng P-A17 gọi sẵn qua `RestoreCodec`; adapter chỉ cấp `RestoreCodecRegistry` đủ codec.

### Quyết định TL (16/12, trả lời ba Cần chốt ở kế hoạch #279)

Kế hoạch phải nêu trường `Res` cho bốn dòng Cần chốt của P-B26 mà chỉ lệnh trả được: (a) giờ từng thế hệ, (b) nơi lưu gói đang dùng, (d) đường dẫn kho mới trong biên nhận phục hồi, (h) lệnh ghi `journal.in_backup`; TL chốt các trường này khi duyệt kế hoạch, cùng lúc gỡ các dòng đó ở P-B26.

1. **Lỗi sau `job_id`.** Lệnh chỉ trả `Err` trực tiếp khi lỗi xảy ra trước khi có `job_id` (đường dẫn sai, `input.invalid`, `vault.locked` lúc nhận việc). Từ khi đã trả `job_id`, mọi lỗi và việc hủy đến qua `vault_job_status`, thêm trường `error: Option<AppError>` giữ nguyên `code`, `retry`, `detail`, `fields` mà lõi trả (kể cả `io.unreadable` kèm `field=destination`, `reason_key=synced_destination`; `io.disk_full`; `op.cancelled`). Adapter giữ kết cục trong bộ nhớ theo `job_id` (không ghi đĩa) tới khi việc được gửi lại cùng `op_id` hoặc ứng dụng đóng; khi mở lại, áp dụng vòng đời ID việc đã chốt ngày 17/12 bên dưới. Không có kênh sự kiện mới. Mô tả `vault_job_status` trong `lenh_nen_v0.toml` đã nêu điều này; kiểu `Res` do phiếu này khai.
2. **Dấu Wiki Dùng chung.** Lõi chưa có hàm; bên sở hữu dữ liệu là M2, nên hàm thuộc phiếu riêng [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md). Adapter dựng `DependencyStamp` là closure gọi hàm đó với phạm vi của `BackupRequest`. Trong lúc P-M15 chưa gộp: làm các phần khác, chưa nối hai lệnh sao lưu, và **không** truyền `None` tạm (sẽ bỏ sót thay đổi Wiki Dùng chung mà không báo).
3. **Hủy.** Thêm `vault_job_cancel` (Req `{ job_id, op_id }`, Res `{ cancelled: bool }`): adapter đặt cờ `AtomicBool` của lượt chạy theo `job_id`, lõi dừng ở biên lô với `op.cancelled`; việc dựng chỉ mục C13 gọi `cancel_search_rebuild`. `job_id` lõi không biết → `notfound.object`; `job_id` lõi còn biết nhưng adapter không còn cờ (ví dụ sau khi mở lại ứng dụng) → `cancelled = false`, không lỗi. `cancelled = false` khi việc đã xong, đã dừng hoặc thuộc loại không có biên hủy (phục hồi, dựng thư mục kho); gọi lặp vẫn thành công. Hủy sau khi lõi đã công bố một kết quả thì kết cục là `Done`, không phải `Cancelled`.

### Quyết định TL (17/12, [PR #279](https://github.com/nguyenvanhoang0/Lilikan/pull/279#issuecomment-7798863363))

Biên nhận phục hồi có `vault_folder` lấy từ mục đã chốt trong sổ, kể cả khi đọc lại trên đĩa. `journal.in_backup` ghi qua `cfg_local_set` với `target = None`, giá trị bool và `op_id`; Res là `{ value }`.

Giờ công bố của từng thế hệ do A16 cung cấp. Đích cấu hình do N6 sở hữu và cần khóa, kiểu, đường ghi được đăng ký. Codec Wiki thuộc phiếu riêng của M2. Chi tiết lỗi nền C13 và đổi handle sau khi chỉ chỗ mới cần điểm nối công khai của chủ N5 và N1/Tauri.

### Chốt miền P-B24 (17/12, [PR #279](https://github.com/nguyenvanhoang0/Lilikan/pull/279#issuecomment-7809141611))

- ID việc xuất, nhập và dựng chỉ mục chỉ dùng trong lần chạy v0. Sau khi mở lại ứng dụng, tác giả chạy lại việc dở theo MHT-06. Phục hồi giữ ngoại lệ A17: cùng `job_id`, gói và đích dùng lại kết quả đã đăng ký.
- A16 phụ trách giờ công bố thế hệ. N6/TL phụ trách cấu hình đích sao lưu trên máy. Hai điểm này theo dõi ở B26.
- M2 phụ trách codec Wiki sản xuất, N5 phụ trách chi tiết lỗi bất đồng bộ và N1/Tauri phụ trách vòng đời handle sau khi nối lại. Nghiệm thu P-B24 dùng codec thử.

### Chốt phạm vi sửa vòng 1 (18/12, [quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/279#issuecomment-7829671557))

- Tới khi [P-A36](P-A36-nhap-zip-qua-vung-tam.md) gộp, đường dẫn tệp ZIP gửi thẳng vào `vault_import` trả `input.invalid` kèm chi tiết trước khi cấp việc. Lệnh xem trước vẫn nhận đường dẫn ZIP gửi thẳng. Ca nhập và gửi lại cùng ID qua IPC chuyển sang lượt nối sau P-A36.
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
- [x] Hai hộp chọn nhập dùng thư mục. Tệp ZIP gửi thẳng vào lệnh nhập trả `input.invalid` trước khi có việc.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  Kết quả CI theo PR #279 và [quy tắc tạm cho Tauri Windows](../quy-trinh/duyet-pr.md#1-máy-kiểm).

## Không làm

Màn giao diện sao lưu, nhập, xuất (P-B26, P-B28); hàm lõi (P-A16 đến P-A19); lệnh tìm (P-B29).

## Bàn giao

- **Đã đọc** 6/6 mục bước + 4/4 mục phiếu. Đọc thêm quyết định TL trên #279/#375, `duyet-pr.md` §1 và trạng thái P-A36/P-B52 để xác định phạm vi ZIP và cổng Windows. Tra danh mục lỗi và điểm nối Tauri/N1 để giữ đường xem trước, hủy và nhập thư mục.
- **Đã xong** Rebase lên `main` tại `4f2a94a`. Commit `e792e22` dùng hộp chọn thư mục ở cả hai lệnh, trả `input.invalid` trước khi cấp việc nhập tệp ZIP, giữ đường xem trước ZIP gửi thẳng. Commit `5e40bfc` giữ hai ca IPC xuất Chương cũ thiếu Doc chính và hủy C13 sau khi đăng ký kho.
- **Kiểm** `cargo test -p lilikan --bin lilikan tests::package_jobs::`: trên mã trước sửa, ca thư mục nhận hai `cancelled` và ca ZIP bị cấp việc. Sau sửa đạt 16/16. Ca phục hồi của lượt đỏ đạt khi chạy riêng và trong bộ sau sửa. Kiểm nhanh đạt 10/10. Bộ kiểm SQLite đạt 2.318 ca và hợp đồng đạt 224 ca. [CI của PR](https://github.com/nguyenvanhoang0/Lilikan/pull/279/checks).
- **Còn mở** [P-A36](P-A36-nhap-zip-qua-vung-tam.md) xây vùng tạm và mở lượt nối IPC cho cùng ZIP qua xem trước, nhập, đọc dữ liệu đã chốt và gửi lại cùng ID (MHT-06, MHT-13). P-B52 xử lý nhóm ca Windows. Hai ca IPC vòng 1 chờ Hà duyệt lại. Giờ công bố và đích sao lưu theo B26. Codec, lỗi nền chi tiết và vòng đời handle theo chủ M2/N5/N1.
- **Tiêu hao** 7 phiên làm phiếu. Chưa có số đo hạn mức 5 giờ và ngữ cảnh cao nhất.
