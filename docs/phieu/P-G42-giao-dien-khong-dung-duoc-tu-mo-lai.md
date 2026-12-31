# P-G42 · Giao diện không dựng được hay bị treo thì tự mở lại, không để màn trắng

- **Tạo lúc** 2026-12-30 20:18 (UTC+07:00)
- **Ảnh hưởng đến** Cửa sổ chính, khởi động.
- **Bản sửa của** Không có. Chủ dự án báo 30/12 20:05: để app mở khoảng 4 giờ thì màn trắng cả thanh tiêu đề. Ảnh Console 20:13: trang vừa tải lại, bảy tệp giao diện hỏng vì `net::ERR_NETWORK_CHANGED`; Ctrl+R thì app lên lại. TL dựng lại được 30/12. Chủ dự án duyệt nội dung phiếu 20:16. Chủ dự án chốt 30/12 21:05. TL sửa 30/12 theo mô phỏng [#1507](https://github.com/nguyenvanhoang0/Lilikan/pull/1507). TL sửa 30/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2030.md). TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1515](https://github.com/nguyenvanhoang0/Lilikan/pull/1515).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N13), UI/UX · **Mô phỏng** #1515 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md), [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md), [P-B21](P-B21-man-su-co-theo-a19.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**16 mục · khoảng 5.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G42`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/index.html` | dòng 1–12 | 1–12 | 69 |
| 2 | `app/src/app/main.ts` | dòng 1–114 | 1–114 | 586 |
| 3 | `src-tauri/src/webview2/lib.rs` | dòng 1–53 | 1–53 | 220 |
| 4 | `src-tauri/src/window_recovery/webview.rs` | dòng 1–59 | 1–59 | 144 |
| 5 | `src-tauri/src/window_recovery/windows.rs` | dòng 60–125 | 60–125 | 228 |
| 6 | `src-tauri/src/window_recovery/activation.rs` | dòng 277–470 | 277–470 | 564 |
| 7 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | dòng 26–66 | 26–66 | 1.304 |
| 8 | `src-tauri/src/window_recovery/activation.rs` | dòng 1–155 | 1–155 | 459 |
| 9 | `src-tauri/src/window_recovery.rs` | dòng 138–249 | 138–249 | 271 |
| 10 | `src-tauri/src/window_recovery/incident_window.rs` | dòng 1–116 | 1–116 | 400 |
| 11 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 168–237 | 168–237 | 209 |
| 12 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 388–418 | 388–418 | 49 |
| 13 | `src-tauri/tauri.conf.json` | dòng 1–14 | 1–14 | 38 |
| 14 | `src-tauri/src/main.rs` | dòng 322–353 | 322–353 | 32 |
| 15 | `src-tauri/src/window_recovery/windows.rs` | dòng 161–232 | 161–232 | 207 |
| 16 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 122–151 | 122–151 | 188 |

## Mục tiêu

Chạy từ mã nguồn, để app mở, máy ngủ rồi thức: mạng đổi trạng thái đúng lúc trang đang tải lại, vài tệp giao diện hỏng. Một, hai giây sau app tự hiện lại, không phải bấm gì. Nay màn chỉ còn màu nền, mất cả thanh tiêu đề, đứng mãi tới khi bấm Ctrl+R.

Giao diện bị treo ở bản cài thì cũng tự mở lại. Nay adapter chỉ xử lý khi tiến trình hiển thị **sập**, bỏ qua sự kiện «không phản hồi» của WebView2.

## Nguyên nhân

- Vite mất kết nối rồi nối lại thì tự tải lại cả trang. Trong lượt đó chỉ cần một mô-đun của `main.ts` không tải được là `#app` trống, không câu báo; tệp tải được trở lại thì trang vẫn trống.
- Bản cài mang sẵn tệp giao diện, không qua Vite, nên không gặp đường này. Nhưng khi giao diện không dựng được vì lý do khác thì cũng trống như vậy.
- `webview2/lib.rs`, `on_failure`: chỉ nhận hai loại tiến trình thoát, các loại khác rơi vào `_ => {}`.

## Bất biến

1. Cửa sổ chính không bao giờ đứng ở màn trống: hoặc đang tự thử, hoặc có câu và nút.
2. Mọi vòng tự thử đều có giới hạn; không vòng tải lại vô tận.
3. Giao diện chỉ **bận** thì không bị tải lại: phải hỏi mà không có trả lời mới coi là treo. Chữ đã lưu bền giữ nguyên; phần chưa lưu theo Bất biến 6 của P-B16.
4. Tự mở lại vì treo dùng **chung bộ đếm** với sập (`tai_lai_giao_dien_toi_da`).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tải lại trang, vài tệp `vi.json`, `.svelte` hỏng, mạng ổn lại sau 1 giây | app tự lên lại, đúng địa chỉ cũ |
| 2 | Tệp hỏng mãi | sau lần tải đầu, thử lại tối đa năm lần, chờ 0,5, 1, 2, 4, 8 giây; rồi hiện «Chưa mở được giao diện», «Phần đã lưu vẫn an toàn trong kho.», nút «Tải lại» và nút «Thoát Lilikan» |
| 3 | Bấm «Tải lại» ở ca 2 khi đã hết lỗi | app lên lại; bộ đếm về 0 |
| 4 | Đang chờ thử lại | quá 1 giây tính từ lần hỏng **đầu tiên** (mốc giữ qua các lần tải lại) thì có chữ «Đang mở lại giao diện…», không để trống |
| 5 | `main.ts` tải được nhưng ném lỗi trước khi dựng xong | hiện ngay màn báo của ca 2, không tự thử lại |
| 5b | **Bản dựng thật** (`pnpm build`), bỏ tệp mã chính đi rồi mở | tự thử rồi ra màn báo, như ca 2 |
| 6 | App dựng xong bình thường | xóa bộ đếm; lần hỏng sau lại có đủ năm lượt |
| 7 | `sessionStorage` không dùng được | không thử lại, hiện ngay màn báo |
| 8 | «Thoát Lilikan», Alt+F4, đóng từ thanh tác vụ khi đang ở màn báo | đóng được, theo đường dự phòng của P-B16 |
| 9 | WebView2 báo «không phản hồi»; giao diện bận 5 giây, hay 20 giây, rồi trả lời | không tải lại, không hộp, cửa sổ không nhảy lên, không cướp chỗ gõ của app khác |
| 10 | Báo «không phản hồi», quá hạn treo mà chưa một lần trả lời | hỏi thêm một lần, hạn 3 giây (máy vừa ngủ dậy thì trả lời được ở đây); vẫn im thì tự tải lại, tính một lượt; có dải «Lilikan vừa mở lại giao diện» |
| 11 | Treo khi đã hết lượt tự mở lại | hộp sự cố như khi sập lần ba |
| 12 | Sự kiện tới nhiều lần trong một đợt treo; tới khi hộp «không phản hồi» của P-B17 đang mở; khi đang đóng | một đợt một lần xử lý; không mở hộp thứ hai; không cản việc đóng |
| 13 | Treo ba lần rải trong ngày, giữa chừng dùng bình thường | như giới hạn hiện có, không đặt lại bộ đếm |
| 14 | Ca 2, ca 10 | để lại một dòng ở tệp báo lỗi: loại, không địa chỉ, không chữ |

## Phạm vi sửa

`app/index.html`, `app/src/app/main.ts`, `app/tests/` (một tệp mới); `src-tauri/src/webview2/lib.rs`, `src-tauri/src/window_recovery.rs`, `src-tauri/src/window_recovery/` và bộ thử; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/`, `src-tauri/src/diagnostics.rs`, `state.rs` (ca 14); `src-tauri/tauri.conf.json` và `main.rs` (Phần 2: chỗ dựng cửa sổ chính); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` nhóm `[cua_so]` (hai tham số ở Hợp đồng, phiếu cho phép), `danh_muc_ma.toml` (loại mẫu của ca 14, phiếu cho phép); tệp sinh; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không migration, không lệnh mới.

## Hợp đồng

- **Phần khởi động** nằm ngay trong `index.html`, trước thẻ nạp `main.ts`, không import gì: mọi tệp khác đều có thể là tệp hỏng. Vì vậy chữ của ca 2, ca 4 viết thẳng ở đây, không qua `t()`; ghi chú lý do cạnh mã.
- **Không dùng `onerror` trên thẻ `script`:** Vite gỡ thuộc tính này khi dựng bộ cài, nên chỉ chạy đúng ở bản mã nguồn. Đoạn khởi động đứng ở **đầu `<head>`**, nghe `error` của `window` ở pha bắt. Lỗi từ thẻ `script`, `link` là lỗi **nạp** (ca 1, 2). Lỗi chạy và `unhandledrejection` trước khi dựng xong là ca 5. Dựng xong thì gỡ các chỗ nghe.
- Lần nạp trễ `IncidentWindow.svelte` ở `main.ts` không ra sự kiện của thẻ: bọc `try` quanh `import()` và đưa vào đường nạp lỗi.
- Bộ đếm và mốc lần hỏng đầu ở `sessionStorage`, bọc `try`. `main.ts` xóa nó sau khi `mount` xong.
- Màn báo dùng màu nền, màu chữ viết sẵn cho Sáng và Tối theo hệ thống; nút tải lại giữ nguyên địa chỉ. Cửa sổ không có thanh tiêu đề của Windows: để vùng trên cùng kéo được (`data-tauri-drag-region`).
- **Phần treo:** `Failure` thêm `Unresponsive`, từ `COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE`. WebView2 bắn sự kiện này lặp lại vài giây một lần khi còn treo. Chỉ dùng chung **tin hỏi và tin trả lời** của `activation.rs`; không dùng phần đưa cửa sổ lên, hạn 3 giây rồi mở hộp, hay việc bỏ câu trả lời trễ. Một đợt mở ở sự kiện đầu; **trả lời lúc nào cũng khép đợt**. **Hết 30 giây mà chưa một lần trả lời** thì hỏi thêm một lượt hạn `hoi_giao_dien_toi_da` (3 giây), quá giây 33 mới tải lại. Bỏ qua sự kiện khi đang đóng (`ClosePhase::Waiting`, `Acknowledged`, `Finished`; `Acknowledged` là đang lưu để đóng, đường sập xóa mất trạng thái đó) và khi hộp của P-B17 đang mở (`activation::Phase::Dialog`).
- Tham số: `tu_nap_lai_khi_khoi_dong = 5` (lần), `giao_dien_treo_toi_da = 30000` (ms, tính từ sự kiện đầu của đợt), cả hai `thu`. `index.html` không đọc được tệp tham số: ghi số ở đó và có một ca so hai nơi.
- Ca 14: loại mẫu `ui_recovery`, mã `startup_failed` (ca 2) và `unresponsive_reload` (ca 10); màn báo gọi `cfg_diag_mark` sẵn có, lệnh này nhận thêm một kiểu «giao diện không dựng được». [P-G41](P-G41-luu-loi-de-lai-dau.md) đổi tay cầm ghi mẫu thành dạng chung: gộp trước thì dùng, chưa thì bên gộp sau nối. Theo khuôn `search_index` của [P-G26](P-G26-chi-muc-loi-de-lai-dau.md). Màn báo ở ca 2 gọi được adapter thì ghi, không được thì thôi.
- [P-F23](P-F23-cua-so-nho-co-va-cho-dung.md) (#1486) đang sửa `window_recovery.rs`, `windows.rs`, `main.rs`, `tauri.conf.json`; [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md) sẽ sửa cửa sổ Sự cố, `main.ts`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; bản cài và `pnpm tauri dev`; máy ngủ rồi thức, mạng đổi trạng thái.
- **Ngoài miền:** Vite tắt hẳn (WebView2 hiện trang lỗi của nó); tiến trình chính treo (A19 mục 3); tắt cơ chế ngừng vẽ khi cửa sổ bị che.

## Phần 2 · WebView2 không gửi bản chụp lúc sập đi đâu (câu 20, MD-179)

### Mục tiêu

Giao diện sập giữa lúc đang viết: bản chụp bộ nhớ có thể lẫn chữ của truyện. Bản chụp đó không được rời khỏi máy.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| P1 | Dựng cửa sổ chính, cửa sổ Sự cố, và cửa sổ dựng lại sau khi sập | môi trường WebView2 của **mọi** cửa sổ có `IsCustomCrashReportingEnabled = TRUE`; thư mục dữ liệu, ngôn ngữ, tham số trình duyệt y như trước phiếu này |
| P2 | WebView2 trên máy quá cũ, không nhận tùy chọn này | app vẫn mở; để lại một dòng ở tệp báo lỗi |
| P3 | Bản chụp do WebView2 để lại trong thư mục dữ liệu của nó | lúc mở app xóa bản quá hạn `giu_chan_doan` (14 ngày), như tệp chẩn đoán; đang bị giữ thì bỏ qua |

### Hợp đồng

- `IsCustomCrashReportingEnabled` là `TRUE` thì Windows không gửi dữ liệu lúc sập tới Microsoft (tài liệu Win32 `ICoreWebView2EnvironmentOptions3`). Trang «Data and privacy» của WebView2 ghi ngược thành `false`: theo tài liệu Win32, và kiểm bằng cách đọc lại thuộc tính.
- `webview2-com` có sẵn trường này; đưa vào Tauri qua `with_environment`. **Đưa môi trường sẵn thì `wry` bỏ mọi tùy chọn nó tự đặt:** thư mục dữ liệu, ngôn ngữ, tham số tắt SmartScreen và menu nổi của Edge. Vì vậy viết một hàm dựng môi trường chung, nhận thư mục dữ liệu, chép đủ các tùy chọn đó; quên thư mục thì hồ sơ WebView2 chuyển chỗ và bản chép chủ đề mất.
- Cửa sổ chính nay do Tauri tự dựng từ `tauri.conf.json` nên không có chỗ gọi: để `create: false`, dựng trong `setup`, **sau** `setup_desktop` để đã có thư mục dữ liệu và chỗ ghi mẫu, với đúng tiêu đề, viền, bóng như nay. Kiểu của `webview2-com` xuất lại từ `src-tauri/src/webview2/`, không thêm gói vào `src-tauri/Cargo.toml`. Cửa sổ Sự cố dùng thư mục **riêng** `incident-webview`, giữ nguyên.
- Việc này không tắt phần dữ liệu «bắt buộc» của WebView2. Câu ở «Dữ liệu của bạn» ([P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md)) chỉ nói điều [P-C30](P-C30-nghiem-thu-ung-vien-beta.md) đã đo.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Khởi động: ca 1 đến 8
- [x] Treo: ca 9 đến 13; ca 14
- [x] Phần 2: ca P1 đến P3
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca. Ca 1, 2 đỏ trước khi sửa: Playwright chặn vài tệp rồi `reload()`. Ca 5b chạy trên kết quả `pnpm build`. Ca 9 đến 13 bằng sự kiện giả gửi vào bộ xử lý, như bộ thử của P-B16.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1556 đã duyệt Đạt).
- [ ] Bộ thử của P-B16, P-B17, P-B21, P-B34 đạt, không đổi kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1556 đã duyệt Đạt).
- [ ] Phần 2: P1 đọc lại thuộc tính từ môi trường thật trên Windows của CI, cho cả ba lối dựng cửa sổ.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1556 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1556 đã duyệt Đạt.
- [ ] **Người kiểm:** chạy `pnpm tauri dev` trên Windows, tắt rồi bật Wi-Fi, cho máy ngủ rồi thức: app tự lên lại.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Sửa cách Vite tải lại trang.

