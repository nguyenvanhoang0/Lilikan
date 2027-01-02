# Lilikan · Quy ước mã

- **Tạo lúc** 2026-12-04 08:45 (UTC+07:00)
- **Ảnh hưởng đến** [AGENTS.md](../../AGENTS.md) (dẫn tới đây); [phien-code.md](phien-code.md), [duyet-pr.md](duyet-pr.md); mọi tệp trong `crates/`, `src-tauri/`, `app/`, `tools/`.
- **Bản sửa của** Không có. Quyết định 04/12: **chú thích viết tiếng Việt, mọi thứ khác trong mã viết tiếng Anh.**

Máy kiểm phần nào được thì để máy kiểm (mục 2, 3); phần còn lại người duyệt đối chiếu theo tệp này.

## 1. Ngôn ngữ

| Thứ | Ngôn ngữ | Ví dụ |
|---|---|---|
| Định danh: biến, hàm, kiểu, hằng, mô-đun, trường, tham số | Tiếng Anh | `Vault::open`, `write`, `StoryId`, `ERROR_CODES` |
| Tên tệp và thư mục trong `crates/`, `src-tauri/`, `app/`, `tools/` | Tiếng Anh | `foundation/n1_vault/storage.rs`, `ui/overlay/` |
| Tên bộ thử | Tiếng Anh, nói hành vi | `rolls_back_when_closure_fails` |
| Chú thích (`//`, `///`, `//!`, `#`, `/** */`, `<!-- -->`) | **Tiếng Việt** | `/// Ghi trong một giao dịch; lỗi thì bỏ mọi thay đổi.` |
| Chuỗi chẩn đoán không hiện cho tác giả (`AppError.detail`, log, thông điệp assert) | Tiếng Anh | `"migration checksum mismatch: 0003"` |
| Chữ hiện cho tác giả | Qua khóa dịch (mục 5), nội dung tiếng Việt trong tệp ngôn ngữ | `t('library.empty.title')` |
| Commit, mô tả PR, tài liệu `docs/` | Tiếng Việt | theo AGENTS.md |

Ngoại lệ, giữ nguyên như hiện có:

- **Giá trị lấy từ danh mục** dùng đúng như danh mục, kể cả khi là chữ Việt không dấu: mã phần (`m07_moc`), mã lỗi, mã loại, khóa thiết lập. Đây là dữ liệu, không phải định danh.
- **Tệp dữ liệu và cấu hình của dự án** giữ khóa hiện có: TOML trong `docs/phat-trien/`, `SO_HUU.toml`. Mã đọc chúng đặt biến tiếng Anh (`owners = toml['thu_muc']`).
- **SQL** theo Thiết kế SQLite §3 (tên bảng, cột tiếng Anh; tiền tố mô-đun như trong DDL). Không sửa migration đã có để đổi tên.
- **Bộ kiểm tài liệu** `docs/phat-trien/sqlite/kiem_tra.py`, `bo_dau.py`, `docs/phat-trien/hop-dong/kiem_hop_dong.py` còn định danh tiếng Việt; chuyển ở một phiếu riêng. Mã mới thêm vào các tệp đó viết tiếng Anh.

### Bảng từ

Dùng đúng một từ tiếng Anh cho mỗi khái niệm; khái niệm đã có bảng trong DDL v0 thì lấy từ của bảng. Từ chưa có ở đây: thêm vào bảng trong cùng PR.

| Tiếng Việt | Trong mã | | Tiếng Việt | Trong mã |
|---|---|---|---|---|
| Kho, bản làm việc | `vault`, `workspace` | | Thư viện | `library` |
| Truyện | `story` | | Quyển | `volume` |
| Chương | `chapter` | | Cảnh | `scene` |
| Doc, bản văn | `doc` | | Bản thảo độc lập | `draft` |
| Phiên bản / bản chính | `version` / `main_version` | | Mốc (revision) | `revision`; mốc đặt tay `checkpoint` |
| Nhánh, ngữ cảnh | `context`, `branch` | | Tuyến | `route` |
| Lưu trữ | `archive` | | Xóa vĩnh viễn | `purge` |
| Viết tiếp | `resume` | | Mở gần nhất | `recent` |
| Phạm vi | `scope` | | Bộ công cụ | `kit` |
| Sự kiện nền | `core_event` | | Việc nền | `job` |
| Sổ đối tượng | `object_registry` | | Cần xử lý | `review_queue` |
| Ghi chú chương | `chapter_note` | | Ảnh, tài nguyên | `asset` |
| Bộ ghi phiên | `session_recorder` | | Chẩn đoán | `diagnostics` |
| Ý tưởng | `idea` | | Mệnh đề | `proposition` |
| Quan hệ | `relation` | | Lịch thế giới | `calendar` |
| Dữ kiện theo mốc | `facts` | | Hành trình viết | `journey`; mục Sản lượng `output` |
| Tiến độ, đăng kỳ | `publishing` | | Đối chiếu bản dịch | `translation` |
| Tác giả | `author` | | Phần nền / mô-đun | `foundation` / `module` |
| «Nền», trước Chương đầu | `before_story` | | Chỗ trong truyện | `narrative_place` |
| Chia Chương | `split` | | Chữ sang Doc khác, neo đi theo | `text_move` |

