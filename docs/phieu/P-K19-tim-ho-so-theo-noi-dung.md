# P-K19 · Tìm hồ sơ bằng điều đã ghi trong hồ sơ, không chỉ bằng tên

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Tìm kiếm.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-34. Đặc tả 09 xếp Cơ bản. TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md). TL sửa 31/12 theo [đối chiếu mục đích 6:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0611-tim-kiem.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). TL sửa 1/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1330.md). TL sửa 2/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1130.md). TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md).

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314) ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) đã gộp #1344) ([P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) đã gộp #1365) ([P-G02](P-G02-tim-y-bang-vai-tu-roi.md) đã gộp #1688); **Mở khóa** [P-K53](P-K53-thuat-ngu-di-cung-ho-so.md), [P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md)

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/search.rs` | dòng 1–144 | 1–144 | 543 |
| 2 | `app/src/lib/features/wiki-browse/browse.ts` | dòng 1–60 | 1–60 | 265 |
| 3 | `docs/phieu/P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md` | dòng 40–70 | 40–70 | 643 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 474–478 | 474–478 | 119 |

## Mục tiêu

Nhớ có một nhân vật phụ «bị sẹo ở cổ tay» mà quên tên. Gõ «sẹo cổ tay» ở danh sách Wiki: ra đúng hồ sơ, kèm mẩu chữ khớp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, cả không dấu | như Mục tiêu |
| 1b | «sẹo» ở tóm tắt, «cổ tay» ở bài của mục Ngoại hình | ra hồ sơ đó một lần |
| 1c | Hồ sơ Dùng chung mà Truyện đang dùng | ra khi tìm trong Truyện |
| 2 | Khớp tên và khớp nội dung cùng lúc | hai nhóm «Khớp tên» rồi «Khớp nội dung»; **trong mỗi nhóm** theo ô «Sắp xếp» của [P-F54](P-F54-danh-sach-wiki-tim-lai-duoc.md); «‹ 3 / 12 ›» đi đúng thứ tự đang hiện. Bên gộp sau nối |
| 3 | Chữ nằm trong tóm tắt, trường kiểu chữ, bài của mục, mục đang ẩn | bốn nơi đầu ra; mục ẩn thì ra kèm chữ «mục ẩn» |
| 2b | Ở danh sách Wiki gõ «Hạ» | ra Hạnh ngay từ phím thứ hai, như nay |
| 4 | Vừa sửa hồ sơ | ra theo bản mới khi chỉ mục bắt kịp; đang cập nhật thì nói |
| 4c | Sửa **bài** ở mục Ngoại hình (chỉ phát `doc.saved`), rồi tìm chữ vừa gõ | ra; chữ vừa xóa thì không ra |
| 5 | Hồ sơ ở Lưu trữ, đã gộp | không ra |
| 4b | Vừa tạo «Ông Bảy», chỉ mục đang cập nhật, gõ «Bảy» ở danh sách Wiki; Truyện tắt Wiki | vẫn ra theo tên; như danh sách nay |
| 6 | Chỉ mục dựng bằng bản trước, không sửa hồ sơ nào | tự dựng lại đúng một lần ở nền, rồi «sẹo cổ tay» ra |
| 7 | 5.000 hồ sơ, 18 mục | từ hiếm dưới 200 ms trên máy đo; từ có ở mọi hồ sơ thì ghi số đo, chuyển [P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md) ca 13 |
| 8 | Trang Tìm kiếm chung, gõ «ông Sáu» | có nhóm «Hồ sơ Wiki» trên dữ liệu thật; chọn hồ sơ có «Tìm chỗ nhắc tên và bí danh», ra cả đoạn chỉ gọi «chú Sáu» (MD-240) |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/search.rs`, `crates/lilikan-core/src/foundation/n5_search/` (số phiên bản nội dung ở `projectors.rs`; phần nối bài về hồ sơ; phiếu cho phép) và bộ thử; `src-tauri/src/wiki.rs`; `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/`, `app/src/lib/features/search/`, `app/src/lib/i18n/vi.json`, `app/tests/`; mô tả lệnh; tệp sinh.

## Hợp đồng

- Bộ chiếu Wiki chỉ thêm tóm tắt và giá trị trường kiểu chữ. Bài của mục đọc từ nguồn `n3` đã có, nối về hồ sơ **lúc tìm**, rồi mới lấy giao và cắt số lượng; không chiếu hai lần.
- Tách từ và luật «khớp đủ mọi từ» dùng chung hàm của [P-G02](P-G02-tim-y-bang-vai-tu-roi.md); «đủ từ» tính trên **cả hồ sơ**: lấy giao theo ID hồ sơ qua mọi nguồn. Nhãn ô tìm đổi thành «Tìm theo tên hoặc nội dung».
- Màn Tìm kiếm chung có nhóm «Hồ sơ Wiki» trên dữ liệu thật, cùng nguồn này.
- Hồ sơ Dùng chung đã nhận vào Truyện thì tìm trong Truyện phải ra (câu hỏi của #1365: nay lập chỉ mục ở Thư viện nên không ra). Ý Dùng chung là việc của [P-G02](P-G02-tim-y-bang-vai-tu-roi.md).
- **Một lệnh tìm hồ sơ** trả ID hồ sơ, nơi khớp, mẩu chữ khớp, dấu «mục ẩn» và trạng thái chỉ mục; danh sách Wiki và màn Tìm kiếm cùng dùng. Ở danh sách Wiki, tên và bí danh **vẫn lọc ngay tại màn** bằng `filterRows` như nay (khớp một phần của từ); lệnh chỉ **thêm** hồ sơ khớp nội dung vào sau. Tên lệnh nêu ở PR.
- **Ca 6:** app chỉ dựng lại chỉ mục khi tên nguồn hoặc phiên bản bộ phân tích đổi, nên chiếu thêm chữ mà giữ tên nguồn thì kho cũ không tự dựng lại. Mỗi bộ chiếu khai thêm số phiên bản nội dung; `source_set` ghi số này khi lớn hơn 1; Wiki lên 2.
- Ca 8 cần `aliases` của [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md): chưa gộp thì ẩn nút, không ghi «theo tên và bí danh»; bên gộp sau nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-08.
- **Ngoài miền:** tìm theo quan hệ, theo mốc; ảnh.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 7 có số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tìm bản văn.

## Bàn giao

Điền trước khi mở PR.
