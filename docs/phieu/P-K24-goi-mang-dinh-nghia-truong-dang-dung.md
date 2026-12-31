# P-K24 · Gói Truyện mang cả định nghĩa của trường đang có bản ghi theo Chương (lõi)

- **Tạo lúc** 2026-12-31 22:55 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, phục hồi, nhập gói; [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md).
- **Bản sửa của** Không có. Câu 1 của lượt duyệt [#1651](https://github.com/nguyenvanhoang0/Lilikan/pull/1651) ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md)); TL chọn cách A 31/12. Việc «định nghĩa chưa dùng» mà [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) để lại, chưa phiếu nào nhận. TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md).

- **Làn** A · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, M2) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K24`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 300–400 | 300–400 | 301 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 1–190 | 1–190 | 502 |
| 3 | `docs/phieu/P-M34-codec-goi-wiki.md` | dòng 30–60 | 30–60 | 796 |

## Mục tiêu

Trường «Tình trạng» của Ông Sáu ghi được nhiều điều cùng lúc: «gãy tay trái» từ Chương 5, «sốt» từ Chương 7, không có giá trị nền. Sao lưu rồi phục hồi: Chương 8 đọc ra đúng như kho gốc. Nay gói chỉ mang định nghĩa của trường có giá trị nền, nên kho phục hồi mất cờ «nhiều điều» và Chương 8 thành việc Cần đối chiếu.

## Bất biến

1. Trường nào còn được dùng ở **bất kỳ** bảng nào trong gói thì định nghĩa đi theo đủ: tên, kiểu, đơn vị, cờ «nhiều điều».
2. Gói cũ nhập được như nay. Không đè định nghĩa đang có ở máy này, trừ bật «nhiều điều» ở ca 5.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; phục hồi cả kho, phục hồi từ gói Truyện, nhập vào kho khác | — | Chương 8 đọc như kho gốc |
| 2 | Trường tự tạo chỉ có bản ghi theo Chương; trường trỏ tới hồ sơ khác | — | tên, kiểu còn |
| 3 | Trường chỉ còn ở bản ghi đã gỡ, ở lượt gộp có thể hoàn tác | — | đi theo, để hoàn tác sau phục hồi vẫn chạy |
| 4 | Trường tự tạo chưa dùng ở đâu | — | đi theo gói của phạm vi chứa nó; nay mất khi phục hồi |
| 5 | Hai bên cùng mã trường: gói **bật** «nhiều điều», máy này tắt | — | bật theo, nêu ở kết quả nhập; không bản ghi nào mất, Chương 8 đọc như máy kia |
| 5b | Gói tắt, máy này bật; khác tên | — | giữ bản máy này |
| 5c | Khác **kiểu** | — | theo luật từ chối sẵn có, không ghi nửa chừng |
| 6 | Gói tạo trước phiếu này | — | nhập như nay |
| 7 | Nhập lại đúng gói; ngắt giữa chừng rồi làm lại | giữa hai lô | không trùng dòng |
| 8 | Hồ sơ Dùng chung có trường tự tạo, dùng ở Truyện | — | định nghĩa theo phạm vi của hồ sơ, không chép sang Truyện |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/`, `package_tests/` và bộ thử nhập gói; `crates/lilikan-core/src/modules/m07_facts/package/` chỉ khi cần đổi thứ tự nạp. Không migration, không lệnh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Phần Wiki của gói chủ ghi định nghĩa; phần Dữ kiện không chép định nghĩa lần hai. Thêm dòng định nghĩa đứng riêng, không cần giá trị nền; trình đọc cũ gặp dòng lạ thì theo luật phiên bản codec sẵn có, nêu ở thân PR.
- Định nghĩa nạp **trước** bản ghi theo mốc.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** sửa định nghĩa trường trên màn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4 đỏ trước khi sửa.
- [ ] Bộ thử gói của Wiki, Dữ kiện đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi dạng định nghĩa trường.

## Bàn giao

Điền trước khi mở PR.