## 2. Định dạng

| Ngôn ngữ | Công cụ | Kiểm ở |
|---|---|---|
| Mọi tệp | `.editorconfig`: UTF-8, LF, dòng trống cuối tệp, thụt 2 (Rust, Python 4) | trình soạn |
| Rust | `rustfmt` mặc định | `cargo fmt --check` |
| TypeScript, Svelte, CSS, JSON | Prettier mặc định + `prettier-plugin-svelte` (cấu hình đặt ở P-B01) | `pnpm run format:check` |
| TypeScript, Svelte | ESLint flat config: `typescript-eslint` (recommended, type-checked), `eslint-plugin-svelte` | `pnpm run lint` |
| Python (`tools/`) | PEP 8 | người duyệt |

## 3. Rust

- **Tên** theo Rust API Guidelines: `snake_case` cho hàm, biến, mô-đun; `UpperCamelCase` cho kiểu; `SCREAMING_SNAKE_CASE` cho hằng. Hàm đổi kiểu: `to_*`, `from_*`, `as_*`, `into_*`.
- **Lỗi:** mọi hàm có thể lỗi trả `Result<_, AppError>`; mã lấy từ `loi.toml` (`AppError::new("db.busy")`), chi tiết qua `with_detail`. Đổi lỗi thư viện bằng `impl From` ở một chỗ, dùng `?`. **Ngoại lệ có tên:** lỗi `io::Error` của thao tác tệp bộ tệp (`package/`, `backup/`, `rebuild/`, `import/`) đi qua `n1_vault/file_errors.rs` ([P-A23](../phieu/P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md)), không qua `From<io::Error>` của kho SQLite.
- **Cấm** (lint ở `Cargo.toml` gốc, CI chặn): `unwrap`, `expect`, `panic!`, `todo!`, `dbg!`, `println!`, `unsafe`. Bộ thử được dùng `unwrap`, `expect`, `panic` (`clippy.toml`).
- **Bố cục:** mỗi phần một thư mục (`foundation/n1_vault/`) có `mod.rs`; thư mục con theo trách nhiệm (`storage/`). Tệp quá khoảng 400 dòng mã (không tính khối `#[cfg(test)]`) thì cân nhắc tách. Đây là gợi ý, chưa có công cụ kiểm: người duyệt ghi Nên sửa, không ghi Chặn.
- **Bộ thử:** `#[cfg(test)] mod tests` cuối tệp, hoặc `tests.rs` cạnh `mod.rs` khi dài. Mỗi ca nghiệm thu của phiếu có ít nhất một bộ thử, chú thích dòng đầu `// Nghiệm thu P-A01: …`.
- **Kiểm đầu ra bằng schema** (05/12): đầu ra có JSON Schema (nội dung editor theo schema nút, kết quả adapter mẫu, hợp đồng đọc) được kiểm bằng schema ngay trong bộ thử, cả ở các ca kết hợp thao tác (định dạng qua xuống dòng, dán, nạp lại), không chỉ trên dữ liệu mẫu đầu vào.
- **Bộ thử chỉ xóa thứ nó tạo** (05/12): mỗi lượt chạy tạo thư mục tạm tên riêng (Rust `tempfile`/helper thư mục tạm của N1, Node `fs.mkdtemp`) và chỉ xóa thư mục đó. Không xóa đệ quy một đường dẫn cố định trong repo. Áp dụng cho cả bộ thử Rust, Node và Playwright.
- **Mục công khai** (`pub`) có `///` tiếng Việt: làm gì, lỗi trả mã nào, bất biến cần giữ.
- **Thư viện mới:** khai ở `[workspace.dependencies]`, crate dùng `x.workspace = true`, commit `Cargo.lock` cùng PR, ghi lý do chọn trong mô tả PR. Crate mới khai `[lints] workspace = true`.

## 4. Chú thích

- Viết **vì sao** và **ràng buộc**, không kể lại mã: "Giữ khóa trước khi panic lan ra để lần gọi sau vẫn dùng được kết nối", không phải "mở khóa mutex".
- Dẫn đặc tả theo tên ngắn và mục: `Thiết kế SQLite §3`, `17 §5.2`, `phiếu P-A07`.
- Không để mã bị chú thích tắt. Việc còn dở ghi mã phiếu: `// Còn lại: P-A07 thay bằng hàng ghi một luồng.` Không dùng `TODO` trống.
- Chú thích đầu tệp (`//!`) nói tệp làm gì và chủ sở hữu theo `SO_HUU.toml` khi không hiển nhiên.

## 5. TypeScript và Svelte

