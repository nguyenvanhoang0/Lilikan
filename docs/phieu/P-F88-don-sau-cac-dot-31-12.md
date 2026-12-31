# P-F88 · Dọn sau các đợt gộp 31/12: phục hồi gặp gói hỏng thì chọn được gói khác, lần đầu mở app không để lại thư mục trống, các ca thử còn thiếu

- **Tạo lúc** 2026-12-31 11:50 (UTC+07:00)
- **Ảnh hưởng đến** màn Chưa mở kho, Cài đặt › Dữ liệu, Soạn thảo, Wiki, bộ thử.
- **Bản sửa của** Không có. [đối chiếu giao diện 31/12 11:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1115-su-co.md), HD-339; các mục Nên sửa ở lượt duyệt #1521 (P-F63), #1577 (P-E78), #1581 (P-F16), #1275 (P-B89). TL sửa 31/12: thêm các mục từ [đối chiếu mục đích 31/12 12:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1210-cai-dat.md), MD-268, từ [kiểm định mã nguồn 31/12 11:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1148.md), mục 3, và lượt duyệt #1571 (P-E28), #1586 (P-F07), #1545 (P-G43). TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 17:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1711-hoc-cach-dung.md), MD-284, MD-288. TL sửa 31/12 theo [kiểm định mã nguồn 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1748.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1811-rieng-tu.md), MD-289. TL sửa 31/12 theo mô phỏng [#1657](https://github.com/nguyenvanhoang0/Lilikan/pull/1657). TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 19:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1917-bat-dau-viet.md), MD-292, MD-293. TL sửa 31/12 theo mô phỏng [#1672](https://github.com/nguyenvanhoang0/Lilikan/pull/1672). TL sửa 31/12 theo [đối chiếu mục đích 31/12 20:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2016-viet-hang-ngay.md), MD-297. TL sửa 31/12 theo [đối chiếu mục đích 31/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2121-giu-ban-thao.md), MD-299.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1672 đã duyệt 31/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-F63](P-F63-soan-thao-sat-mep-bot-tang.md) đã gộp #1521) ([P-E78](P-E78-lan-dau-mo-app-viet-ngay.md) đã gộp #1577) ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) đã gộp #1545) ([P-E28](P-E28-noi-man-nhap-goi.md) đã gộp #1571) ([P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md) đã gộp #1586); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F88`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings/backup-text.ts` | dòng 180–229 | 180–229 | 158 |
| 2 | `app/src/lib/features/settings/VaultRestore.svelte` | dòng 1–221 | 1–221 | 725 |
| 3 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 1–120 | 1–120 | 432 |
| 4 | `src-tauri/src/vault/first_run.rs` | dòng 105–132 | 105–132 | 89 |
| 5 | `src-tauri/src/tests/first_run.rs` | dòng 160–176 | 160–176 | 52 |
| 6 | `src-tauri/src/vault/restore.rs` | dòng 60–100 | 60–100 | 163 |
| 7 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 55–82 | 55–82 | 95 |
| 8 | `.github/workflows/kiem.yml` | dòng 180–200 | 180–200 | 109 |
| 9 | `.github/workflows/kiem.yml` | dòng 255–288 | 255–288 | 130 |
| 10 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 60–130 | 60–130 | 339 |
| 11 | `app/src/app/VaultQuestion.svelte` | dòng 60–110 | 60–110 | 120 |

## Mục tiêu

