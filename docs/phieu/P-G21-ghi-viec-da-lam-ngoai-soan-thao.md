# P-G21 · Ghi việc đã làm ngoài Soạn thảo: dàn ý, tra tư liệu, viết trên giấy

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-111 phần ghi tay. Bảng `journey_manual_entries` có sẵn và đã được cộng vào phút, chưa lệnh nào ghi. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 8. TL sửa 1/1 theo mô phỏng [#1832](https://github.com/nguyenvanhoang0/Lilikan/pull/1832). TL sửa 1/1 theo mô phỏng [#1845](https://github.com/nguyenvanhoang0/Lilikan/pull/1845). TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md). [đối chiếu mục đích 2/1 13:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1312-ban-dich.md), MD-435. TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md). Chủ dự án chốt 2/1 17:16. (câu 66)

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX, Hợp đồng · **Mô phỏng** #1845 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F49](P-F49-hanh-trinh-viet-quay-lai-sau-khi-nghi.md); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G21`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 360–410 | 360–410 | 212 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 180–300 | 180–300 | 341 |
| 3 | `app/src/lib/features/journey/SessionList.svelte` | dòng 1–195 | 1–195 | 484 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1114–1126 | 1114–1126 | 217 |
| 5 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 55–68 | 55–68 | 58 |
| 6 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 112–158 | 112–158 | 195 |
| 7 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 180–220 | 180–220 | 119 |
| 8 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 380–470 | 380–470 | 196 |
| 9 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 20–45 | 20–45 | 152 |
| 10 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 260–290 | 260–290 | 116 |
| 11 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 225–270 | 225–270 | 121 |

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
| 3 | Ngày tương lai (theo múi giờ của máy lúc ghi); quá 24 giờ trong **một bản ghi**; số âm | `input.invalid`, nêu trường. Để trống số phút thì lưu 0 và màn hiện như ghi chú của ngày, không hiện «0 phút»; **gõ** 0 thì ô nhập báo, lõi vẫn nhận 0 |
| 4 | Sửa, xóa, Hoàn tác xóa | số liệu và mục tiêu theo phút đổi theo; xóa là xóa hẳn, Hoàn tác tạo lại đúng dòng cũ, cùng mã |
| 5 | Ngày tắt ghi nhật ký có bản ghi tay | có phút thì «Đo một phần», cộng vào cả Sản lượng lẫn mục tiêu theo phút; chỉ có ghi chú thì vẫn «Chưa đo». Từ P-F51 lõi đã trả `PartiallyUnmeasured` và giữ số phút: **không đổi lại**, chỉ thêm ca thử |
| 5b | Ngày đã xóa nhật ký ([P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md)) mà ghi tay bù 90 phút | hiện 90 phút, «Đo một phần», không nói «tắt ghi» |
| 9 | Gõ 300 tiếng ở bản gốc và 900 từ ở bản tiếng Anh: Sản lượng của Truyện ghi 1.200 (MD-435) | có dòng «Trong đó 900 từ ở bản dịch», theo khuôn dòng của hồ sơ Wiki, ở cả Thư viện, Truyện, Quyển; ngày không có thì không hiện dòng. Mục tiêu giữ như nay ở phiếu này; việc chọn có tính bản dịch hay không làm sau beta (câu 66) |
| 6 | Xóa vĩnh viễn Truyện | bản ghi tay của Truyện ở lại nhật ký, như phiên viết; không hiện tên Truyện đã xóa |
| 7 | Sao lưu, phục hồi | theo công tắc đưa nhật ký vào bản sao lưu |
| 8 | Gửi lại cùng `op_id`; kho chỉ đọc | một hàng; mờ kèm lý do |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/`, `src-tauri/src/journey.rs`, `main.rs` và bộ thử; `lenh_nen_v0.toml` (bốn lệnh ở Hợp đồng, mô tả `jour_output_get`; phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/journey/`, `app/src/lib/features/journey/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh; `danh_muc_ma.toml` (**một** mã loại việc chung cho việc ngoài Soạn thảo, phiếu cho phép). Không migration.

## Hợp đồng

- Ca 9: bản dịch là bài đang giữ vai `translation` của một Chương (`chapter_docs.role_code`) **lúc đọc**; nhật ký chỉ ghi mã bài. Bản dịch của bản thảo rời chưa tính, màn nói rõ.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt (`lam-tu-dong.md` §4).**
- **Bốn lệnh:** `jour_manual_list`, `jour_manual_create` (`op_id` là mã dòng), `jour_manual_update`, `jour_manual_delete`.
- Hộp nhập không hỏi loại việc: cột loại việc bắt buộc nên ghi mã chung `off_editor`.
- Lệnh tạo, sửa nhận `tz_offset_min` để lõi kiểm ngày tương lai. Hoàn tác xóa giữ giờ tạo cũ. Mã `off_editor` ở bảng mới `[work_kind]` của `danh_muc_ma.toml`.
- Bản ghi tay xếp lẫn theo ngày với phiên, có nhãn «Ghi tay».
- Nút đứng cạnh Kỳ ở mục Phiên; A26 chưa vẽ: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** bấm giờ; nhắc ghi.

## Tiến độ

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