## Bàn giao

- **Đã đọc:** 16/16. Đọc thêm: `windows/incident.rs` (cửa sổ Sự cố, ca 12); mã `wry` 0.55 và Tauri 2.11 (tùy chọn môi trường phải chép); diff #1486, #1546 (chỗ sẽ xung đột).
- **Đã xong**
  - **Khởi động** (ca 1 đến 8): đoạn đầu `<head>` của `index.html`; `main.ts` báo dựng xong, bọc lần nạp trễ của cửa sổ Sự cố.
  - **Treo** (ca 9 đến 13): `window_recovery/hang.rs`. Câu hỏi dùng chung dãy số với `activation.rs`. Trang vừa báo sẵn sàng nghe cũng tính là trả lời.
  - **Ca 14:** loại mẫu `ui_recovery`; `cfg_diag_mark` nhận thêm kiểu `startup_failed`.
  - **Phần 2:** `webview2/environment.rs` dựng môi trường; `windows/environment.rs` gắn cho cả ba lối; `crash_dumps.rs` dọn bản chụp, hỏi WebView2 nơi để (`FailureReportFolderPath`) thay vì đoán đường dẫn.
- **Ngoài Phạm vi sửa:** `Cargo.toml`, `Cargo.lock`, `webview2/Cargo.toml` thêm `windows` (đúng bản `webview2-com` đang dùng) để ép kiểu COM và đọc ngôn ngữ Windows; `licenses.json` sinh lại theo; một ca ở `src-tauri/src/tests/incident.rs`.
- **Kiểm:** kết quả ở thân PR. Phần Windows ở máy này chỉ biên dịch chéo; ca P1 chạy trên WebView2 thật ở CI Windows. Còn chờ: **Người kiểm**.
- **P1 đọc lại được tới đâu:** WebView2 không cho hỏi `IsCustomCrashReportingEnabled` từ môi trường đã dựng. Ca thử đọc lại thuộc tính trên tùy chọn đã đưa, kiểm môi trường có `Environment11` (ra cùng bản với tùy chọn), rồi so từng cửa sổ thật có dùng đúng môi trường đó.
- **Lấy `main` 31/12 (Quyết định TL 00:42, 03:48):**
  - `ui_recovery` là một loại của `SampleKind`, đi qua `SampleReporter` và `Event::Coded` của P-G41; mẫu không có khoảng thời gian. `CodedSample` mang thêm `op_id` để gửi lại `startup_failed` không thêm dòng.
  - `main.ts` giữ cả phần nhận chủ đề của P-F28 lẫn phần khởi động.
  - «Thoát Lilikan» ở cửa sổ «không phản hồi» gửi `quit`, adapter đóng cửa sổ chính theo đường thường. Ca ở `startup.spec.js` đỏ trước khi sửa; ca trên WebView2 thật nằm cuối `g42_window_paths_child`, chỉ chạy ở CI Windows.
- **Việc sau:** trang treo thật và `Reload()` sang P-G51.
- **Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** không còn. TL đã trả lời ba câu cũ: giữ `contract.version` cho P2, giữ `startup_failed` cho ca 5 và 7, giữ 3 giây chờ khi thoát.

**Đóng phiếu (TL, 31/12):** PR #1556 đã gộp vào `main` qua PR ghép #1612. Khi ghép đợt, bộ thử chỉ có trên Windows nhận thêm tham số chỗ đặt kho của P-E78.
