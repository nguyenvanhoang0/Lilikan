# P-F28 · Hộp hỏi khi chưa lưu, màn sự cố và màn lỗi mở kho: nút đúng, nói đúng, đưa đúng chỗ

- **Tạo lúc** 2026-12-30 01:55 (UTC+07:00)
- **Ảnh hưởng đến** đóng app khi lưu lỗi, mở lại sau sự cố, mở kho lỗi.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 1:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0110-su-co.md), HD-85 đến HD-91. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 1, 8, 9. TL sửa 30/12 theo mô phỏng [#1317](https://github.com/nguyenvanhoang0/Lilikan/pull/1317). TL sửa 30/12 theo [đối chiếu mục đích 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1317 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) đã gộp #1248); **Mở khóa** [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md)

## Mục lục đọc

**16 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F28`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 1935–1983 | 1935–1983 | 88 |
| 2 | `app/src/app/App.svelte` | dòng 1017–1062 | 1017–1062 | 205 |
| 3 | `app/src/app/App.svelte` | dòng 1643–1707 | 1643–1707 | 140 |
| 4 | `src-tauri/src/window_recovery/windows/incident.rs` | dòng 270–292 | 270–292 | 55 |
| 5 | `src-tauri/src/window_recovery/incident_window.rs` | dòng 40–80 | 40–80 | 128 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/storage.rs` | dòng 20–45 | 20–45 | 85 |
| 7 | `src-tauri/capabilities/default.json` | dòng 1–15 | 1–15 | 48 |
| 8 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 60–155 | 60–155 | 1.410 |
| 9 | `app/src/app/App.svelte` | dòng 1585–1601 | 1585–1601 | 38 |
| 10 | `app/src/lib/ui/overlay/modal.ts` | dòng 9–18 | 9–18 | 32 |
| 11 | `app/src/app/StudioPage.svelte` | dòng 1581–1592 | 1581–1592 | 29 |
| 12 | `app/src/app/App.svelte` | dòng 1094–1112 | 1094–1112 | 116 |
| 13 | `src-tauri/src/window_recovery/windows.rs` | dòng 161–202 | 161–202 | 138 |
| 14 | `src-tauri/src/window_recovery/windows.rs` | dòng 32–51 | 32–51 | 56 |
| 15 | `app/src/app/main.ts` | dòng 33–56 | 33–56 | 145 |
| 16 | `src-tauri/src/state.rs` | dòng 153–169 | 153–169 | 78 |

## Mục tiêu

Ổ đĩa đầy, tác giả bấm Đóng: hộp nói ổ đã đầy, «Tiếp tục viết» là nút chính và đang có focus, «Đóng và bỏ phần chưa lưu» màu cảnh báo. Nay hai nút giống nhau, focus đứng ở × mang tên «Đóng».

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Hộp đóng khi lưu lỗi: không có nút chính, nút bỏ chữ ở chỗ của nút chính, focus ở × | như Mục tiêu (A19 hình 2e); thân nêu lý do theo mã lỗi; Enter là tiếp tục viết. Thứ tự nút: «Đóng và bỏ phần chưa lưu», «Sao chép phần đang viết» ([P-E93](P-E93-tu-thu-lai-khi-luu-loi.md)), «Tiếp tục viết» |
| 2 | Hộp hỏi chung của P-E60 dùng cùng bộ chữ | cùng cách xếp nút và focus |
| 3 | WebView2 sập khi đang ở hồ sơ Wiki, Timeline, Lưu trữ, Cài đặt: mở lại không báo gì; ở Thư viện, trang Truyện, Quyển, Tìm kiếm thì bị đưa sang Soạn thảo | khi trang **tự tải lại**: mọi trang giữ nguyên chỗ, kể cả Thư viện, chỉ Soạn thảo và địa chỉ trống mới đi theo điểm Viết tiếp; có dải «Lilikan vừa mở lại giao diện» ở đầu vùng trang, dùng chung cho mọi trang trong vỏ; Soạn thảo giữ chỗ riêng |
| 4 | «Mở thư mục nhật ký» mở gốc thư mục dữ liệu, nơi có bản làm việc của mọi kho | nhãn đổi thành «Mở thư mục báo lỗi», vì «nhật ký» trong app là giờ viết (MD-184); mở đúng thư mục con chỉ chứa phần chẩn đoán, chưa có thì tạo |
| 5 | Câu 2c bảo «gửi gói chẩn đoán», app chưa có chỗ tạo | bỏ vế đó tới khi có |
| 6 | Kho hỏng, thiếu quyền, do bản mới hơn tạo: màn trơn, không nói kho nào, «Mở kho» mở lại đúng kho vừa lỗi | là trạng thái thứ tư của `VaultGate`: thanh thu gọn, dấu, đường dẫn kho, câu theo mã lỗi, «Thử lại» và «Mở kho khác…»; `vault.format_newer` thì nút chính là «Mở kho khác…»; chừa chỗ cho liên kết «Phục hồi từ bản sao lưu…» của [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md); focus ở nút chính |
| 7 | Cửa sổ Sự cố luôn theo Sáng hay Tối của Windows | theo chủ đề tác giả đã chọn; đọc không được thì như nay |
| 8 | Cửa sổ Sự cố không kéo được | kéo bằng dải; quyền chỉ gồm kéo, chỉ cho `incident-*` |
| 9 | Màn Chưa mở kho: khung lỗi và liên kết cách hàng nút 2 px; dấu «!» mất vòng ở Tương phản cao | cách 16 px, liên kết cùng cỡ chữ, dấu có viền |

## Phạm vi sửa

`app/src/app/` (`StudioPage`, `App`, `VaultGate`, `IncidentBanner`, `IncidentWindow`, `main.ts`), `src-tauri/src/state.rs`, `main.rs`, `src-tauri/src/tests/`, dòng B05-Q1 ở tài liệu 06/12, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `src-tauri/src/window_recovery/`, `src-tauri/capabilities/`; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/storage.rs` và chỗ gọi (chỉ dời tệp vào thư mục con `diagnostics/`, phiếu cho phép).

## Hợp đồng

- Chưa có bản phát hành nên không cần dời tệp chẩn đoán cũ: tệp cũ để yên, tạo tệp mới ở thư mục con.
- Hàng 3: cả tiến trình WebView2 sập thì adapter dựng cửa sổ mới không kèm địa chỉ cũ: giữ như nay, theo điểm Viết tiếp, có dải. Ở trang không phải Soạn thảo, dải thêm câu «Phần chưa lưu trước đó có thể không còn.»
- Hàng 1: tiêu đề hộp của Soạn thảo theo A19, «Chưa lưu được phần đang viết»; hộp chung giữ câu nay. Focus về nút chính cả khi bấm đóng lần nữa. Màu cảnh báo tô tại chỗ bằng `.danger`, không thêm kiểu cho `Button`. Phiếu này gộp trước P-E93 thì hộp có hai nút, P-E93 chèn nút giữa.
- Hàng 6: tiêu đề «Chưa mở được kho», dưới là đường dẫn (`vault_last_get`; đọc lỗi thì chỉ thiếu đường dẫn) và câu theo mã lỗi.
- Hàng 7: adapter đọc `ui.theme` của kho đang mở lúc dựng cửa sổ; chưa mở kho hoặc phiên đang bị giữ thì như nay, không chờ. Màu nền trước khi trang tải lấy đúng `--color-bg` của năm chủ đề, kèm một ca so hai bên.
- Chủ đề gửi qua địa chỉ cửa sổ Sự cố, cạnh `incident=` và `count=`; chỉ nhận mã có trong danh sách. Giữ hồ sơ WebView riêng.
- Hộp chỉ hỏi ở lần đóng thứ hai: giữ như P-B10.
- Hộp chung của P-E60 vẫn hai nút. [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) sửa cùng hộp đóng: bên gộp sau lấy `main`.
- [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) (#1283), [P-E90](P-E90-noi-lai-thu-muc-kho.md) cũng sửa màn Chưa mở kho: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Tương phản cao.
- **Ngoài miền:** tạo gói chẩn đoán (Kế hoạch đợt 6); khôi phục chữ chưa lưu sau khi sập.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín hàng đạt; hàng 1, 3, 4, 6, 7 có ca đỏ trước khi sửa.
- [x] Được đổi kỳ vọng ở `vault-gate.spec.js`, `page-scroll.spec.js`, `window-frame.spec.js` (tên nút «Mở kho», tiêu đề, vị trí nút), `incident.spec.js` (các ca từ Thư viện chờ Soạn thảo), `writing-flow.spec.js` (tên hộp). Kể tên ở Bàn giao.
- [ ] **Người kiểm:** trên Windows, cửa sổ Sự cố kéo được, đúng chủ đề; «Mở thư mục báo lỗi» mở đúng chỗ.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (Tại máy đã đạt, trừ ba ca chỉ đỏ khi chạy bằng root, xem thân PR; CI chờ sau khi đẩy.)
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1535 đã duyệt Đạt.

## Không làm

Đổi luật phục hồi của P-B16, P-B17.

## Bàn giao

PR #1535. Đã đọc 16/16. Đọc thêm: `state.rs`, `configuration/local.rs`, `ErrorState.svelte`, `drag.js` của Tauri 2.11.

- **Hàng 1, 2:** nút cảnh báo, sao chép, nút chính; Enter là ở lại. Bấm đóng lần nữa khi focus đã ra khỏi hộp thì về nút chính; focus còn trong hộp thì giữ nguyên (P-B13).
- **Hàng 3:** có địa chỉ và không phải Soạn thảo thì ở lại, không đọc điểm Viết tiếp.
- **Hàng 4, 5:** `diagnostics.sqlite3` nay ở `diagnostics/`; mở thư mục thì tạo nếu chưa có. Tệp cũ ở gốc để yên, nên lần mở đầu sau khi cập nhật không biết kết cục của lần chạy trước.
- **Hàng 6, 9:** trạng thái `failed` của `VaultGate`. «Thử lại» gửi lại đúng yêu cầu cũ, cả khi không đọc được đường dẫn. P-G11 đặt liên kết dưới hàng nút bằng lớp `.below`.
- **Hàng 7, 8:** mã chủ đề qua `theme=`, `sys` và mã lạ thì như trước. Quyền ở `capabilities/incident.json`.
- **Bộ thử:** 21 ca `P-F28` ở Playwright, 6 ca `f28_` ở Rust; bảng hàng → ca ở thân PR.
- **Ca cũ đổi kỳ vọng:** các tệp phiếu cho phép: `vault-gate`, `page-scroll`, `window-frame`, `incident`, `writing-flow`. Ngoài danh sách, vì tìm hộp Soạn thảo theo tiêu đề cũ hoặc thứ tự nút cũ: `save-retry.spec.js` (case 9), `pending-saves.spec.js` (case 10).
- **Chỗ lệch bản sao:** ba nút không vừa một hàng ở hộp 420 px. Màn «Chưa mở được kho» chưa có trên A19, dựng theo khung 4b, 4c. Khung tạm, bản sao A19 `1798614438-7b78`; nợ hình ở `docs/phat-trien/no-hinh/P-F28.md`.
- **Sửa sau duyệt vòng 1:** «Đã hiểu» bằng phím trả focus về trang; màn lỗi mở kho nêu thư mục vừa chọn; ổ đầy có câu ngắn riêng trong hộp đóng; trang ở lại không còn đọc điểm Viết tiếp.
- **Đã lấy `main`** có đợt #1500, #1543; giữ cả luật của P-F18 (địa chỉ có tab của trang Truyện) ở `staysPut`.
- **Người kiểm:** chưa làm.

**Câu hỏi cho TL**

1. App lưu xong trong lúc hộp còn mở thì tiêu đề «Chưa lưu được…» thành sai, nên hộp đổi sang «Đã lưu xong phần đang viết». Giữ câu này không?
2. Mã Rust đọc `tokens.css` thì `tools/ci_scope.sh` phải liệt kê tệp đó, mà phiên làm không được sửa `tools/`. Nên «ca so hai bên» của hàng 7 thành hai ca ghi cố định cùng năm màu.

**Đóng phiếu (TL, 30/12):** PR #1535 đã gộp vào `main` qua PR ghép #1589. Không còn mục nào; hàng 8f, 8g, 8h của P-F77 đã làm ở đây. Người kiểm trên Windows còn trống.