Phục hồi từ một thư mục có ba gói, gói mới nhất hỏng: bấm «Chọn bản khác…», gói hỏng ghi «không đọc được», gói kế được chọn sẵn, bấm Phục hồi là xong. Nay nút «Chọn tệp khác…» mở lại đúng danh sách cũ và vẫn chọn sẵn gói vừa hỏng.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Phục hồi lỗi `io.unreadable`: «Không đọc được tệp này», nút đưa lại gói vừa hỏng (HD-339) | «Không đọc được bản sao lưu này.»; còn gói khác thì «Chọn bản khác…», gói hỏng có nhãn và không chọn sẵn; hết gói thì «Chọn thư mục khác…» mở hộp chọn thư mục **chứa bản sao lưu** rồi đọc danh sách mới. Đây là việc riêng, không dùng lại `chooseFolder` (nơi đặt kho mới). Cả ở Cài đặt › Dữ liệu. Nhập gói giữ câu cũ |
| 1b | Ba bản ở thư mục đều hỏng, chọn USB khác có bản tốt | danh sách là của USB; nơi đặt kho mới không đổi |
| 2 | Lần đầu mở app: tạo được `Documents\Lilikan` nhưng ghi thử lỗi thì để lại thư mục trống | xóa thư mục đó nếu chính lượt này tạo ra và còn trống |
| 3 | Ca `synced_documents_fall_back_to_the_profile` tạo sẵn thư mục nên không giữ được lỗi trên Windows | chạy thêm một lượt không tạo sẵn |
| 4 | Đang ở kho mang dấu bản sao của P-G43 mà vẫn nhắc «nơi lưu cùng ổ» (ca 11b của P-E78 chưa có) | không nhắc |
| 4b | Đặt kho mới, hay phục hồi, vào chỗ nằm **trong** hoặc **bao ngoài** thư mục của một kho có trong sổ: nay vẫn nhận (câu của #1545); ở ca 7 của P-G43, chọn ngay thư mục kho đang viết làm thư mục cha thì hai kho lồng nhau | một phép kiểm chung cho tạo kho và phục hồi: trùng, nằm trong, bao ngoài thì `folder_in_use`, «Chọn thư mục khác…». Thư mục chép từ máy cũ, không có trong sổ, thì vẫn nhận |
| 4c | Đổi nơi sao lưu sang ổ E: ổ mới trống tới lần rời trang viết sau, app không nói gì (MD-268) | nơi mới chưa có gói Toàn Thư viện thì chạy ngay lượt «Sao lưu ngay» của Toàn Thư viện, có thẻ việc nền; dưới đường dẫn ghi «Các bản trước vẫn ở D:\Viết\Kho Lilikan.»; mục Kho không ghi bản sao lưu nằm ở nơi mới khi ở đó chưa có gì |
| 4d | Như ca 4c mà ổ mới đầy, hoặc bị rút giữa lượt | báo lỗi ở thẻ việc; dòng về các bản cũ vẫn còn |
| 4e | Hoàn tác ở Timeline không có hạn chờ (`LiveTimeline.svelte`, duyệt #1557) | bọc trong `answered()`; quá hạn thì thông báo nói rõ, bấm lại được |
| 5 | Máy chưa có kho nào: phục hồi xong, chọn «Mở kho mới», đóng app, mở lại | mở đúng kho vừa phục hồi; có ca đi hết đường này ở `first-run.spec.js`. Phục hồi cạnh kho đang viết thì theo ca 8c của P-G43 |
| 6 | Xuất từ khung phụ; tab đang chứa một màn; tiêu đề cửa sổ với tên 191 ký tự: chạy đúng mà chưa có ca | mỗi điều một ca ở `studio-flush.spec.js` |
| 10 | Nhóm ca `package_jobs` trên Windows hết hạn 15 giây khi máy CI chậm; «reports content only after the IME commits» ở `editor.spec.js` đỏ lẻ | chờ theo tiến độ của lượt, hạn tổng 60 giây; ca kia chờ tới khi chữ đã chốt rồi mới đọc. Chạy 20 lượt không đỏ |
| 12 | Dán liên kết từ Word: chữ mang thêm gạch chân mà tác giả không đặt, còn lại cả sau «Gỡ liên kết» | bỏ gạch chân chỉ do kiểu của liên kết; ca dán có khối `<style>` của Word |
| 13 | Ca 4, 11 của `editor-marks.spec.js` vẫn xanh khi bỏ phần chặn mở liên kết | chờ 700 ms rồi mới kiểm không có trang mới |
| 14 | Câu báo nội dung lạ ở bài viết Wiki nói «Chương này…» | bài Wiki ghi «Bài này được viết bằng bản Lilikan mới hơn», khóa dịch riêng; Chương giữ câu cũ |
| 15 | Gõ `lilikan.vn` vào hộp Liên kết thì báo chưa dùng được | có dấu chấm, không khoảng trắng, không có `…:` ở đầu thì tự thêm `https://`, hiện địa chỉ đã thêm; `javascript:`, `file:` vẫn từ chối |
| 15b | Hộp giấy phép ở Trợ giúp: 362 mục, thấy 8 hàng một lúc, không có ô lọc (HD-351) | ô lọc theo tên phía trên danh sách, bỏ cột trống đầu hàng. P-F70 (#1588) đang sửa hộp này: bên gộp sau lấy `main` |
| 16 | Khung phụ có nội dung lạ, bấm Sao chép | chép được phần đọc được hoặc báo rõ, không báo lỗi chung |
| 17 | CI còn job `do-ngan-xep-tauri`, bước «Bật mốc đo… P-B52» và `desktop_diagnostics.ps1` không còn đường chạy | gỡ cả ba |
| 18 | Trong Soạn thảo, đi bằng Tab tới nút chỉ có hình (quay lại, Tab mới, Bố cục, ⋯, thanh định dạng, hai nút cuối thanh trạng thái) thì không thấy tên (MD-288) | dùng lại nhãn nổi của [P-F22](P-F22-thanh-dieu-huong-ro-dang-o-dau.md): hiện khi rê chuột và khi nhận focus. P-F22 chưa gộp thì bên gộp sau nối |
| 19 | «Thư viện chức năng» của P-F70 thiếu chế độ Tập trung | thêm một dòng khi [P-E87](P-E87-che-do-tap-trung.md) và P-F70 đều đã gộp |
| 20 | Trợ giúp › «Báo lỗi» chỉ chép được số phiên bản; dấu các lần lưu, sao lưu, phục hồi lỗi nằm trong máy mà không có lối lấy (MD-289) | nút «Sao chép báo lỗi»: số phiên bản và các dòng lỗi trong 14 ngày, viết thành chữ («30/12 21:40 · chưa lưu được 40 giây rồi hết · db.disk_full»). Không có tên hay chữ của truyện, không đường dẫn. Chưa có lỗi nào thì nút chép số phiên bản và nói vậy |
| 20b | Bấm khi kho chưa mở được, ngay sau lượt phục hồi lỗi | chép được: `diagnostics.sqlite3` nằm ngoài kho |
| 21 | «Đã có truyện ở máy khác?» chỉ có Mở kho và Phục hồi; người mang gói **một Truyện** được bảo «Tạo kho mới», và kho đó nằm ngay trên USB (MD-292) | menu có thêm «Nhập gói của một Truyện…». Đang có kho mở mà thư mục chỉ có gói Truyện: «Đây là gói của từng Truyện. Dùng Nhập gói để đưa vào kho đang mở.», nút chính «Nhập gói…»; «Tạo kho mới» chỉ còn ở màn Chưa mở kho |
| 22 | Kho chưa có Truyện, «+ Timeline», gõ tên ngay: chữ mất, dấu cách bật «Thuộc Truyện» (MD-293) | con trỏ vào ô Tên; chỗ khác thì chờ màn vẽ xong rồi mới tìm nút đang chọn. Một ca: mở lần đầu, gõ tên có dấu cách, Enter |
| 23 | Ctrl+P mở hồ sơ, hộp «Không đủ chỗ để mở thêm khung»: bấm **chuột** vào một nút rồi gõ tiếp thì chữ mất, dù khung viết sáng viền (MD-297) | đóng hộp mà focus về vùng viết thì đặt lại vùng chọn của trình soạn, ở `ui/overlay/modal.ts` để mọi hộp cùng được; một ca bấm chuột cả ba nút rồi gõ ngay |
| 24 | Phục hồi thành kho bản sao, viết tiếp 1.500 tiếng ở đó, hôm sau app mở kho chính mà không nói (MD-299) | kho bản sao vừa lưu chữ mới thì dải đổi thành «Bạn đang viết trong bản sao. Lần sau mở app sẽ vào «Kho Lilikan».», hai nút ngang nhau «Dùng kho này làm kho chính», «Về kho đang viết» |
| 24b | Mở app vào kho chính sau ca 24 | Thư viện có một dòng «Tối qua bạn viết ở kho «Kho phục hồi…»» kèm «Mở kho đó», ẩn được; không có chữ mới ở bản sao thì không hiện |

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/timeline/` (hàng 4e), `app/src/lib/features/settings-general/` (hàng 15b, 20), `app/src/lib/features/tool-rail/`, `app/src/lib/features/resume/` (hàng 18), `app/src/lib/features/wiki-edit/` (hàng 14, một dấu loại bài truyền cho trình soạn), `app/src/lib/features/library/` (hàng 21), `app/src/lib/features/scene-forms/` và `app/src/lib/ui/overlay/` (hàng 22), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `src-tauri/src/vault/`, `src-tauri/src/backup/`, `src-tauri/src/tests/`; `app/src/lib/editor/`, `app/src/lib/features/transfer/`, `app/src/app/` (hàng 4, 16, 21); `.github/workflows/kiem.yml` và tệp lệnh kèm theo (ca 17, phiếu cho phép); `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` (dòng 42, 43: máy chưa từng mở kho nay ra sao, phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Hàng 20: `crates/lilikan-core/src/foundation/n6_framework/diagnostics/` (một hàm chỉ đọc), `src-tauri/src/diagnostics.rs`, `main.rs`, `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh, phiếu cho phép), tệp sinh. Không sửa chỗ nào khác ở lõi.

## Hợp đồng

- Ca 1: B4 dòng 267 viết chung cho nhập gói và phục hồi: ghi Chỗ lệch, chờ sửa thiết kế.
- Hai hằng ở `sample-commands.ts` do P-E78 thêm đang chen giữa chú thích `ten_toi_da` và `TITLE_LIMIT`: dời lên trên.
- `fitsComparison` của P-F63 đã bỏ ở đợt gộp, chỉ còn `planComparison` của [P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md).
- Ca 10 không nới hạn của mã app, chỉ của bộ thử.
- Khung bản cũ có lệnh Xuất mà ra bản chính: [P-G52](P-G52-xuat-dung-ban-dang-hien.md) sửa đúng gốc, phiếu này không thêm câu báo.
- **Hàng 20:** một lệnh chỉ đọc `cfg_diag_report_get`, chạy được cả khi kho chưa mở, đọc các dòng lỗi mà P-G41 ghi ở `diagnostics.sqlite3`. Mục «Báo lỗi» do [P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md) (#1588) dựng: chưa gộp thì để bên gộp sau nối. Hàng 11 cũ chuyển sang [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) ca 7b.
- Hàng 21: phần «Chọn thư mục gói…» nhận cả thư mục nơi lưu làm ở [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) ca 14; chưa gộp thì bên gộp sau nối.
- Hàng 24: không đổi luật ca 8c của P-G43, không hỏi lúc đang gõ. Sổ kho thêm một dấu giờ viết sau cùng của từng kho.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca: xong hàng 1, 1b, 2, 3, 4, 4b, 4c, 4d, 4e, 5, 6, 10, 12, 13, 14, 15, 15b, 16, 18, 19, 20, 20b, 22, 23
- [ ] Phần chính: còn 17, 21, 24, 24b
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử ca 1 trên Windows với một gói bị sửa hỏng.

## Không làm

Đổi nhịp, số bản giữ hay định dạng sao lưu.

## Bàn giao

Phiên 1, 2 và 3 đều dừng ở mốc 150k token. Đã đọc 11/11. Đọc thêm: báo cáo mô phỏng #1672, `VaultGate.svelte`, `job-run.svelte.ts`, `known.rs`, `foreign-content.ts` (chỗ sửa trực tiếp).

**Đã làm → bộ thử**

- **1, 1b:** `restoreError()` tách khỏi `backupError()`; bản hỏng có nhãn, bản kế chọn sẵn, giữ nơi đặt kho mới. Hết bản thì đi lại lối «Phục hồi từ bản sao lưu…» của P-E71 (có hộp hỏi). `vault-gate.spec.js`, `backup-settings.spec.js`.
- **2, 3:** `tests/first_run.rs`. Ca 2 chỉ chạy trên Linux (đường dẫn sát 4.096 byte), Windows chưa có ca. Ca 3 xanh sẵn trên mã cũ ở Linux.
- **4b:** `Registry::check_free` dùng cho tạo kho và phục hồi; `side_vault.rs`, `vault-gate.spec.js`.
- **4, 4e, 14, 16:** `first-run`, `live-timeline`, `wiki-edit`, `studio-flush`.
- **6:** ba ca hồi quy, mã cũ đã đúng.
- **12, 15:** `link-paste.ts`, `completeAddress()`; `editor-marks.spec.js`. Thẻ `<u>` trong liên kết là gạch chân tác giả đặt nên giữ. Địa chỉ có `@` thì không tự thêm `https://`.
- **13:** thêm chờ 700 ms.
- **20, 20b:** lệnh `cfg_diag_report_get`; nút «Sao chép báo lỗi» ở mục «Báo lỗi», cả khi kho chưa mở. Không đọc được sổ lỗi thì vẫn chép số phiên bản và nói rõ. `help`, `vault-gate`, `settings-general`.
- **15b, 19 (phiên 3):** ô lọc theo tên ở danh sách giấy phép; dòng «Tập trung» ở Thư viện chức năng. `live-settings`, `help`, `feature-library.test.js`.
- **18 (phiên 3):** `ui/overlay/icon-tip.svelte.ts`, `IconTipLayer.svelte` (vỏ gắn một lần), thay `title` của `MenuButton`, nút quay lại, thanh định dạng, nút của khung và của cột công cụ. `icon-tip.spec.js` đi Tab qua mọi nút chỉ có hình. Bút chì sát tên bài không làm.
- **4c, 4d (phiên 2):** đổi sang nơi chưa có gói Toàn Thư viện thì chạy ngay một lượt (đang có lượt khác thì chờ lượt đó xong); dòng «Các bản trước vẫn ở…» giữ tới khi rời app hoặc về lại nơi cũ. `backup-settings.spec.js`.
- **5:** hồi quy, mã cũ đã đúng: `side_vault.rs` (mở lại vào kho vừa phục hồi), `first-run.spec.js` (đi hết đường trên màn).
- **10:** hạn tổng 60 giây (`package_jobs::WAIT`), chờ có nghỉ 5 ms thay vì quay vòng; `editor.spec.js` chờ chữ chốt.
- **22, 23:** `ui/overlay/modal.ts` tìm lại nút đang chọn sau khi vẽ xong và trả con trỏ vùng viết khi đóng hộp; `NewTimelineDialog` vào ô Tên khi kho chưa có Truyện. `live-timelines`, `studio-profiles`. Ca 23 mới bấm chuột «Thôi» và ×; «Mở ở tab mới», «Thay khung phụ đang mở» chưa có ca gõ tiếp.
- Hợp đồng: dời hai hằng ở `sample-commands.ts`; sửa dòng 42, 43 của Hợp đồng giao tiếp.

**Còn lại:** 17 (chờ câu hỏi 1), 21, 24, 24b. Hàng 24 định làm: thêm `last_written_utc_ms` vào `RegistryEntry` (`vault.rs`), ghi ở lượt lưu đầu có revision mới của phiên (`editor.rs`, cạnh `note_saved`) và lúc đóng kho; dải là `VaultCopyStrip.svelte`, đọc từ `vault_registry_list`.

**Đổi kỳ vọng ca cũ:** «refreshes coverage… after changing the backup destination» và «ca 3, 8» của P-E75 nay có một lượt sao lưu tự chạy (4c). «P-E71 a failed restore can run again» nay chọn sẵn thế hệ cũ hơn, nút «Chọn bản khác…». Ca giấy phép bằng bàn phím có thêm một điểm Tab (ô lọc); ba chỗ xét `title` nay xét mô tả truy cập (18).

**Ngoài Phạm vi sửa:** `ui/basic/TextField.svelte` thêm `onchange` (hàng 15 cần biết lúc rời ô); `ui/basic/SelectableList.svelte` bỏ cột đầu khi không mục nào có (15b); `shell/registry.ts` thêm `focus` vào `WritingAid` (19).

**Chỗ lệch:** B4 dòng 267 viết chung câu lỗi cho nhập gói và phục hồi; chờ sửa thiết kế.

**Kiểm:** mọi ca mới của 1, 1b, 2, 4, 4b, 4e, 12, 14, 15, 16 đỏ trên `main` 94ce9acb, của 4c, 4d, 22, 23 đỏ trên 5897d444; ca của 15b, 18, 19, 20 là hành vi mới, chưa chạy riêng trên mã cũ; kết quả bộ kiểm ghi ở bình luận PR. Máy này không tải được Chromium 1255 nên chạy bằng Chromium 1243 có sẵn. Hình: `no-hinh/P-F88.md`.

**Câu hỏi cho TL**

1. Hàng 17 cho sửa `kiem.yml`, còn `lam-tu-dong.md` mục 5 cấm sửa CI. Cả ba phiên đã để lại; có được làm không?
2. Hàng 1b: chọn đúng thư mục của một kho có trong sổ thì app mở kho đó như P-E71, không hiện danh sách bản sao lưu. Giữ vậy?
