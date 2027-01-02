# Lilikan · Hợp đồng giao tiếp v0

- **Tạo lúc** 2026-12-03 16:05 (UTC+07:00)
- **Ảnh hưởng đến** [15 · Kế hoạch phát triển theo mô-đun](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §3 (đề xuất sinh kiểu TypeScript: chốt ts-rs; quy ước lệnh và lỗi ở đây), §4 bước 0–1 (hợp đồng v0 đã đủ để giao S0); [12 · Công nghệ](../hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) (thêm ts-rs vào danh sách thư viện); [Chia nhóm lưu trữ SQLite](Lilikan-Chia-nhom-luu-tru-SQLite-2026-12-02.md) §11 S4 (hợp đồng đọc Wiki, Timeline, Lịch v1 đã có bản giả); [Thiết kế SQLite](Lilikan-Thiet-ke-SQLite-2026-12-02.md) (thêm 6 sự kiện mô-đun vào danh mục, thêm vị trí sự kiện vào dữ liệu mẫu). Cập nhật 05/12: [miền hỗ trợ](../quy-trinh/mien-ho-tro.md) cho số nguyên, gồm cách viết dạng nguyên (§3), và giá trị lỗi (§4).
- **Bản sửa của** Không có.

Hợp đồng giữa lõi Rust và giao diện TypeScript, và giữa các mô-đun với nhau. Cùng với [DDL v0 và hợp đồng dữ liệu](Lilikan-Thiet-ke-SQLite-2026-12-02.md#hop-dong-v0), tài liệu này đóng **hợp đồng v0**: đủ để giao bước S0–S3 cho nhiều tài khoản cùng làm mà không tự đặt tên, kiểu hay mã lỗi riêng. Tệp máy đọc nằm ở [`hop-dong/`](hop-dong/); bộ kiểm `hop-dong/kiem_hop_dong.py` chạy 198 ca, 0 lỗi.

## 1. Sinh kiểu Rust → TypeScript: chọn ts-rs

| Lựa chọn | Tình trạng (tra 03/12) | Hợp với Lilikan? |
|---|---|---|
| **tauri-specta** (specta v2) | Vẫn ở bản 2.0.0-rc; specta v2 cũng đang phát triển. Sinh được cả chữ ký lệnh và sự kiện | Tiện nhất nhưng đặt hợp đồng lõi lên thư viện chưa ổn định; đổi bản rc có thể đổi tên kiểu sinh ra |
| **ts-rs** | Bản ổn định 12.x, MSRV 1.88; có biến `TS_RS_LARGE_INT` để xuất `i64` thành `number` | Chỉ sinh kiểu, không sinh chữ ký lệnh. Bù bằng quy ước một lệnh một `Req` một `Res` (mục 2) nên tên lệnh suy ra được |
| **typeshare** | Ổn định 1.x, hướng nhiều ngôn ngữ (Swift, Kotlin…) | Mạnh ở FFI nhiều nền tảng; Lilikan chỉ cần TypeScript |

**Chốt: ts-rs.** Cấu hình trong `.cargo/config.toml` của repo code:

```toml
[env]
TS_RS_EXPORT_DIR = { value = "src/lib/types/gen", relative = true }
TS_RS_LARGE_INT = "number"   # thời điểm *_utc_ms < 2^53, an toàn với number
```

Chữ ký lệnh phía TypeScript sinh từ `hop-dong/lenh_nen_v0.toml` bằng một script nhỏ (`invoke<TenLenhRes>('ten_lenh', { req })`). Khi tauri-specta ra bản ổn định có thể chuyển sang mà không đổi tên lệnh hay kiểu, vì quy ước dưới đây độc lập với công cụ.

## 2. Lệnh Tauri

| Quy tắc | Nội dung |
|---|---|
| Tên | `<tiền tố>_<đối tượng>_<việc>`, chữ thường gạch dưới. Tiền tố cho biết phần sở hữu: `vault` N1, `lib` N2, `ed` N3, `ver` N4, `search` N5, `cfg` N6, `idea`, `wiki`, `rel`, `tl`, `cal`, `prop`, `moc`, `jour`, `pub`, `tr` cho M1–M10 |
| Tham số | Đúng một tham số `req: <TenLenh>Req`; tên kiểu là tên lệnh viết PascalCase (`lib_story_create` → `LibStoryCreateReq`, `LibStoryCreateRes`) |
| Kết quả | `Result<<TenLenh>Res, AppError>` |
| Loại | `query` chỉ đọc. `mutation` ghi: `req.op_id` (UUID) để thử lại không tạo trùng; lệnh sửa Doc có `expected_rev` |
| Giao dịch | Một mutation là một giao dịch SQLite, ghi kèm `core_events` (LT-02, §6 Thiết kế SQLite) |
| Chạy dài | Nhập, xuất, sao lưu, dựng lại chỉ mục trả `job_id`; tiến độ qua sự kiện và `vault_job_status` |
| Chủ sở hữu | Lệnh chỉ ghi bảng của phần mang tiền tố; cần ghi phần khác thì gọi lệnh lõi của phần đó trong cùng giao dịch |

**Lệnh đọc ghi lịch sử mở cục bộ (quyết định 06/12, sau duyệt P-A09).** `ed_doc_open` vẫn là lệnh đọc, không có `op_id`. Lượt mở ở khung chính được ghi kèm vào lịch sử mở cục bộ (`local_doc_opens`); đây là dữ liệu tiện ích trên máy, không cần chống trùng: gửi lại cùng yêu cầu có thể đếm thêm một lần. Thứ tự Mở gần nhất xếp theo thứ tự ghi bền, không theo giờ UTC (MHT-04).

**Mở kho và vòng lưu ở adapter (quyết định 07/12, sau duyệt P-B05).**
- Khởi động không chỉ định kho thì adapter mở kho mở thành công gần nhất trên máy (theo `open_seq` của sổ đăng ký kho, MHT-05). Thư mục kho vắng thì vẫn trả `opened` với `folder_exists = false`, để tác giả viết tiếp trên bản làm việc; bản làm việc không mở được thì trả đúng mã lỗi (chủ dự án đổi 29/12, [P-E76](../phieu/P-E76-thu-muc-kho-vang-van-viet-duoc.md)). Máy chưa từng có kho thì dựng kho ở `Documents\Lilikan`, không được thì ở hồ sơ người dùng, và trả `opened`; chỗ đó đang có bản sao lưu thì trả `unknown`; hệ điều hành không cho biết chỗ nào thì trả `cancelled` ([P-E78](../phieu/P-E78-lan-dau-mo-app-viet-ngay.md)). `vault_open` không tự bật hộp chọn. Thư mục chưa có trong sổ chỉ được dựng kho khi kèm `create_new`; không kèm thì trả `unknown` cùng bản sao lưu nhận ra trong thư mục, chỉ đọc ([P-E71](../phieu/P-E71-mo-kho-nhan-ra-ban-sao-luu.md)).
- Kiểu IPC của `vault_open` trả `{ status: "opened", ... }`, `{ status: "unknown", ... }`, hoặc `{ status: "cancelled" }` khi không có kho nào để tự mở và cũng không có chỗ để dựng kho đầu tiên. Dựng kho mới, hay phục hồi, vào thư mục trùng, nằm trong hoặc bao ngoài thư mục của một kho trong sổ thì trả lỗi `conflict.state` với `folder_in_use` ([P-F88](../phieu/P-F88-don-sau-cac-dot-31-12.md)). Ba kết quả trên là bình thường, giao diện hỏi hoặc về màn Chưa mở kho, không hiện lỗi.
- Vòng lưu (không phải bridge) đặt hạn chờ kết quả mỗi lượt `[luu] cho_ket_qua_toi_da`. Quá hạn coi như chưa có kết quả, gửi lại nguyên nội dung cùng `op_id`, tính vào `gui_lai_toi_da`; phản hồi muộn của lượt trước được lõi chống trùng. Kết quả thành công đầu tiên của bất kỳ lượt nào cùng `op_id`, kể cả lượt đã quá hạn, được nhận và dừng gửi lại (07/12, vòng 5 P-B05). Hết `gui_lai_toi_da` mà không lượt nào có kết quả thì lượt chốt đang chờ nhận `op.timeout`. Từ 30/12 (P-E93) vòng lưu không dừng ở lỗi `retry = true`: lõi trả lỗi đó, hoặc quá hạn đã hết `gui_lai_toi_da`, thì gửi lại cùng `op_id` sau `[luu] thu_lai_khi_loi_dau`, mỗi lần lỗi tiếp gấp đôi tới `thu_lai_khi_loi_tran`, tới khi thành công; từ lượt lỗi thứ hai liền nhau thì báo cho tác giả. Việc chờ kết quả gắn với yêu cầu, không với từng lượt gửi: từ lượt gửi đầu tới khi thành công hoặc vòng lưu dừng, lỗi có thể thử (`retry = true`) hay quá hạn của một lượt không bỏ kết quả của lượt khác cùng `op_id`; các nhánh chờ được giải phóng khi yêu cầu kết thúc (07/12 chiều, sau duyệt vòng 5 P-B05). `flush("session_end")` chờ tối đa hạn này mỗi lần thử.

**Gửi lại cùng `op_id` (quyết định 06/12, MHT-06).** Giao diện chỉ gửi lại khi lượt đầu chưa trả kết quả, và gửi lại trước mọi mutation khác lên cùng đích. Lõi chống lặp bằng bảng lịch sử thao tác sẵn có của từng phần (`archive_ops`, `structure_ops`, revision Doc…) hoặc dùng `op_id` làm ID của đối tượng mới; lệnh đặt giá trị áp lại cùng giá trị là đủ. Không có bảng biên nhận chung. Mutation tạo đối tượng ghi sự kiện tạo (`structure.created`, `doc.created`) như mọi mutation khác.

**Dấu thao tác cho nhật ký (quyết định 08/12, P-B14).** Lệnh `cfg_activity_mark` (N6, mutation, theo mẫu `cfg_diag_mark`):
- `CfgActivityMarkReq { op_id, doc_id, revision_id, marks: [{ kind, age_ms, added, removed }] }`; `CfgActivityMarkRes { accepted }` (đã nhận, chưa bảo đảm ghi đĩa). `kind` thuộc `[n6.journal] txn_kind`.
- **Chỉ dấu của nội dung đã bền:** giao diện gom dấu của các giao dịch đã chốt (sau IME) vào lượt lưu đang chờ; chỉ gửi khi lượt lưu chứa chúng trả thành công, kèm `revision_id` của lượt đó. Lượt lưu thất bại thì dấu đi theo lượt lưu kế tiếp chứa cùng nội dung; tác giả bỏ phần chưa lưu (17 §5.2 bất biến 2) thì bỏ dấu tương ứng. Lưu không đổi revision không gửi dấu.
- **Một đồng hồ:** dấu không mang giờ. `age_ms` là tuổi của dấu lúc gửi theo đồng hồ đơn điệu của trang (`performance.now`), không âm. `age_ms` tính tại **từng lượt gọi IPC**; các lượt gửi lại cùng `op_id` chỉ khác nhau ở `age_ms` (ngoại lệ có chủ ý của "gửi lại nguyên nội dung", 08/12 sau duyệt vòng 1 #93, C2). Adapter quy mốc dấu = mốc nhận của adapter − `age_ms` theo đồng hồ đơn điệu, UTC suy từ đó trong miền đồng hồ hiện tại (MHT-04); sắp xếp và kẹp theo 17 §6.6 bất biến 8; các dấu trong một lượt giữ thứ tự gửi.
- **Gửi lại:** cùng `op_id` thì adapter không chuyển lần hai (MHT-06). Adapter nhớ **mọi** `op_id` của lệnh này đã nhận trong suốt lần mở kho, không chỉ mã cuối của mỗi Doc (C3).
- **Đích của lô:** xác định từ `revision_id` đã gửi (revision thuộc đúng một Doc và một nhánh), không tra theo lần mở khung; không tìm thấy revision thì bỏ lô (B14-Q2). Dấu là dữ liệu tiện ích: adapter nhận rồi trả `accepted`, lỗi ghi nhật ký không chặn luồng viết.
- Adapter gọi `record_edit` cho từng dấu với cờ ghi hiệu lực của Doc như các tín hiệu khác; `ed_doc_save` vẫn chỉ báo hoạt động sử dụng.

Danh sách 40 lệnh của luồng viết (S0–S3; 03/12 bổ sung `ed_resume_set` ghi điểm Viết tiếp và `cfg_diag_mark` nhận mốc đo từ giao diện, cho bước 4) ở `hop-dong/lenh_nen_v0.toml`, mỗi lệnh ghi loại và bước của tài liệu 15. Lệnh mô-đun thêm vào cùng tệp khi giao bước 7.

## 3. Ánh xạ kiểu

| SQLite | Rust | TypeScript | Ghi chú |
|---|---|---|---|
| `BLOB` 16 byte (ID) | newtype theo loại: `StoryId(Uuid)`… | `string` có nhãn: `type StoryId = string & { readonly __k: 'story' }` | Dạng chữ thường có gạch; không gửi BLOB qua IPC |
| `INTEGER` `*_utc_ms` | `i64` | `number` | UTC mili giây; hiển thị theo múi giờ máy |
| `INTEGER` 0/1 | `bool` | `boolean` | |
| `INTEGER` khác | `i64` | `number` | |
| `REAL` | `f64` | `number` | `world_min` là phút thế giới |
| `TEXT` mã đóng (`CHECK IN`) | `enum` với `#[serde(rename_all = "snake_case")]` | hợp chuỗi `'a' \| 'b'` | |
| `TEXT` mã mở | `String` | `string`, kèm hằng sinh từ `danh_muc_ma.toml` | Không dùng enum để thêm mã không phải đổi kiểu |
| `TEXT` JSON có schema | struct theo `sqlite/json/*.schema.json` | kiểu sinh từ struct | Cột `tu_do`: `serde_json::Value` → `unknown` |
| `sort_key` | `String` | `string` | Chỉ số phân số; giao diện không tự sinh, gọi lệnh dời |

Trường tùy chọn là `Option<T>` → `T | null` (không dùng `undefined`). Tên trường giữ `snake_case` ở cả hai phía để khớp DDL và JSON Schema.

**Miền số nguyên (quyết định 05/12, MHT-01).** Mọi số nguyên qua IPC và hợp đồng đọc nằm trong từ −9007199254740991 đến 9007199254740991 (±(2^53 − 1)), vì TypeScript dùng `number`. Schema ghi cả `minimum` và `maximum` cho mọi trường `integer` (`kiem_hop_dong.py` ca HD-SO kiểm); số ngoài khoảng bị schema từ chối, mã Rust không bật `arbitrary_precision`.

**Cách viết số nguyên (quyết định 05/12, MHT-01).** Trường số nguyên trong JSON viết ở dạng chính tắc mà `JSON.stringify` tạo ra: chỉ chữ số, có thể có dấu trừ, không `-0`, không phần lẻ, không mũ. Miền tính theo nguồn tạo ra trong hệ thống (`JSON.stringify` của giao diện, bản giả trong `gia/`), không theo mọi cách viết mà JSON hay JSON Schema cho phép. Mã Rust đọc bằng `as_i64`/`as_u64` và từ chối mọi dạng khác (`-0`, `1.0`, `1e3`); không cần đọc đúng các dạng đó, nên không có bước đọc qua số thực hay giữ chuỗi số gốc. Bộ kiểm HD-GIA đọc bản giả với kiểu `integer` chặt và từ chối token `-0`.

## 4. Lỗi

```rust
#[derive(Serialize, TS)]
pub struct AppError {
    pub code: String,                    // "<nhóm>.<lỗi>" theo hop-dong/loi.toml
    pub retry: bool,                     // gửi lại cùng op_id được
    pub detail: Option<String>,          // cho chẩn đoán, không hiện nguyên cho tác giả
    pub fields: Option<Vec<FieldError>>, // input.invalid: { field, reason_key }
}
```

`hop-dong/loi.toml` có 10 nhóm và 22 mã, mỗi mã ghi `retry` và cách hiện (toast, inline, dialog, banner). Giao diện tra thông báo theo khóa `loi.<code>`. Lõi ghi mọi `internal.*` và `db.integrity` vào chẩn đoán kèm mã lượt. Thêm mã: thêm dòng ở `loi.toml`, không đặt mã trong mã nguồn.

**Giá trị lỗi sai nghĩa (quyết định 05/12, MHT-03).** Giá trị lỗi mà IPC trả về phải có mã trong `loi.toml`, `retry` đúng với mã đó và đủ bốn trường. Sai một trong các điều đó thì giao diện coi là `internal.bug`: kiểu và mã cùng sinh từ TOML, nên sai nghĩa là lỗi phía lõi; chuẩn hóa lại sẽ che lỗi, còn tin cờ `retry` sai có thể hiện nút thử lại sai. Bộ xác thực nằm trong mã TypeScript do `tools/gen_ts.py` sinh; chỗ gọi lệnh dùng lại, không viết bộ xác thực riêng.

## 5. Sự kiện

| Kênh | Nguồn | Tên |
|---|---|---|
| Lõi → giao diện | `core_events` sau khi giao dịch xong | `core://<event_kind>`, ví dụ `core://doc.saved`; payload theo `sqlite/json/su_kien.schema.json` |
| Việc nền | `op_jobs`, `op_attempts` | `job://<job_id>` với tiến độ, kết quả |
| Mô-đun → mô-đun | `core_events` với `event_kind` có tiền tố mã hợp đồng | `wiki.profile_changed`, `wiki.profile_merged`, `tl.scene_changed`, `tl.order_changed`, `cal.time_changed`, `cal.calendar_changed` (đã thêm vào danh mục) |

Bên nhận đọc theo con trỏ `event_consumers`, không nghe trực tiếp giao diện; tắt rồi bật lại thì bắt kịp từ con trỏ hoặc đối chiếu toàn phần khi quá 90 ngày (XN-04).

## 6. Hợp đồng đọc có phiên bản

Mô-đun có bên phụ thuộc công bố hợp đồng đọc (09 · Hợp đồng dùng chung). v0 có ba hợp đồng, mỗi cái gồm định nghĩa (`hop-dong/doc/*.toml`), JSON Schema kết quả (`hop-dong/json/`) và bản giả (`hop-dong/gia/`):

| Hợp đồng | Chủ | Phương thức | Bên đọc |
|---|---|---|---|
| `wiki.v1` | M2 | `profile_get`, `find_by_name`, `profiles_list`, `resolve` | M3, M6, M7, M10, M4, N5, N3 |
| `timeline.v1` | M4 | `narrative_units`, `scene_get`, `presence` | M5, M6, M7, M1, N5, M2 |
| `lich.v1` | M5 | `lines`, `scene_times`, `events_in_range`, `events_get`, `format` | M3, M7, M4, N5 |

Quy tắc chung:

- **Gọi trong lõi**, không qua IPC: `wiki::v1::profile_get(&tx, …)`. Bên đọc chỉ thấy kiểu của hợp đồng, không đọc bảng của bên cung cấp.
- **Theo lô:** phương thức nhận danh sách ID (tối đa 500) và trả `missing` thay vì lỗi từng ID.
- **Phiên bản:** thêm trường tùy chọn hoặc phương thức mới giữ v1; đổi nghĩa hoặc bỏ trường thì mở v2 song song, giữ v1 ít nhất một bản phát hành lớn. Mô-đun khai báo phiên bản cần trong manifest; không còn phục vụ thì báo `contract.version`.
- **Khi bên cung cấp tắt:** trả `contract.provider_off`; mỗi hợp đồng ghi cách bên đọc xử lý (`khi_tat`).
- **Bản giả là nghiệm thu:** bên đọc dựng trên bản giả khi bên cung cấp chưa xong; lõi thật phải trả đúng các ca bản giả trên dữ liệu mẫu.

Hành vi chốt trong v1:

- `find_by_name` so khớp toàn chuỗi bằng `bo_dau` (không dấu), `exact` cho biết khớp đúng dấu; tiêu đề hồ sơ tính là tên vai `primary`; chỉ tên đã xác nhận.
- `narrative_units`: Chương theo `sort_key` trong nhánh; cảnh theo vị trí chữ của neo Bản văn phần đầu; Chương chưa chia cảnh là một đơn vị; cảnh chưa có bản văn đứng sau, theo `plan_sort_key` (quyết định 26/11).
- `scene_times`: giờ cuối trống lấy giờ đầu của cảnh liền sau theo thứ tự kể (`end_inferred = true`), chỉ khi cảnh đó đã gắn giờ đầu, cùng dòng, không sớm hơn (hồi tưởng) và cách không quá `gap_threshold_min` của Truyện; không thì `null` và **không** gửi việc (chủ dự án chốt 2/1; `scene_missing_time` chỉ dành cho cảnh chưa có giờ đầu). Lịch đã bỏ thì `calendar_id = null`, `calendar_link_hidden = true`, giá trị gốc giữ.

## 7. Bộ kiểm `kiem_hop_dong.py`

| Ca | Kiểm |
|---|---|
| HD-LOI | Mã đúng dạng, nhóm có khai báo, `retry` và cách hiện hợp lệ |
| HD-LENH | Tên lệnh đúng dạng, tiền tố trỏ phần có trong danh mục, loại và bước hợp lệ |
| HD-DOC | Chủ và sự kiện có trong danh mục; **mọi cột nguồn có trong DDL v0**; kiểu kết quả có trong schema; schema hợp lệ |
| HD-GIA | Tham số bản giả khớp định nghĩa, kết quả đạt schema, mọi phương thức có ca |
| HD-SO | Mọi trường `integer` trong schema có `minimum` và `maximum` trong ±(2^53 − 1); giá trị cận nhận, vượt cận và dạng thập phân như `1.0` bị từ chối; bản giả không có token `-0` |
| HD-THAM | **Truy vấn tham chiếu trên dữ liệu mẫu cho ra đúng bản giả** (10 trong 11 phương thức; `format` cần bộ quy đổi lịch của lõi) |

Đã thử làm sai một bản giả và một cột nguồn: bộ kiểm bắt cả hai. Truy vấn tham chiếu trong tệp là đặc tả hành vi để đối chiếu; `narrative_units` dùng `plan_sort_key` thay cho vị trí chữ (lõi thật xếp theo vị trí chữ của neo).

Thêm vào dữ liệu mẫu SQLite: một mốc thế giới và vị trí đã chốt cho sự kiện “Lũ về”, để `events_in_range` có ca không rỗng. Bộ kiểm SQLite vẫn đạt (1.858 ca).

## 8. Còn lại sau v0

- Hợp đồng đọc của M3 (cho M7, bản đồ) và M6 (cho M7, N4 khi kiểm gộp tuyến): viết trước khi giao bước 8–9.
- Script sinh chữ ký lệnh và hằng mã TypeScript từ các tệp TOML: phiếu đầu của S0.
- Lệnh của mô-đun: thêm vào `lenh_nen_v0.toml` (hoặc tệp riêng theo mô-đun) khi giao bước 7.

Nguồn tra cứu: [tauri-specta trên lib.rs](https://lib.rs/crates/tauri-specta), [ts-rs 12.0.1 trên docs.rs](https://docs.rs/crate/ts-rs/latest), [typeshare trên GitHub](https://github.com/1Password/typeshare).
