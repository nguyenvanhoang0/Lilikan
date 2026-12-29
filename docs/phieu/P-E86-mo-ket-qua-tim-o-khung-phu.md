# P-E86 · Mở kết quả Tìm kiếm cạnh Chương đang viết khi đủ chỗ

- **Tạo lúc** 2026-12-29 19:30 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, Soạn thảo nhiều khung.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 19:11: «mở ở khung phụ linh hoạt», trả lời câu 1 của [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md). Thay ca 8 và ca 12 của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) cho đường mở từ Tìm kiếm.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E81](P-E81-tro-lai-dung-cho-dang-viet.md); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E86`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 418–446 | 418–446 | 82 |
| 2 | `app/src/app/App.svelte` | dòng 853–880 | 853–880 | 123 |
| 3 | `app/src/app/DocPane.svelte` | dòng 298–372 | 298–372 | 336 |
| 4 | `app/src/app/DocPane.svelte` | dòng 568–600 | 568–600 | 73 |
| 5 | `app/src/app/StudioPage.svelte` | dòng 924–955 | 924–955 | 164 |
| 6 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 335–360 | 335–360 | 138 |
| 7 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 500–585 | 500–585 | 418 |

## Mục tiêu

Đang viết Chương 80, tác giả tìm «mắt Hạnh» rồi mở đoạn khớp ở Chương 12. Cửa sổ rộng: Chương 12 nằm ở khung phụ, chỉ đọc, đúng đoạn khớp; Chương 80 còn nguyên bên cạnh, bấm vào là gõ tiếp. Cửa sổ hẹp: Chương 12 thay chỗ như nay, có lối về Chương 80. Nay kết quả luôn thay Chương đang viết.

## Bất biến

1. **Không hỏi:** app tự chọn chỗ theo bảng dưới, không bật hộp «không đủ chỗ».
2. Chương đang viết không mất khung, con trỏ, chỗ cuộn hay quyền sửa khi kết quả mở được ở khung phụ.
3. Khung mở từ Tìm kiếm **chỉ đọc**; muốn sửa thì bấm «Sửa ở đây» như mọi khung phụ. Vì vậy điểm Viết tiếp không đổi khi chỉ xem.
4. Không khung nào còn chữ chưa lưu bị thay trước khi lưu xong.

## Chọn chỗ

| # | Đang có | Mở ở |
|---|---|---|
| 1 | Chưa có tài liệu nào đang viết trong lần mở app này | khung Chính, sửa được, như nay |
| 2 | Kết quả thuộc đúng Chương đang viết | khung đang viết, tới đoạn khớp; con trỏ cũ có lối về |
| 3 | Chương đó đã mở ở một khung | khung đó |
| 4 | Có khung phụ do Tìm kiếm mở trước đó, chưa bật quyền sửa | thay ngay tại khung đó |
| 5 | Một khung, đủ chỗ cho Hai cột | Hai cột, khung phụ bên phải |
| 6 | Nhiều khung, còn ô trống | ô trống |
| 7 | Nhiều khung, hết ô, có khung phụ chỉ đọc | khung phụ chỉ đọc dùng lâu nhất |
| 8 | Không đủ chỗ, hoặc mọi khung phụ đang sửa | khung Chính như nay, kèm «← Về Chương 80 đang viết» của [P-E81](P-E81-tro-lai-dung-cho-dang-viet.md) |

## Bảng ca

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

## Phạm vi sửa

`app/src/app/App.svelte`, `StudioPage.svelte`, `DocPane.svelte`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/search/` nếu cần, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Dùng `planFrame`, `openFrame` sẵn có; kết quả «hỏi» của `planFrame` đi vào hàng 7 hoặc 8 thay vì bật hộp. Đường mở khác giữ cách hỏi như nay.
- `searchOpening` đi theo **khung**, không theo khung Chính.
- Địa chỉ vẫn là bản chính; mở kết quả ở khung phụ không thêm mục lịch sử của Chương 12, và Lùi về trang Tìm kiếm giữ kết quả.
- Bản thiết kế M06 chưa vẽ: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** chọn trong Cài đặt nơi mở; xem kết quả ngay trong trang Tìm kiếm (đã có xem nhanh); kết quả là Wiki hay ý tưởng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 (hàng 4 đến 7), 2, 5 đỏ trước khi sửa; đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] Ca thử sẵn có của P-B95 ca 8, 12 đổi theo bảng này, kể tên ở Bàn giao; ca khác không đổi kỳ vọng.
- [ ] **Người kiểm:** thử trên Windows ở hai cỡ cửa sổ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mở nhiều kết quả cùng lúc.

## Bàn giao

Điền trước khi mở PR.
