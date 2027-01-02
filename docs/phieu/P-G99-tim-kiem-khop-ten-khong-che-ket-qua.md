# P-G99 · Tìm kiếm: dòng khớp tên không che kết quả; đoạn kề cũng tô; bản thảo đếm đúng

- **Tạo lúc** 2027-01-01 20:34 (UTC+07:00)
- **Ảnh hưởng đến** Người đặt tên Chương theo nhân vật; người có bản thảo rời.
- **Bản sửa của** Không có. [đối chiếu giao diện 1/1 20:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/2011-tim-kiem.md), HD-491 đến HD-497. TL sửa 1/1 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2130.md). TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G99`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/search/SearchResults.svelte` | dòng 140–200 | 140–200 | 136 |
| 2 | `app/src/lib/features/search/SearchResults.svelte` | dòng 280–340 | 280–340 | 133 |
| 3 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 95–130 | 95–130 | 147 |
| 4 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 375–435 | 375–435 | 125 |

## Mục tiêu

Mười Chương có chữ «Hạnh» trong tên. Tìm «Hạnh»: thấy ba tên Chương đầu, một nút «Hiện thêm 7», rồi tới các đoạn trong bài, và đoạn đang xem nằm ngay trên màn. Nay cả vùng kết quả chỉ có tên Chương, sang trang 2 vẫn y như cũ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu (HD-491) | khối có tiêu đề «Khớp ở tên · 10», thu gọn được như hai nhóm kia, hiện 3 dòng đầu rồi «Hiện thêm» |
| 1b | Mới tìm xong; sang trang 2 | dòng đang xem nằm trong tầm nhìn; sang trang thì cuộn tới nhóm Bản thảo. Số ở «Khớp ở tên · 10» lấy từ tổng mà P-G08 ca 5d trả; «Hiện thêm» hiện tới 100 dòng, quá thì ghi «100 / 800, gõ thêm để thu hẹp» |
| 2 | Tìm «Bến Gió», chỉ tên Chương khớp (HD-492) | danh sách và tiêu đề Xem nhanh tô chỗ khớp; Xem nhanh hiện vài đoạn đầu của Chương, không lặp tên; nút là «Mở Chương»; dòng đếm có «1 tên Chương» |
| 3 | «Theo Đoạn», Chương có bốn đoạn khớp đứng liền (HD-493) | các đoạn khớp kề bên cũng tô và chữ đậm màu thường, như ở «Theo Chương» |
| 4 | «Theo Quyển», bản thảo chưa vào Quyển (HD-494) | tên nhóm như ở «Theo Chương» (nay là «Nháp»), ghi «1 đoạn · 1 nháp», không ghi «0 / 0 Chương»; nhóm lẫn cả hai thì thêm «· N nháp» |
| 5 | Phạm vi là một Chương (HD-495) | không hiện dải mật độ |
| 6 | Truyện tên 93 ký tự (HD-496) | danh sách «Trong» cao tối đa 340 px; ô chọn rộng tối đa 320 px, cắt bằng «…», đủ tên ở chú giải; bốn cấp và câu báo cũng cắt. Bề rộng danh sách là của [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md) hàng 6c |
| 7 | Bốn chỗ bố cục ở bảng HD-497 | đường kẻ hết hàng phân trang; «26–50» không gãy hàng ở 1100; không có kết quả thì không có câu «Chọn một kết quả…» và ẩn chân; đầu Xem nhanh một hàng ở 1100 |

## Phạm vi sửa

`app/src/lib/features/search/`, `app/src/lib/ui/basic/Pagination.svelte`, `app/src/lib/bridge/` (bộ mẫu), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Khối khớp tên vẫn đứng đầu ở mọi trang, như P-F43 đã chốt.
- B5 chưa vẽ dòng khớp tên: theo khuôn nhóm Hồ sơ Wiki, ghi Chỗ lệch.
- «Nháp» hay «bản thảo» do chủ dự án chọn sau: dùng lại khóa chữ của «Theo Chương», không viết chữ mới.

## Miền hỗ trợ

- Trong miền: MHT-02; 1.100 và 1.440 px; sáu chủ đề, Tương phản cao; chuột, bàn phím.
- **Ngoài miền:** đếm và tải đủ kết quả (P-G08); Hồ sơ Wiki trên kho thật ([P-K19](P-K19-tim-ho-so-theo-noi-dung.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật xếp kết quả.

## Bàn giao

Điền trước khi mở PR.
