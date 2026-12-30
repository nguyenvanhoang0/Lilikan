# P-F28 · Hộp hỏi khi chưa lưu, màn sự cố và màn lỗi mở kho: nút đúng, nói đúng, đưa đúng chỗ

- **Tạo lúc** 2026-12-30 01:55 (UTC+07:00)
- **Ảnh hưởng đến** đóng app khi lưu lỗi, mở lại sau sự cố, mở kho lỗi.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 1:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0110-su-co.md), HD-85 đến HD-91. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 1, 8, 9. TL sửa 30/12 theo mô phỏng [#1317](https://github.com/nguyenvanhoang0/Lilikan/pull/1317). TL sửa 30/12 theo [đối chiếu mục đích 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1317 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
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

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chín hàng đạt; hàng 1, 3, 4, 6, 7 có ca đỏ trước khi sửa.
- [ ] Được đổi kỳ vọng ở `vault-gate.spec.js`, `page-scroll.spec.js`, `window-frame.spec.js` (tên nút «Mở kho», tiêu đề, vị trí nút), `incident.spec.js` (các ca từ Thư viện chờ Soạn thảo), `writing-flow.spec.js` (tên hộp). Kể tên ở Bàn giao.
- [ ] **Người kiểm:** trên Windows, cửa sổ Sự cố kéo được, đúng chủ đề; «Mở thư mục báo lỗi» mở đúng chỗ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật phục hồi của P-B16, P-B17.

## Bàn giao

Điền trước khi mở PR.
