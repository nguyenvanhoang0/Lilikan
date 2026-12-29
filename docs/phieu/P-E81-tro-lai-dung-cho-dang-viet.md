# P-E81 · «Trở lại vùng viết» luôn về đúng Chương đang viết

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, thanh điều hướng, Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), MD-05, MD-06, MD-10 và nửa sau MD-09. P-B10 để việc này cho «phiếu sau», chưa ai nhận.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp); **Mở khóa** [P-E86](P-E86-mo-ket-qua-tim-o-khung-phu.md)

## Mục lục đọc

**7 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E81`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 316–327 | 316–327 | 88 |
| 2 | `app/src/app/App.svelte` | dòng 357–378 | 357–378 | 119 |
| 3 | `app/src/app/App.svelte` | dòng 853–875 | 853–875 | 107 |
| 4 | `app/src/app/App.svelte` | dòng 1522–1532 | 1522–1532 | 25 |
| 5 | `app/src/lib/workspace/caret.ts` | dòng 28–58 | 28–58 | 146 |
| 6 | `docs/thiet-ke/van-ban/M06-Tim-kiem.md` | dòng 22–27 | 22–27 | 84 |
| 7 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 56–66 | 56–66 | 286 |

## Mục tiêu

Đang viết Chương 80, tác giả tìm màu mắt của Hạnh, mở đoạn khớp ở Chương 12, rồi bấm «Trở lại vùng viết»: về Chương 80, đúng con trỏ. Nay về Chương 12. Sang trang Truyện hay Cài đặt thì nút này mờ và ghi «Chưa mở tài liệu nào», dù Chương 80 vẫn đang mở.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng nút ở thanh điều hướng, nút ở Tìm kiếm và Esc | cả ba về Chương 80, đúng con trỏ |
| 2 | Mở kết quả ở Chương 12 **và sửa** ở đó | nơi đang viết thành Chương 12 |
| 3 | Chỉ mở để đọc nhiều Chương liên tiếp | vẫn về Chương 80 |
| 4 | Ở Thư viện, trang Truyện, Quyển, Cài đặt, một màn mô-đun | nút bật, chú giải ghi tên Chương |
| 5 | Vừa mở app, chưa mở tài liệu nào | nút mờ, câu như nay |
| 6 | Chương 80 đã vào Lưu trữ hoặc bị đóng tab | về tài liệu đang mở gần nhất; không còn thì mờ |
| 7 | Chưa sửa gì trong lần mở app này | về tài liệu mở sau cùng, như nay |
| 8 | Soạn thảo mở từ Tìm kiếm khi có Chương 80 đang viết | có lối «← Về Chương 80 đang viết» |
| 9 | Mở lại app vào thẳng một Chương thuộc Truyện | nút quay lại ghi và về Truyện, không về Thư viện |
| 10 | Mở lại app khi con trỏ ở giữa một Chương dài | dòng đang viết nằm khoảng giữa vùng viết, không bị cắt; Chương ngắn thì không cuộn |

## Phạm vi sửa

`app/src/app/App.svelte`, `StudioPage.svelte` (báo có lần sửa, lối về), `app/src/lib/workspace/caret.ts`, `app/src/lib/features/search/`, `app/src/lib/i18n/vi.json`, bộ thử tương ứng. Không Rust.

## Hợp đồng

- Nhớ riêng **tài liệu có lần sửa gần nhất** trong lần mở app, tách khỏi tài liệu mở sau cùng. Mốc sửa lấy từ lượt lưu bền của phiên viết, cùng điều kiện với điểm Viết tiếp.
- Con trỏ khi trở lại lấy từ phiên hoặc điểm đã lưu như nay.
- Bất biến giữ: rời Soạn thảo vẫn qua cổng kết phiên; Tìm kiếm giữ câu tìm và kết quả.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** mở kết quả Tìm kiếm ở khung phụ ([P-E86](P-E86-mo-ket-qua-tim-o-khung-phu.md)); lưu vị trí cuộn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 8, 9, 10 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chương trước, Chương sau ([P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md)).

## Bàn giao

Điền trước khi mở PR.
