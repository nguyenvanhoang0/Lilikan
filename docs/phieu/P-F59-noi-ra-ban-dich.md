# P-F59 · Rà bản dịch: biết khi nào bản gốc đã đổi, xem đúng chỗ đổi, đánh dấu đã rà

- **Tạo lúc** 2026-12-30 09:37 (UTC+07:00)
- **Ảnh hưởng đến** Đối chiếu bản dịch.
- **Bản sửa của** Không có. Tách 30/12 từ phần giao diện của [P-B50](P-B50-noi-doi-chieu-ban-dich.md); thêm MD-128 của [đối chiếu mục đích 30/12 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0914-ban-dich.md). TL sửa 30/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1030.md). TL sửa 31/12 theo [đối chiếu giao diện 1:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0112-doi-chieu.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md). TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md). Hai câu cho TL và mục Nên sửa ở báo cáo duyệt [#1953](https://github.com/nguyenvanhoang0/Lilikan/pull/1953).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md), [P-K33](P-K33-trang-thai-ban-dich-mot-luat.md) ([P-F46](P-F46-cot-phien-ban-luot-hai.md) đã gộp #1678); **Mở khóa** [P-F60](P-F60-dich-ca-truyen.md)

## Mục lục đọc

**5 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F59`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B50-noi-doi-chieu-ban-dich.md` | dòng 36–66 | 36–66 | 694 |
| 2 | `docs/phieu/P-B50-noi-doi-chieu-ban-dich.md` | dòng 100–119 | 100–119 | 256 |
| 3 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 139–201 | 139–201 | 159 |
| 4 | `app/src/app/DocPane.svelte` | dòng 1–126 | 1–126 | 749 |
| 5 | `docs/phieu/P-F46-cot-phien-ban-luot-hai.md` | dòng 24–64 | 24–64 | 803 |

## Mục tiêu

Ba tuần sau khi dịch, sửa một câu thoại ở bản gốc. Khung tiếng Anh ghi «Cần rà · nguồn đã đổi» kèm «Xem chỗ đã đổi»: bấm thì thấy đúng câu đó. Sửa bản dịch, bấm «Đánh dấu đã rà». Không phải đọc lại 5.000 tiếng để tìm một câu.

## Bảng ca

Các ca 7 đến 13, 15, 21 của [P-B50](P-B50-noi-doi-chieu-ban-dich.md), thêm:

| # | Tình huống | Được |
|---|---|---|
| A | «Xem chỗ đã đổi» | mở So sánh sẵn có của **bản gốc**, mốc đang so với mốc hiện tại; đóng thì về khung dịch, đúng chỗ cuộn |
| B | Mốc nguồn đã mất | không có nút, ghi vì sao |
| C | Hoàn tác lượt rà không đổi nguồn | câu «Đã bỏ lượt rà của <tên>.», không nói «đặt lại nguồn cũ» |
| D | Lưu xong bản gốc ở khung bên | dòng trạng thái đọc lại sau lượt lưu, không theo từng phím |

## Phạm vi sửa

`app/src/lib/features/translation/`, `app/src/app/StudioPage.svelte`, `app/src/app/DocPane.svelte`, `app/src/lib/features/studio-tabs/DocFrame.svelte`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Dòng trạng thái đứng **ngoài** `<header>` của `DocFrame`, vì khung đơn ẩn header.
- Giờ của mốc đang so lấy ở `source_saved_utc_ms`: mốc đó có thể không có trong `ver_list`.
- Chữ, luật hiện nút và Hoàn tác theo Hợp đồng của P-B50.
- Bỏ câu «Chưa có cảnh tương ứng. Hai khung cuộn độc lập.» khi app chưa nối cảnh được.
- Nhận cả phần rà của ca 1 và trọn ca 6 của Bảng ca P-B50.
- **Dấu «nguồn đã có v2»** theo `compared_version` mà [P-K33](P-K33-trang-thai-ban-dich-mot-luat.md) trả, không theo bản đang viết: bản chính là v2 mà tác giả quay về viết v1 thì dấu vẫn hiện (TL chốt 2/1). `newerVersion` ở `translation/model.ts` nay lấy phiên bản cuối cùng nên có thể gọi sai tên; sửa cả chú thích cũ ở đó.
- Bản gốc đã có phiên bản mới hơn (dấu «nguồn đã có v2» của P-G25): «Xem chỗ đã đổi» so mốc cũ với đúng phiên bản mà trạng thái đang so ([P-K33](P-K33-trang-thai-ban-dich-mot-luat.md)). Có ca «tạo v2 rồi mới sửa».
- Hộp «Đánh dấu đã rà» mở với focus ở nút chính, vì lượt rà hoàn tác được; Hoàn tác xong focus về nút «Đánh dấu đã rà»; «Thử lại» xong về dòng trạng thái (HD-289).
- Nhãn «Cần rà» dùng `--color-warning-bg`, `--color-warning`, có viền mảnh để còn thấy ở Tương phản cao; nút rà là nút chính chỉ khi «Cần rà» (HD-290).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nối cảnh với cảnh, cuộn theo nhau.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca rà và Hoàn tác chạy qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thuật ngữ, danh sách Chương (P-F60).

## Bàn giao

Điền trước khi mở PR.
