# P-U02 · «Sao chép báo lỗi» kể cả lần app sập, treo hay tắt đột ngột

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Người thử bản beta.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 20:08](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2008-rieng-tu.md), MD-379; [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2130.md), mục 1. TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md). TL sửa 2/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0330.md).

- **Làn** C · **Bước** Đợt 5 (trước beta) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F88](P-F88-don-sau-cac-dot-31-12.md) đã gộp #1706); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**3 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U02`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/window_recovery.rs` | dòng 270–310 | 270–310 | 101 |
| 2 | `src-tauri/src/state.rs` | dòng 440–470 | 440–470 | 66 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 1–80 | 1–80 | 282 |

## Mục tiêu

Màn trắng rồi app tự mở lại, mất câu cuối. Vào Trợ giúp, bấm «Sao chép báo lỗi»: chữ chép ra có dòng «30/12 21:40 · giao diện không phản hồi, đã mở lại». Nay app đáp «Máy chưa ghi lỗi nào gần đây», trong khi đây là lối báo lỗi duy nhất của bản beta.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Giao diện treo, app tự mở lại | một dòng như ở Mục tiêu |
| 2 | Giao diện sập lần đầu, lần hai trong một lượt chạy | mỗi lần một dòng «giao diện sập, đã mở lại»; nay chỉ lần thứ ba mới ghi |
| 2b | Loại `ui_recovery` còn hai mã khác: trang không dựng được; WebView2 không nhận tùy chọn giữ bản chụp (`contract.version`), ghi mỗi lần mở app | mã đầu có dòng riêng «giao diện không dựng được»; mã sau không phải lỗi, không ra dòng nào và không làm mất câu ở ca 5 |
| 3 | Cả app tắt đột ngột: lượt chạy trước không có kết cục, lần mở sau ghi `unknown` | «lượt mở lúc 08:10: app đóng không bình thường, chưa rõ vì sao»; mất điện cũng ra dòng này. Bảng chỉ có giờ **bắt đầu** lượt chạy: không ghi như giờ sập |
| 3b | Tắt máy, khởi động lại Windows, hay cập nhật app khi Lilikan đang mở | không có dòng nào. Nay app chỉ ghi «đóng êm» khi tự đi hết đường thoát, nên ai quen tắt máy luôn sẽ thấy mỗi tối một dòng |
| 4 | Kết cục `crash`, `forced_close` | có dòng riêng |
| 5 | 14 ngày không có gì trong các loại trên | câu ở màn khớp chữ được chép: «Chưa có lần lưu, sao lưu, phục hồi nào lỗi, và app chưa lần nào sập, trong 14 ngày qua.» |
| 6 | Nhiều lỗi cùng loại | theo cách gom của P-F88 |
| 7 | Chữ được chép | không có chữ của truyện, tên, đường dẫn |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/diagnostics/` và bộ thử; `src-tauri/src/window_recovery.rs`, `window_recovery/`, `state.rs`, `diagnostics.rs` và bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml` (mã kết quả của lần sập, phiếu cho phép); chỗ P-F88 dựng nút ở `app/src/lib/features/settings-general/`, `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Ca 3b:** Windows báo sắp tắt thì ghi ngay một dấu ra đĩa. Không kịp làm thì câu ở ca 3 đổi thành «app không đóng theo cách thường (có thể do tắt máy)», và ghi vào Bàn giao.
- Ghi dòng của lần sập không được làm chậm hay chặn việc mở lại giao diện.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Windows, WebView2.
- **Ngoài miền:** tự gửi báo lỗi; gói chẩn đoán (Đợt 6).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] **Người kiểm:** trên bản cài Windows, làm sập tiến trình giao diện rồi chép báo lỗi; tắt máy khi app đang mở rồi chép lại.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thời hạn giữ 14 ngày.

## Bàn giao

Ba phiên: làm, sửa vòng 1, sửa vòng 2. Đã đọc 3/3.

**Đã làm → bộ thử** (adapter: `tests/failure_report.rs`)

- **1, 2:** mỗi lần treo hay sập giữ một dấu trong `WebviewRecovery`, lượt mở lại kế tiếp lấy ra và ghi **sau** khi đã gọi mở lại. Mã mới `crash_reload` ở `ui_recovery_result`. Tác giả tự bấm «Mở lại giao diện» ở hộp «không phản hồi» cũng có dòng (TL trả lời câu 1). Dựng cửa sổ thay không được thì không tính là lần sập nữa.
- **2b, 5, 7:** chỉ ba mã của `ui_recovery_result` ra dòng; `contract.version` và mã lạ thì không. Câu trên màn lấy đúng câu được chép. `ui_recovery_lines_skip_the_crash_report_option`, `help`, `settings-general`.
- **3, 4:** `cfg_diag_report_get` trả thêm `runs`: kết cục và giờ bắt đầu, trừ đóng êm, lượt đang chạy và kết cục lạ. `abnormal_runs_*`.
- **3b:** cửa sổ chính nghe tin Windows sắp tắt và ghi `clean` ngay, trước khi đóng kho, chờ tối đa `cho_ghi_ket_cuc_toi_da`. Trang mất trong lúc Windows đang tắt không ra dòng «giao diện sập». Lượt tắt bị app khác hủy thì không ghi. Bộ cài của mình không tắt app mà chờ tác giả đóng (`installer.rs`).
- **6:** P-F88 không gom thêm: mỗi đợt một dòng, cũ trước; cùng mili giây thì theo thứ tự ghi. `failure_lines_of_one_millisecond_keep_their_order`.

**Sửa vòng 1:** hai ca chập chờn đã hết: ca sập thiếu thứ tự khi đọc (535/970 lần đỏ, nay 0/1.545), ca treo đóng bộ ghi quá sớm (nay 0/195). Bốn ca thêm hay mở rộng (hộp «không phản hồi», trang mất khi tắt máy, thứ tự, kết cục lạ) đều đỏ trước khi sửa.

**Sửa vòng 2 (B3, chỉ bộ thử):** `windows_shutting_down_is_recorded_before_the_vault_closes` đọc tệp trước khi bộ ghi kịp tạo dòng của lượt chạy, nên đỏ trên đĩa chậm. Nay ca chờ một dòng xuống đĩa rồi mới báo tắt máy. Làm chậm mỗi lần ghi bền 40 và 80 ms: trước khi sửa đỏ 4/4 ở cả hai mức; nay 0/15 ở từng mức 0, 40, 80, 200 ms. Bảy ca còn lại của tệp: 0 đỏ ở 40 và 200 ms, mỗi ca 4 lần một mức.

**Ngoài Phạm vi sửa:** `lenh_nen_v0.toml` (mô tả lệnh), `App.svelte`, `VaultHelp.svelte`, `sample-commands.ts` (kiểu trả về đổi), `no-hinh/P-U02.md`.

**Chưa kiểm được ở đây:** Windows thật. Việc NWG nhận đúng tin tắt máy do ô Người kiểm xem.

**Câu hỏi cho TL:** không còn; TL đã trả lời cả hai câu trên PR.

**Tiêu hao:** ba phiên; không đo được % hạn mức. Hình: `no-hinh/P-U02.md`.
