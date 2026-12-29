# P-E81 · «Trở lại vùng viết» về đúng Chương đang viết; kết quả Tìm kiếm mở cạnh Chương đó khi đủ chỗ

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, thanh điều hướng, Soạn thảo.
- **Bản sửa của** Không có. Gộp P-E86 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), MD-05, MD-06, MD-10 và nửa sau MD-09. P-B10 để việc này cho «phiếu sau», chưa ai nhận. TL thêm ca 11 ngày 30/12 theo [đối chiếu giao diện 0:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0010-khung-app.md), HD-78.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F19](P-F19-trang-ung-dung-thanh-tab.md)

## Mục lục đọc

**14 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E81`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 325–336 | 325–336 | 88 |
| 2 | `app/src/app/App.svelte` | dòng 366–387 | 366–387 | 119 |
| 3 | `app/src/app/App.svelte` | dòng 862–884 | 862–884 | 107 |
| 4 | `app/src/app/App.svelte` | dòng 1594–1604 | 1594–1604 | 25 |
| 5 | `app/src/lib/workspace/caret.ts` | dòng 28–58 | 28–58 | 146 |
| 6 | `docs/thiet-ke/van-ban/M06-Tim-kiem.md` | dòng 22–27 | 22–27 | 84 |
| 7 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 56–66 | 56–66 | 286 |
| 8 | `app/src/app/App.svelte` | dòng 427–455 | 427–455 | 82 |
| 9 | `app/src/app/App.svelte` | dòng 862–889 | 862–889 | 123 |
| 10 | `app/src/app/DocPane.svelte` | dòng 298–372 | 298–372 | 336 |
| 11 | `app/src/app/DocPane.svelte` | dòng 568–600 | 568–600 | 73 |
| 12 | `app/src/app/StudioPage.svelte` | dòng 928–959 | 928–959 | 164 |
| 13 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 335–360 | 335–360 | 138 |
| 14 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 500–585 | 500–585 | 418 |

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
| 11 | Đang ở Soạn thảo, đang gõ | mục này là **mục đang ở** (`aria-current`), chú giải ghi tên Chương; bấm vào thì focus về vùng viết, gõ tiếp vào đúng chỗ. Nay nút mờ, ghi «Chưa mở tài liệu nào», bấm thì chữ gõ tiếp mất |

## Phạm vi sửa

`app/src/app/App.svelte`, `Navbar.svelte`, `StudioPage.svelte` (báo có lần sửa, lối về), `app/src/lib/workspace/caret.ts`, `app/src/lib/features/search/`, `app/src/lib/i18n/vi.json`, bộ thử tương ứng. Không Rust. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Nhớ riêng **tài liệu có lần sửa gần nhất** trong lần mở app, tách khỏi tài liệu mở sau cùng. Mốc sửa lấy từ lượt lưu bền của phiên viết, cùng điều kiện với điểm Viết tiếp.
- Con trỏ khi trở lại lấy từ phiên hoặc điểm đã lưu như nay.
- Bất biến giữ: rời Soạn thảo vẫn qua cổng kết phiên; Tìm kiếm giữ câu tìm và kết quả.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** lưu vị trí cuộn.

## Phần 2 · Mở kết quả Tìm kiếm cạnh Chương đang viết khi đủ chỗ (từ P-E86 cũ)

### Mục tiêu

Đang viết Chương 80, tác giả tìm «mắt Hạnh» rồi mở đoạn khớp ở Chương 12. Cửa sổ rộng: Chương 12 nằm ở khung phụ, chỉ đọc, đúng đoạn khớp; Chương 80 còn nguyên bên cạnh, bấm vào là gõ tiếp. Cửa sổ hẹp: Chương 12 thay chỗ như nay, có lối về Chương 80. Nay kết quả luôn thay Chương đang viết.

### Bất biến

1. **Không hỏi:** app tự chọn chỗ theo bảng dưới, không bật hộp «không đủ chỗ».
2. Chương đang viết không mất khung, con trỏ, chỗ cuộn hay quyền sửa khi kết quả mở được ở khung phụ.
3. Khung mở từ Tìm kiếm **chỉ đọc**; muốn sửa thì bấm «Sửa ở đây» như mọi khung phụ. Vì vậy điểm Viết tiếp không đổi khi chỉ xem.
4. Không khung nào còn chữ chưa lưu bị thay trước khi lưu xong.

### Chọn chỗ

| # | Đang có | Mở ở |
|---|---|---|
| 1 | Chưa có tài liệu nào đang viết trong lần mở app này | khung Chính, sửa được, như nay |
| 2 | Kết quả thuộc đúng Chương đang viết | khung đang viết, tới đoạn khớp; con trỏ cũ có lối về |
| 3 | Chương đó đã mở ở một khung | khung đó |
| 4 | Có khung phụ do Tìm kiếm mở trước đó, chưa bật quyền sửa | thay ngay tại khung đó |
| 5 | Một khung, đủ chỗ cho Hai cột | Hai cột, khung phụ bên phải |
| 6 | Nhiều khung, còn ô trống | ô trống |
| 7 | Nhiều khung, hết ô, có khung phụ chỉ đọc | khung phụ chỉ đọc dùng lâu nhất |
| 8 | Không đủ chỗ, hoặc mọi khung phụ đang sửa | khung Chính như nay, kèm «← Về Chương 80 đang viết» của Phần 1 |

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tám hàng ở Chọn chỗ, ở 1.100, 1.440 và 1.920 px | đúng hàng; đủ chỗ theo `planFrame`, không đặt ngưỡng thứ hai |
| 2 | Mở liền năm kết quả ở năm Chương | vẫn hai khung; khung phụ là kết quả cuối |
| 3 | Kết quả ở mốc cũ | khung phụ hiện đúng mốc đó, «Mở bản hiện hành» chỉ đổi khung phụ |
| 4 | «Trở lại vùng viết», Esc ở Tìm kiếm | Chương 80, con trỏ cũ; khung phụ còn mở |
| 5 | Đóng khung phụ | về một khung, chữ và Hoàn tác của Chương 80 còn |
| 6 | Bấm «Sửa ở đây» ở khung phụ, gõ | theo luật chuyển quyền của P-B95; Chương 12 thành nơi đang viết |
| 7 | Thu hẹp cửa sổ khi đang hai khung | như luật thu hẹp sẵn có của khung |
| 8 | Lưu lỗi ở khung sắp bị thay | ở lại, báo như nay, kết quả chưa mở |
| 9 | Chương của kết quả vừa bị xóa | báo lỗi ở khung phụ, Chương 80 không ảnh hưởng |

### Phạm vi sửa

`app/src/app/App.svelte`, `StudioPage.svelte`, `DocPane.svelte`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/search/` nếu cần, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Dùng `planFrame`, `openFrame` sẵn có; kết quả «hỏi» của `planFrame` đi vào hàng 7 hoặc 8 thay vì bật hộp. Đường mở khác giữ cách hỏi như nay.
- `searchOpening` đi theo **khung**, không theo khung Chính.
- Địa chỉ vẫn là bản chính; mở kết quả ở khung phụ không thêm mục lịch sử của Chương 12, và Lùi về trang Tìm kiếm giữ kết quả.
- Bản thiết kế M06 chưa vẽ: ghi Chỗ lệch.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** chọn trong Cài đặt nơi mở; xem kết quả ngay trong trang Tìm kiếm (đã có xem nhanh); kết quả là Wiki hay ý tưởng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 8, 9, 10, 11 đỏ trước khi sửa.
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1 (hàng 4 đến 7), 2, 5 đỏ trước khi sửa; đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] Phần 2: Ca thử sẵn có của P-B95 ca 8, 12 đổi theo bảng này, kể tên ở Bàn giao; ca khác không đổi kỳ vọng.
- [ ] Phần 2: **Người kiểm:** thử trên Windows ở hai cỡ cửa sổ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chương trước, Chương sau ([P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md)).

## Bàn giao

Điền trước khi mở PR.
