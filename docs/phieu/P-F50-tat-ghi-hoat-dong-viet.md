# P-F50 · Tắt được việc ghi giờ viết, và app nói rõ đang ghi hay không

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, Bộ công cụ, Hành trình viết.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-113. `journal.enabled` mặc định bật, lõi nghe đúng khóa này, chưa màn nào ghi nó. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 4, 5, 13.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E04](P-E04-noi-bo-cong-cu.md) đã gộp #1246); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F50`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/journal.rs` | dòng 340–440 | 340–440 | 326 |
| 2 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 1–55 | 1–55 | 193 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 138–156 | 138–156 | 134 |
| 4 | `docs/phieu/P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md` | dòng 40–80 | 40–80 | 849 |

## Mục tiêu

Không thích bị đếm giờ: Cài đặt › Dữ liệu › «Ghi hoạt động trên máy», tắt. Từ đó không phiên, không phút nào được ghi; chữ vẫn lưu như thường. Hành trình viết nói «Đang tắt ghi» kèm lối bật lại. Nay không có chỗ nào tắt, và tắt công cụ thì app vẫn ghi.

## Bất biến

1. Từ lúc tắt không thêm phiên, quãng hay phút nào vào nhật ký của phạm vi đã tắt.
2. Khoảng tắt đọc ra là «Chưa đo», không bao giờ là 0; khoảng có ghi không bao giờ thành «Chưa đo».
3. Tắt, bật không chạm chữ, lượt lưu và nhật ký đã có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, đang mở một Chương để viết | phiên đang mở khép tại lúc tắt; gõ tiếp không ghi |
| 1b | Tắt ở Cài đặt rồi không mở Chương nào nữa | phiên vẫn khép tại lúc tắt, có khoảng «Chưa đo»; nay phiên mở tới khi rảnh 15 phút |
| 2 | Bật lại | ghi từ lúc bật; khoảng giữa là «Chưa đo» |
| 3 | Thư viện đang bật, **tắt** riêng cho một Truyện, một Quyển; rồi chọn lại «Theo Thư viện» | ghi theo thiết lập gần nhất; chọn lại thì khoảng tắt khép ngay lúc đó |
| 3b | Thư viện đang tắt | ô riêng ở Truyện, Quyển mờ, kèm «Bật ở Thư viện trước»: phần đọc của lõi coi khoảng tắt của Thư viện phủ mọi Truyện, nên bật riêng sẽ cho số sai |
| 4 | Tắt «Mục tiêu, phiên viết» ở Bộ công cụ | hộp nói «Nhật ký vẫn được ghi. Tắt ghi ở Cài đặt › Dữ liệu.» kèm lối tới đó |
| 5 | Đang tắt ghi mà có mục tiêu viết | mục tiêu nói vì sao số không chạy, không ghi 0 như chưa viết |
| 6 | Kho chỉ đọc; lưu thiết lập lỗi | mờ kèm lý do; ô về giá trị cũ, báo tại chỗ |

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/journey/`, `app/src/lib/features/toolset/` (một câu), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `src-tauri/src/configuration.rs`, `src-tauri/src/journal.rs` và bộ thử; `m08_journey/` chỉ khi thiếu hàm khép khoảng của một phạm vi. Không lệnh mới, không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Lưu `journal.enabled` xong thì adapter báo cho bộ ghi phiên, đúng phạm vi vừa đổi; nay bộ ghi chỉ biết khi có Chương được mở sau đó.
- Bản đầu không ghi ngày bắt đầu tắt: mỗi lần mở kho tạo một khoảng tắt mới, lấy khoảng cuối sẽ ra ngày mở app.
- **Bật riêng** khi Thư viện tắt: cần phiếu lõi sửa cách đọc khoảng tắt, để sau.
- Dùng lệnh đọc, ghi thiết lập sẵn có; công tắc theo [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md).
- Nhật ký không rời máy, trừ khi tác giả bật đưa vào bản sao lưu: câu dưới công tắc nói đúng điều đó.
- **Xóa toàn bộ nhật ký:** chờ chủ dự án (Kế hoạch đợt 5 và 6, mục 4). Xuất nhật ký để sau bản đầu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** «Thống kê sử dụng».

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca 1, 1b, 3 đỏ trước khi sửa, chạy qua lệnh thật.
- [ ] Mọi ca của Bảng ca; ca 1, 2 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách ghi của N6.

## Bàn giao

Điền trước khi mở PR.
