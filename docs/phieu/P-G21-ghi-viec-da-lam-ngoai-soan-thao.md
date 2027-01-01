# P-G21 · Ghi việc đã làm ngoài Soạn thảo: dàn ý, tra tư liệu, viết trên giấy

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-111 phần ghi tay. Bảng `journey_manual_entries` có sẵn và đã được cộng vào phút, chưa lệnh nào ghi. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 8.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F49](P-F49-hanh-trinh-viet-quay-lai-sau-khi-nghi.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G21`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 360–410 | 360–410 | 172 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 180–300 | 180–300 | 341 |
| 3 | `app/src/lib/features/journey/SessionList.svelte` | dòng 1–195 | 1–195 | 484 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1114–1126 | 1114–1126 | 217 |

## Mục tiêu

Ba tối vẽ sơ đồ gia tộc trên giấy. Bấm «Ghi việc đã làm…»: ngày 28/12, 90 phút, «sơ đồ họ Nguyễn». Hành trình viết có hàng đó, Sản lượng cộng 90 phút, không cộng tiếng nào.

## Bất biến

1. Bản ghi tay luôn phân biệt được với phiên app tự ghi, ở màn và ở số liệu.
2. Không bao giờ thành tiếng viết.
3. Sửa, xóa bản ghi tay không chạm phiên nào.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Ghi cho Truyện, cho cả Thư viện | đúng phạm vi khi lọc; việc của bản thảo độc lập ghi ở «Cả Thư viện», vì bảng không nhận phạm vi đó; xem Quyển thì không tính, như nay |
| 3 | Ngày tương lai; 0 phút; quá 24 giờ một ngày | `input.invalid`, nêu trường; để trống số phút thì lưu 0 phút và màn hiện như ghi chú của ngày; **gõ** 0 thì báo lỗi, kiểm ở ô nhập |
| 4 | Sửa, xóa, Hoàn tác xóa | số liệu và mục tiêu theo phút đổi theo |
| 5 | Ngày tắt ghi nhật ký có bản ghi tay | «Đo một phần», theo Phần 2 của P-E34 |
| 6 | Xóa vĩnh viễn Truyện | theo luật nhật ký sẵn có |
| 7 | Sao lưu, phục hồi | theo công tắc đưa nhật ký vào bản sao lưu |
| 8 | Gửi lại cùng `op_id`; kho chỉ đọc | một hàng; mờ kèm lý do |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/`, `src-tauri/src/journey.rs`, `main.rs` và bộ thử; `lenh_nen_v0.toml` (tối đa bốn lệnh, tên nêu ở kế hoạch, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/journey/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh; `danh_muc_ma.toml` (**một** mã loại việc chung cho việc ngoài Soạn thảo, phiếu cho phép). Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt (`lam-tu-dong.md` §4).**
- Hộp nhập không hỏi loại việc: cột loại việc bắt buộc nên ghi mã chung.
- Nút đứng cạnh Kỳ ở mục Phiên; A26 chưa vẽ: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** bấm giờ; nhắc ghi.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách app tự ghi phiên.

## Bàn giao

Điền trước khi mở PR.
