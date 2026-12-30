# P-F50 · Tắt được việc ghi giờ viết, và app nói rõ đang ghi hay không

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, Bộ công cụ, Hành trình viết.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-113. `journal.enabled` mặc định bật, lõi nghe đúng khóa này, chưa màn nào ghi nó.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E04](P-E04-noi-bo-cong-cu.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F50`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/journal.rs` | dòng 340–440 | 340–440 | 326 |
| 2 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 1–60 | 1–60 | 206 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 138–156 | 138–156 | 134 |
| 4 | `docs/phieu/P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md` | dòng 40–80 | 40–80 | 849 |

## Mục tiêu

Không thích bị đếm giờ: Cài đặt › Dữ liệu › «Ghi hoạt động trên máy», tắt. Từ đó không phiên, không phút nào được ghi; chữ vẫn lưu như thường. Hành trình viết nói «Đang tắt ghi từ 30/12» kèm lối bật lại. Nay không có chỗ nào tắt, và tắt công cụ thì app vẫn ghi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, đang mở một Chương để viết | phiên đang mở khép tại lúc tắt; gõ tiếp không ghi |
| 2 | Bật lại | ghi từ lúc bật; khoảng giữa là «Chưa đo» |
| 3 | Đặt riêng cho một Truyện, một Quyển | theo thiết lập gần nhất như lõi đã có; ô ghi «Theo Thư viện» khi chưa đặt riêng |
| 4 | Tắt «Mục tiêu, phiên viết» ở Bộ công cụ | hộp nói «Nhật ký vẫn được ghi. Tắt ghi ở Cài đặt › Dữ liệu.» kèm lối tới đó |
| 5 | Đang tắt ghi mà có mục tiêu viết | mục tiêu nói vì sao số không chạy, không ghi 0 như chưa viết |
| 6 | Kho chỉ đọc; lưu thiết lập lỗi | mờ kèm lý do; ô về giá trị cũ, báo tại chỗ |

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/journey/`, `app/src/lib/features/toolset/` (một câu), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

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

- [ ] Mọi ca của Bảng ca; ca 1, 2 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách ghi của N6.

## Bàn giao

Điền trước khi mở PR.