- **Tên tệp:** thành phần `PascalCase.svelte`; mô-đun TS `kebab-case.ts`; ví dụ catalog `Ten.catalog.svelte`.
- **Tên trong mã:** `camelCase` cho biến, hàm; `PascalCase` cho kiểu, thành phần; `SCREAMING_SNAKE_CASE` cho hằng cấp mô-đun.
- **Kiểu:** TypeScript `strict`; không `any`; kiểu dữ liệu từ lõi chỉ lấy ở `app/src/lib/types/gen/`, lệnh gọi qua `app/src/lib/bridge/`.
- **Svelte 5:** dùng runes (`$state`, `$derived`, `$props`); không dùng store cũ cho trạng thái mới. **Tệp `.svelte` quá khoảng 800 dòng** thì phần mới đặt ở tệp `.svelte.ts` riêng có bộ thử, không chép thêm vào tệp lớn; phiếu chạm phần nào của `StudioPage.svelte`, `App.svelte` thì dời được phần đó ra (31/12).
- **Thuộc tính mới trong lược đồ trình soạn** (nút, dấu) phải có mặc định `null`, nghĩa là «như cũ»; không thì bản app cũ mở mọi bài ở chế độ chỉ đọc (P-K36).
- **CSS:** chỉ biến token của `app/src/lib/ui/token/`; không mã màu, cỡ chữ, khoảng cách cứng.
- **Chữ hiện cho tác giả:** không viết cứng trong thành phần. Gọi `t('<khóa>', { tham_so })` với khóa tiếng Anh theo dạng `<vùng>.<thành phần>.<ý>` (`library.empty.title`, `error.db.busy`); nội dung tiếng Việt ở `app/src/lib/i18n/vi.json`. Không ghép câu bằng cộng chuỗi; câu có số dùng tham số. Hạ tầng `t()` dựng ở P-B02.
- **Chữ của màn mới** (22/12): từ khi P-B62 gộp, màn đăng ký ở `app/src/lib/features/<tên>/` để chữ trong `vi.json` của chính thư mục đó, khóa bắt đầu bằng tên thư mục (gạch nối đổi thành gạch dưới). Khóa trùng giữa hai tệp làm bộ thử đỏ.
- **Hai ngôn ngữ giao diện** (2/1): cạnh mỗi `vi.json` có `en.json` cùng bộ khóa. Từ khi [P-U05](../phieu/P-U05-chon-ngon-ngu-giao-dien.md) gộp, PR thêm hay sửa chữ thì thêm, sửa luôn câu Anh theo [bảng thuật ngữ](thuat-ngu-tieng-anh.md). Số nhiều viết `{count|chapter|chapters}`. Ngày, số, tên ngôn ngữ, xếp chữ cái lấy từ một tệp chung, không viết `"vi"` trong màn.
- **Nhiều phiếu cùng thêm khóa** (05/12): phần chữ dùng chung và các màn có trước P-B62 vẫn giữ một tệp `app/src/lib/i18n/vi.json`. Mỗi phiếu thêm khóa trong khối tiền tố vùng của mình (`ui.basic.*`, `ui.overlay.*`…), xếp theo thứ tự chữ trong khối, không sửa khối của phiếu khác. Tham số thiếu giá trị thì giữ nguyên `{name}` và cảnh báo trong console ở bản dev.
- **Nhóm của tệp thử Playwright** (1/1, P-C51): dòng đầu mỗi `app/tests/*.spec.js` ghi `// nhóm: <tên>, <tên>`, tên là thư mục màn trong `features/`, thư mục dùng chung (`ui`, `editor`, `shell`, `app`…) hoặc `chinh`; PR sửa màn nào thì CI chạy nhóm đó, tệp chưa ghi nhóm chạy ở mọi PR (`tools/ci_specs.py`).
- **Ca lặp** (1/1, P-C51): vòng lặp chạy cùng một ca qua nhiều chủ đề hay bề rộng thì giữ chủ đề Sáng và bề rộng hẹp nhất, các lượt còn lại ghi `{ tag: width === 1100 ? [] : "@lap" }`; ca có nghĩa khác nhau theo bề rộng thì không ghi nhãn.

## 6. Mã sinh tự động

- Định danh sinh ra cũng theo mục 1: tên kiểu ts-rs lấy từ tên Rust; `tools/gen_ts.py` sinh hằng tiếng Anh (`KIND`, `EVENT_KIND`), giá trị giữ đúng mã danh mục.
- Tệp sinh đầu bằng chú thích "Sinh bởi … — không sửa tay" và có bộ kiểm so với bản commit.

## 7. Khi duyệt

Người duyệt đối chiếu mục 1, 3, 4, 5 (máy không kiểm). Định danh tiếng Việt, chữ hiện cứng trong thành phần, chú thích tiếng Anh, `TODO` không mã phiếu: **Nên sửa** (duyet-pr.md §7), kể cả khi PR chỉ còn lỗi này.
