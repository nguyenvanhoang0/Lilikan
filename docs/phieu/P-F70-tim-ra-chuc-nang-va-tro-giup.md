# P-F70 · Tìm ra chức năng bằng Bảng lệnh; Trợ giúp đủ mục, đọc được khi kho chưa mở, giấy phép đúng

- **Tạo lúc** 2026-12-30 17:00 (UTC+07:00)
- **Ảnh hưởng đến** Bảng lệnh, Trợ giúp, câu ở màn trống.
- **Bản sửa của** Không có. Gộp P-E67, P-C41 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu mục đích 30/12 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1610-hoc-cach-dung.md), MD-174, MD-176, MD-177, MD-178. TL sửa 30/12 theo mô phỏng [#1463](https://github.com/nguyenvanhoang0/Lilikan/pull/1463). TL sửa 30/12 theo [đối chiếu mục đích 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1472](https://github.com/nguyenvanhoang0/Lilikan/pull/1472). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). Chủ dự án chốt 30/12 21:05. TL sửa 31/12 theo [đối chiếu giao diện 23:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2312-bang-lenh.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1472 đã duyệt 30/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md), [P-C39](P-C39-danh-sach-giay-phep-phan-mem.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**11 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F70`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/commands.ts` | dòng 55–161 | 55–161 | 361 |
| 2 | `app/src/lib/features/command-palette/palette.ts` | dòng 76–90 | 76–90 | 60 |
| 3 | `app/src/lib/features/command-palette/palette.ts` | dòng 207–256 | 207–256 | 212 |
| 4 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 1–63 | 1–63 | 288 |
| 5 | `app/src/lib/features/settings-general/vi.json` | dòng 48–75 | 48–75 | 232 |
| 6 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 160–170 | 160–170 | 60 |
| 7 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 1–182 | 1–182 | 572 |
| 8 | `src-tauri/src/main.rs` | dòng 332–377 | 332–377 | 48 |
| 9 | `docs/phieu/P-C39-danh-sach-giay-phep-phan-mem.md` | dòng 25–68 | 25–68 | 605 |
| 10 | `app/src/app/Navbar.svelte` | dòng 137–158 | 137–158 | 58 |
| 11 | `app/src/lib/features/library/DraftList.svelte` | dòng 60–95 | 60–95 | 114 |

## Mục tiêu

Trước khi tắt máy muốn sao lưu, gõ Ctrl+Shift+P, «sao lưu», Enter: tới đúng trang. Lỡ xóa một Chương, vào Trợ giúp: có mục «Lấy lại chữ đã xóa», hai câu và nút «Mở Lưu trữ». Nay Bảng lệnh đáp «Không có kết quả khớp», còn Trợ giúp có bốn câu và không nhắc Lưu trữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bảng lệnh, gõ «thư viện», «tìm kiếm», «cài đặt», «phím tắt», «sao lưu», «trợ giúp», «lưu trữ»; có dấu và không dấu | mỗi từ ra một lệnh, Enter tới đúng trang, đúng nhóm |
| 1b | Bảng lệnh: gõ «ghi», «tên», «>mở» rồi Enter | dòng chọn sẵn là «Ghi ý nhanh», «Đổi tên», «Mở nhanh», không phải «Nghiêng», «Mũi tên →», «Một khung» (HD-273) |
| 1c | Gõ «phiên bản», «so sánh», «cảnh dự kiến», «gắn cảnh» trong Soạn thảo | mở cột Phiên bản, mở form ở cột Timeline; công cụ tắt thì ẩn (HD-274) |
| 1d | Gõ «tạo hồ sơ», «wiki mới», «xuất» | «Tạo hồ sơ Wiki» và «Xuất cả Truyện ra Markdown…», thay cho «Mở Hồ sơ mới», «Mở Xuất Markdown» (HD-278) |
| 1e | Con chuột đứng yên dưới khung, bấm ↓ | chỉ **một** dòng sáng; chuột **di chuyển** mới dời dòng đang chọn, như `Dropdown` (HD-277) |
| 2 | Gõ «>» chưa có chữ | hiện **hết** lệnh, cuộn được; gõ vào thì lọc như nay |
| 3 | Rời Soạn thảo bằng các lệnh ở ca 1 khi còn chữ chưa lưu | qua cổng rời màn sẵn có |
| 4 | Lệnh của việc chưa mở được (kho chỉ đọc, công cụ tắt) | theo luật sẵn có của Bảng lệnh |
| 5 | «Bắt đầu với Lilikan» | bỏ «và Ảnh»; câu sao lưu nói đúng: chọn nơi lưu rồi app mới tự sao lưu |
| 6 | Trợ giúp có thêm sáu mục | «Sao lưu ở đâu», «Lấy lại chữ đã xóa», «Đổi sang máy khác», «Bật thêm công cụ», «Báo lỗi», «Dữ liệu của bạn»; mỗi mục hai, ba câu và một nút mở đúng trang; đọc được khi mất mạng |
| 7 | Mở Trợ giúp khi kho chưa mở được (Phần 2) | đọc được; nút dẫn tới trang cần kho thì mờ, kèm «Cần mở kho trước» |
| 8 | Truyện 40 Chương, không có bài rời | «Chưa có bài nào để ngoài Chương.» thay «Chưa có bản thảo nào.»; ở Thư viện giữ câu cũ |
| 9 | Màn Tìm kiếm | «Tìm trong Chương và bản thảo» (`search.query.placeholder`); đầu nhóm «Chương và bản thảo · …» ở ba khóa `search.results.counts*`. Hai khóa «Chương có kết quả», «Nháp có kết quả» giữ nguyên |
| 10 | Tab Timeline rỗng ở Thư viện | thêm câu «Xếp cảnh theo thứ tự kể, hoặc ghi lịch sử của thế giới trước khi có Chương.» |
| 11 | Trợ giúp › «Thư viện chức năng»; gõ «lịch», «lich» | danh mục mọi chức năng đang có: tên, một câu, nơi mở (bấm được), chỗ bật nếu đang tắt; tìm có dấu và không dấu; nhóm như Bộ công cụ. Chức năng chưa làm thì không có trong danh mục |

## Phạm vi sửa

`app/src/lib/features/command-palette/`, `app/src/app/` (nối đích của lệnh), `app/src/lib/features/settings-general/`, `app/src/lib/i18n/vi.json`, `app/src/lib/features/scene-forms/` (chỉ câu ở ca 10), `app/src/lib/features/library/` (chỉ câu trống của bản thảo ở trang Truyện), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Phần này không Rust. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Lệnh mới dẫn bằng địa chỉ màn sẵn có, không dựng màn thứ hai.
- **«Dữ liệu của bạn»** ba câu: truyện nằm ở đâu; app ghi gì trên máy (giờ viết, «tắt được» chỉ ghi khi [P-F51](P-F51-muc-tieu-theo-ky.md) đã gộp; giờ mở app và lỗi, tự xóa sau 14 ngày, không có chữ của truyện); app có gửi gì đi không. Câu cuối chỉ viết điều đã đo (ca mạng ở [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)); chưa đo thì bỏ câu đó; P-C30 thêm vào sau khi đo.
- Nội dung sáu mục viết cho người không rành máy, đúng với app lúc gộp: tra lại đường bấm thật từng câu, ghi ở Bàn giao. [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) (#1412) đổi cách có nơi sao lưu đầu tiên: bên gộp sau sửa câu theo.
- «Báo lỗi»: cách sao chép số phiên bản và chỗ gửi. Chỗ gửi chưa chốt thì chỉ nói phần đầu, ghi ở Bàn giao.
- **Trang «Thư viện chức năng»** (ca 11; câu 19, [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)): chủ dự án chốt 30/12 21:05, bản đầu có, **chỉ là danh mục**; đếm số lần dùng để đợt 6. Lấy tên và công tắc từ danh mục tính năng sẵn có, không chép tay một danh sách thứ hai.
- Lối mở Bảng lệnh bằng chuột: [P-F05](P-F05-menu-tai-lieu-du-lenh.md). Tìm trong Cài đặt: [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md).
- #1397, #1410 sửa `Navbar.svelte`; #1387, #1412, #1435 sửa `App.svelte`: bên gộp sau lấy `main`.
- **Thứ tự kết quả:** khớp từ đầu tên, rồi khớp đầu một từ, rồi khớp giữa từ; trong mỗi bậc khớp đúng dấu đứng trước, còn lại giữ thứ tự danh mục. Bản thử A24 so chuỗi con nên cũng chạy nhầm: ghi Chỗ lệch, cả nền dòng rê chuột.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** hướng dẫn từng bước đè lên màn; hướng dẫn trên web.

## Phần 2 · Trợ giúp hiện phiên bản và mã bản dựng (từ P-E67 cũ)

### Mục tiêu

Người thử mở Cài đặt › Trợ giúp, thấy «Lilikan 0.1.0 · a1b2c3d», bấm Sao chép rồi dán vào báo lỗi.

### Phạm vi sửa

`app/src/app/Navbar.svelte`, `App.svelte` (mở Trợ giúp khi chưa có kho); `app/src/lib/features/settings-general/HelpGroup.svelte`, `vi.json` của thư mục, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `src-tauri/src/main.rs` và tệp lệnh; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh `vault_app_info_get`, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

### Hợp đồng

- `vault_app_info_get` (đọc, không cần kho, Req rỗng) trả { `version`, `commit?` }; commit từ `LILIKAN_BUILD_COMMIT` lúc dựng, như P-C29 đã đặt.
- Một dòng: tên app, phiên bản, commit bảy ký tự; nút Sao chép dòng đó. Bản dựng trên máy người làm không có commit thì ghi «bản thử trên máy».
- Hiện cả khi kho khóa hay mất mạng. **Kho chưa mở được thì nút «Trợ giúp» trên thanh điều hướng bấm được,** mở nhóm Trợ giúp ngay trên màn đó, có lối quay lại. Nay nút luôn mờ, đúng lúc tác giả cần nhất (MD-172). Cài đặt vẫn mờ kèm lý do như [P-F22](P-F22-thanh-dieu-huong-ro-dang-o-dau.md) (#1397): bên gộp sau lấy `main`.
- Ca thử: lần đầu dùng, kho bị chương trình khác giữ, kho hỏng; mỗi ca mở Trợ giúp, sao chép dòng phiên bản, quay lại đúng màn.

### Miền hỗ trợ

- Trong miền: MHT-05; sáu chủ đề.
- **Ngoài miền:** kiểm bản mới; ghi chú phát hành.

## Phần 3 · Giấy phép: bỏ văn bản thừa, thêm hai phần của bộ cài, phép kiểm không sót tệp (từ P-C41 cũ)

### Mục tiêu

Danh sách giấy phép trong Trợ giúp đủ và đúng cho bản beta: không hiện GPL cho phần mà app dùng theo BSD, và có cả những phần nằm trong bộ cài.

### Việc

1. **`zstd`:** thư viện cho chọn BSD hoặc GPL-2.0; app dùng theo **BSD**. Bỏ văn bản `zstd/COPYING`, ghi một dòng «dùng theo giấy phép BSD».
2. **WebView2 Runtime:** bộ cài mang trình cài của Microsoft: thêm một mục ghi tay, tên và liên kết điều khoản của Microsoft, ghi rõ là phần của Microsoft, không phải mã nguồn mở.
3. **`nsis_tauri_utils`:** thêm một mục ghi tay kèm văn bản giấy phép. Phiên bản lấy theo bản đi cùng Tauri CLI mà CI đang dựng bộ cài, ghi nguồn ở Bàn giao.
4. `tools/gen_licenses.py` nhận thêm tên tệp `THIRD_PARTY_LICENSES`, `THIRD-PARTY-NOTICES`, `NOTICES`; tệp trông như giấy phép mà bị bỏ qua thì in tên ra.
5. `tools/check_licenses.py` so danh sách tệp kê khai với mọi `Cargo.toml`, `package.json` trong repo; thiếu thì đỏ.
6. Bấm «Thử lại» bằng bàn phím xong, focus vào danh sách, không rơi về đầu trang.
7. **Bộ gỡ cài** thêm một câu ở trang xác nhận: «Bản đang viết vẫn ở lại máy này, trong thư mục …. Cài lại Lilikan là mở được. Bản sao lưu nằm ở nơi bạn đã chọn, bộ gỡ không đụng tới.» (MD-183). Đường dẫn là `$LOCALAPPDATA\${BUNDLEID}`, nơi giữ bản đang viết, **khác** `$INSTDIR`; đặt qua `MUI_UNCONFIRMPAGE_TEXT_TOP`. Đối chiếu [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) về nơi sao lưu.

### Phạm vi sửa

`src-tauri/windows/` (`installer.nsi`, `Vietnamese.nsh`, việc 7), `tools/gen_licenses.py`, `tools/check_licenses.py`, `app/public/licenses.json`, `app/src/lib/features/settings-general/` (chỉ mục 6), `app/tests/`.

### Miền hỗ trợ

- Trong miền: MHT-02.
- **Ngoài miền:** giấy phép của phông (đã có hộp riêng).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Phần 2
- [x] Phần 3
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [x] Phần 2: Ca ở Mục tiêu; kho chưa mở vẫn hiện.
- [x] Phần 2: Số phiên bản ở Trợ giúp bằng số ghi trong tệp chẩn đoán và số ghi vào kho (hai nơi đó không ghi commit).
- [x] Phần 3: Mỗi việc 1 đến 5 có một phép kiểm đỏ trước khi sửa; việc 6 có một ca Playwright.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đếm số lần dùng chức năng; nhắc tác giả thử công cụ.

## Bàn giao

- **Đã đọc:** 11/11. Đọc thêm vì mục lục không đủ: `App.svelte`, `StudioPage.svelte`, `VaultGate.svelte`, `ToolRail.svelte`, `ChapterScenes.svelte`, `SceneLayer.svelte`, `toolset/catalog.ts`, hai tệp `tools/*licenses.py`, `LibraryPage.svelte`.
- **Phần chính:** bảy trang của vỏ là lệnh «Mở …»; `#/settings/keys`, `#/settings/help` là địa chỉ mới. Menu «⋯ tài liệu» lên đầu danh mục để «tên» ra «Đổi tên» trước «Mũi tên →». «Gắn cảnh» mở cột Timeline và hộp tạo cảnh cho chữ đang bôi, không bôi thì cho đoạn có con trỏ.
- **Thư viện chức năng** là màn `feature-library`, tên và công tắc lấy từ danh mục Bộ công cụ; bộ thử đỏ khi sổ đăng ký có màn thật mà danh mục chưa nhắc. Màn Lịch chưa có thật nên không có trong danh mục.
- **Phần 2:** `vault_app_info_get`; Trợ giúp mở được ở màn chưa mở kho, kho bị giữ, kho hỏng (màn «Chưa mở được kho» của P-F28).
- **Phần 3:** `nsis_tauri_utils` 0.5.3 là bản tauri-cli 2.11.5 tải về. Điều khoản WebView2: `developer.microsoft.com/microsoft-edge/api/eula/webview2`. `tools/` sửa theo Phạm vi sửa của phiếu.
- **Quyết định TL 31/12:** ca 5 giữ theo P-E75. Câu ở trang gỡ cài đã rút, tính ra ba dòng với tên người dùng 20 chữ.
- **Quyết định TL 31/12 (sau vòng 1):** danh mục thêm Tìm và thay, Mở nhanh, Hai khung, Giao diện, Nhập gói (màn mới của main) và các từ hay gõ. «Mở» đưa về bài đang viết kèm đúng cột, bảng; chưa viết gì thì mờ. «Hai khung» chỉ chia khi tab đang một khung. «Dữ liệu của bạn» thêm câu về bản chụp bộ nhớ (MD-290), đã đối chiếu `crash_dumps.rs`.
- **Lệch câu TL đề nghị ở «Đổi sang máy khác»:** «Phục hồi toàn Thư viện…» chỉ liệt kê gói ở nơi lưu đang dùng, không cho chọn thư mục vừa chép. Lối đúng sau P-G43 là «Mở kho khác…»; có ca đi đủ từng nút.
- **Bốn mục Nên sửa vòng 1:** đã làm. Phần 3 việc 4 có ca tự thử ở `check_licenses.py`; hai ca hồi quy (Trợ giúp nhường màn kho, giữ dòng đã chọn khi thêm dấu) đỏ khi bỏ đúng đoạn mã.
- **Đỏ trên mã cũ:** bốn ca mới của `palette.test.js`; 14/16 ca Playwright mang tên P-F70, hai ca còn lại (mở Lưu trữ, tắt Timeline) là hồi quy.
- **Ngoài phạm vi, lý do:** bốn tệp mã của `scene-forms/`, vì ca 1c cần mở form cảnh từ Bảng lệnh; `shell/registry.ts`, vì «Mở» phải mang theo cột cần mở.
- **Đổi kỳ vọng bộ thử cũ:** nhóm lệnh khi gõ «>» không còn 8 dòng; «Trợ giúp» trên thanh lúc chưa mở kho không còn mờ; các câu ở ca 8, 9.
- **Đường bấm sáu mục:** đối chiếu nhãn trong mã, chạy nút trên cầu mẫu; chưa thử trên Windows. Chỗ gửi lỗi chưa chốt nên «Báo lỗi» chỉ sao chép phiên bản. Chưa ghi «tắt được» (P-F51), chưa viết câu về mạng (P-C30).
- **Người kiểm (Windows):** trang xác nhận gỡ cài hiện đủ câu, không bị cắt.
- **Kiểm:** mọi lệnh ở `AGENTS.md` đạt sau khi lấy main, `cargo test` (5.658), 3.251 ca Playwright và `node --test`. Ba ca `rebuild_faults::p_c13_*` cần chạy không có quyền root; ca «20,000 words…» đỏ khi máy nặng tải, chạy riêng thì đạt.
- **Tiêu hao:** ba phiên; phiên đầu vượt mốc 150k, không đo được số chính xác.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Thứ tự kết quả lệnh | theo danh mục | ba bậc khớp, đúng dấu trước | HD-273 |
| Nền dòng rê chuột | có | không có | HD-277 |
| Thư viện chức năng | số lần dùng, lọc, kỳ đếm | chỉ danh mục, ô tìm, chọn Truyện | chủ dự án 30/12 |
| Trợ giúp | Hướng dẫn, Giấy phép | thêm Phiên bản, Câu hỏi thường gặp | phiếu chốt |
