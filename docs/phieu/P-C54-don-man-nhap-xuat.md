# P-C54 · Dọn màn nhập, xuất: quay lại danh sách gói, chọn Truyện tại chỗ, hai mốc giờ dễ so

- **Tạo lúc** 2027-01-02 10:34 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói, xuất gói.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 10:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1013-nhap-xuat.md), HD-544 đến HD-547. TL sửa 2/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1130.md). TL sửa 2/1 theo [đối chiếu mục đích 2/1 16:25](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1625-nhap-xuat.md), MD-446. TL sửa 2/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1730.md), mục 5, và [kiểm định mã nguồn 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/1748.md), mục 2. TL sửa 2/1 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1930.md), mục 8; báo cáo duyệt [#1931](https://github.com/nguyenvanhoang0/Lilikan/pull/1931).

- **Làn** B · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C50](P-C50-don-sau-cac-dot-01-01.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C54`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/ImportPackage.svelte` | dòng 1–120 | 1–120 | 488 |
| 2 | `app/src/lib/features/transfer/ExportPackage.svelte` | dòng 1–90 | 1–90 | 221 |
| 3 | `app/src/lib/features/transfer/ImportStart.svelte` | dòng 1–120 | 1–120 | 327 |

## Bảng ca

| # | Nay | Sửa |
|---|---|---|
| 1 | Thư mục có nhiều gói, chọn nhầm một gói: khung xem trước chỉ có «Hủy», bấm là mất danh sách (HD-544) | có «Quay lại» khi mở từ danh sách: về đúng danh sách, con trỏ ở gói vừa xem |
| 2 | «Xuất gói Truyện»: khối chỉ ghi tên Truyện bằng chữ, muốn đổi phải lên khối «Xuất Markdown» (HD-545) | tên Truyện trong khối là danh sách thả xuống, cùng giá trị với ô trên; từ Cài đặt tới thì con trỏ ở ô đó. Chưa có trong B4: ghi Chỗ lệch |
| 3 | Danh sách gói ghi «9:05 ngày 28/12/2026», bước sau ghi «28/12/2026 09:05»; tên gói 12 px; 30 gói không lọc được (HD-546) | một cách viết, ngày trước giờ sau, giữ luật đang có ở `transfer/labels.ts`: cùng ngày thì «hôm nay 22:40», cùng năm thì bỏ năm; hai mốc ở một ô cùng một kiểu; tên gói cỡ chữ thân; từ 8 gói có ô lọc theo tên Truyện |
| 4 | Cột «Khác nhau»: giờ của gói rớt xuống dòng riêng (HD-547) | mỗi mốc một dòng, «Trong kho: 31/12/2026 08:15», «Trong gói: 31/12/2026 22:40»; ngày và giờ không tách nhau ở 840, 1.100, 1.440 px |
| 5 | Nhập gói xong chỉ có «Đóng», không có lối tới Truyện vừa nhập (MD-446). `target_scope_id` mới có trong lõi, chưa ra tới màn | `import_export.rs` thêm `target_scope_id` vào biên nhận **trả về**, như đang thêm `diagnostic`; không đổi biên nhận đã lưu. Chỉ gói loại Truyện (`PackageScope::Story`) mới có nút chính «Mở Truyện», kể cả khi nhập thành bản sao: gói bản thảo rời cũng mang `target_scope_id`, nhưng đó là mã của Thư viện. Ca riêng cho gói bản thảo rời và gói Thư viện: chỉ có «Đóng». Ghi Chỗ lệch: B4 chưa vẽ khung kết quả |
| 6 | Tệp Word đánh số Chương chạy liền qua các Quyển (`w:lvlRestart` bằng 0): lõi luôn đếm lại từ 1 ở mỗi Quyển | đọc thẻ đó vào `Level`, chỉ xóa số của cấp dưới khi cấp đó cho phép. Hai ca: bằng 0 thì 1, 2, 3, 4; không có thẻ thì đếm lại như nay |
| 7 | Nhập tệp có lời tựa, dịch lời tựa đó, rồi bỏ lượt nhập: bản gốc vào Lưu trữ, bản dịch ở lại (P-G90) | bản dịch vào Lưu trữ cùng lượt, lấy lại thì về cùng; dùng lại đường «bản thảo kèm bản dịch» của P-G90. Sau khi [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md) gộp |

## Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `src-tauri/src/import_export.rs` và bộ thử (hàng 5); `crates/lilikan-core/src/foundation/n1_vault/manuscript/word/numbering.rs` và bộ thử (hàng 6); `crates/lilikan-core/src/foundation/n2_library/file_import/discard.rs` và bộ thử (hàng 7).

## Hợp đồng

- `ImportSession` đang giữ danh sách gói trong lúc kiểm: dùng lại, không đọc thư mục lần hai.
- Ca ở `import-package.spec.js` đang giữ cách viết cũ thì đổi theo, kể ở Bàn giao.
- [P-U05](P-U05-chon-ngon-ngu-giao-dien.md) ca 7 gom cách viết ngày, giờ về một tệp: bên gộp sau dùng tệp đó.
- [P-G94](P-G94-nhap-goi-biet-ben-nao-moi-hon.md) sửa cùng cột «Khác nhau»: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 840, 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** nhập nhiều gói một lượt.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc ngoài các hàng trên.

## Bàn giao

Điền trước khi mở PR.
