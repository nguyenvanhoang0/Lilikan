# P-F88 · Dọn sau các đợt gộp 31/12: phục hồi gặp gói hỏng thì chọn được gói khác, lần đầu mở app không để lại thư mục trống, các ca thử còn thiếu

- **Tạo lúc** 2026-12-31 11:50 (UTC+07:00)
- **Ảnh hưởng đến** màn Chưa mở kho, Cài đặt › Dữ liệu, Soạn thảo, Wiki, bộ thử.
- **Bản sửa của** Không có. [đối chiếu giao diện 31/12 11:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1115-su-co.md), HD-339; các mục Nên sửa ở lượt duyệt #1521 (P-F63), #1577 (P-E78), #1581 (P-F16), #1275 (P-B89). TL sửa 31/12: thêm các mục từ [đối chiếu mục đích 31/12 12:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1210-cai-dat.md), MD-268, từ [kiểm định mã nguồn 31/12 11:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1148.md), mục 3, và lượt duyệt #1571 (P-E28), #1586 (P-F07), #1545 (P-G43). TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 17:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1711-hoc-cach-dung.md), MD-284, MD-288. TL sửa 31/12 theo [kiểm định mã nguồn 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1748.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1811-rieng-tu.md), MD-289.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F63](P-F63-soan-thao-sat-mep-bot-tang.md) đã gộp #1521) ([P-E78](P-E78-lan-dau-mo-app-viet-ngay.md) đã gộp #1577) ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) đã gộp #1545) ([P-E28](P-E28-noi-man-nhap-goi.md) đã gộp #1571) ([P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md) đã gộp #1586); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F88`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings/VaultRestore.svelte` | dòng 60–204 | 60–204 | 422 |
| 2 | `app/src/lib/features/settings/backup-text.ts` | dòng 180–229 | 180–229 | 158 |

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
| 10 | Nhóm ca `package_jobs` trên Windows hết hạn 15 giây khi máy CI chậm; `editor.spec.js:602` đỏ lẻ | chờ theo tiến độ của lượt, hạn tổng 60 giây; ca 602 chờ đúng dấu đã lưu, không chờ theo giờ. Chạy 20 lượt không đỏ |
| 12 | Dán liên kết từ Word: chữ mang thêm gạch chân mà tác giả không đặt, còn lại cả sau «Gỡ liên kết» | bỏ gạch chân chỉ do kiểu của liên kết; ca dán có khối `<style>` của Word |
| 13 | Ca 4, 11 của `editor-marks.spec.js` vẫn xanh khi bỏ phần chặn mở liên kết | chờ 700 ms rồi mới kiểm không có trang mới |
| 14 | Câu báo nội dung lạ ở bài viết Wiki nói «Chương này…» | mọi nơi ghi «Bài này được viết bằng bản Lilikan mới hơn» |
| 15 | Gõ `lilikan.vn` vào hộp Liên kết thì báo chưa dùng được | có dấu chấm, không khoảng trắng, không có `…:` ở đầu thì tự thêm `https://`, hiện địa chỉ đã thêm; `javascript:`, `file:` vẫn từ chối |
| 15b | Hộp giấy phép ở Trợ giúp: 362 mục, thấy 8 hàng một lúc, không có ô lọc (HD-351) | ô lọc theo tên phía trên danh sách, bỏ cột trống đầu hàng. P-F70 (#1588) đang sửa hộp này: bên gộp sau lấy `main` |
| 16 | Khung phụ có nội dung lạ, bấm Sao chép | chép được phần đọc được hoặc báo rõ, không báo lỗi chung |
| 17 | CI còn job `do-ngan-xep-tauri`, bước «Bật mốc đo… P-B52» và `desktop_diagnostics.ps1` không còn đường chạy | gỡ cả ba |
| 18 | Trong Soạn thảo, đi bằng Tab tới nút chỉ có hình (quay lại, Tab mới, Bố cục, ⋯, thanh định dạng, hai nút cuối thanh trạng thái) thì không thấy tên (MD-288) | dùng lại nhãn nổi của [P-F22](P-F22-thanh-dieu-huong-ro-dang-o-dau.md): hiện khi rê chuột và khi nhận focus. P-F22 chưa gộp thì bên gộp sau nối |
| 19 | «Thư viện chức năng» của P-F70 thiếu chế độ Tập trung | thêm một dòng khi [P-E87](P-E87-che-do-tap-trung.md) và P-F70 đều đã gộp |
| 20 | Trợ giúp › «Báo lỗi» chỉ chép được số phiên bản; dấu các lần lưu, sao lưu, phục hồi lỗi nằm trong máy mà không có lối lấy (MD-289) | nút «Sao chép báo lỗi»: số phiên bản và các dòng lỗi trong 14 ngày, viết thành chữ («30/12 21:40 · chưa lưu được 40 giây rồi hết · db.disk_full»). Không có tên hay chữ của truyện, không đường dẫn. Chưa có lỗi nào thì nút chép số phiên bản và nói vậy |

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/studio/` hoặc nơi đặt menu tài liệu của P-F63, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `src-tauri/src/vault/`, `src-tauri/src/backup/`, `src-tauri/src/tests/`; `app/src/lib/editor/`, `app/src/lib/features/transfer/`, `app/src/app/` (ca 4, 7, 16); `.github/workflows/kiem.yml` và tệp lệnh kèm theo (ca 17, phiếu cho phép); `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` (dòng 42, 43: máy chưa từng mở kho nay ra sao, phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Ca 1: B4 dòng 267 viết chung cho nhập gói và phục hồi: ghi Chỗ lệch, chờ sửa thiết kế.
- Hai hằng ở `sample-commands.ts` do P-E78 thêm đang chen giữa chú thích `ten_toi_da` và `TITLE_LIMIT`: dời lên trên.
- `fitsComparison` của P-F63 đã bỏ ở đợt gộp, chỉ còn `planComparison` của [P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md).
- Ca 10 không nới hạn của mã app, chỉ của bộ thử.
- Khung bản cũ có lệnh Xuất mà ra bản chính: [P-G52](P-G52-xuat-dung-ban-dang-hien.md) sửa đúng gốc, phiếu này không thêm câu báo.
- Hàng 20: một lệnh chỉ đọc `diag_report_get` ở `src-tauri/`, thêm vào `lenh_nen_v0.toml` (phiếu cho phép), đọc tệp báo lỗi của P-G41. Hàng 11 cũ chuyển sang [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) ca 7b.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử ca 1 trên Windows với một gói bị sửa hỏng.

## Không làm

Đổi nhịp, số bản giữ hay định dạng sao lưu.

## Bàn giao

Điền trước khi mở PR.
