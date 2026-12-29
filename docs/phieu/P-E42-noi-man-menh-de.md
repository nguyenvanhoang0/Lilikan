# P-E42 · Màn Mệnh đề trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** tab Mệnh đề, Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Hoàn tác và bộ lọc sửa 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 5, 6. Hai câu cuối theo mô phỏng [#1090](https://github.com/nguyenvanhoang0/Lilikan/pull/1090). Hai mục Nên sửa còn lại của [#1050](https://github.com/nguyenvanhoang0/Lilikan/pull/1050) (TL 29/12 08:15).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E41](P-E41-lenh-tauri-menh-de.md), [P-E50](P-E50-diem-ket-thuc-menh-de.md) ([P-E21](P-E21-man-menh-de.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E42`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-E21-man-menh-de.md` | dòng 31–75 | 31–75 | 1.152 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 42–75 | 42–75 | 360 |

## Mục tiêu

Như Mục tiêu của [P-E21](P-E21-man-menh-de.md) trên kho thật. Đang viết cảnh 20.4, bấm Thêm mệnh đề: cảnh bắt đầu là 20.4 và người có mặt ở cảnh đã được chọn sẵn.

## Phạm vi sửa

`app/src/lib/features/propositions/`, chỗ gắn tab trong Soạn thảo, `app/src/lib/bridge/`, `app/tests/`; lõi: một phương thức đọc «hồ sơ có mặt ở cảnh» ở `timeline.v1` (phiếu cho phép).

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Bỏ bảng tính sẵn: bảng, gợi ý đóng đọc từ lõi sau mỗi lượt ghi. Giữ hàng, cột đang chọn và chỗ cuộn.
- Bật tắt lượt được ở mọi lượt, qua `prop_turn_hidden_set`.
- Hoàn tác đóng, mở, giữ đóng: giữ trạng thái đọc được trước thao tác, theo Hợp đồng của P-E41.
- Hai vai «biết đúng», «tin sai» của câu lọc cần [P-K10](P-K10-loc-menh-de-theo-nguoi-biet.md): chưa có thì ẩn hai lựa chọn đó.
- Câu «giả vờ, trong lòng không đổi» (`causeText` ở `labels.ts`) chỉ dùng khi lượt là **giả vờ**: người giả vờ rồi thấy bằng chứng thì điều hiện ra đổi mà điều tin không đổi, nay lượt bằng chứng cũng bị ghi câu đó (duyệt PR #1050).
- **Đáp án trùng tên:** gõ «lan» rồi chọn «Lan» từ Từ Wiki nay ra hai đáp án. `pickWiki`, `wikiAnswers` so tên không phân biệt hoa thường, như lúc gõ.
- **Hoàn tác đúng một thao tác:** bản mẫu trả về cả trạng thái trước, nên làm thêm việc khác rồi bấm Hoàn tác thì mất luôn việc sau. Kho thật hoàn tác bằng lệnh của đúng thao tác đó; thao tác mới thì thay thông báo cũ.
- Người có mặt chỉ là gợi ý; cảnh chưa ghi ai thì để trống, không đoán từ bản văn.
- **Trùng câu hỏi:** mọi `conflict.state` của M6 đều mang một ID ở `detail`. Chỉ mở mệnh đề ở `detail` khi ID đó khác `op_id` và khác ID lượt vừa gửi.
- Mệnh đề ở trang Lưu trữ có nút Khôi phục, gọi `prop_restore` (`vault_restore` không nhận loại này).
- Lượt mất cảnh hiện ở dải riêng, gắn lại hoặc ẩn.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 1.000 mệnh đề.
- **Ngoài miền:** như [P-E21](P-E21-man-menh-de.md).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Thêm một lượt, tắt lượt 7, bấm Hoàn tác của lượt thêm: lượt 7 vẫn tắt.
- [ ] Lưu trữ Chương chứa chỗ đóng: dải cần mở lại hiện «Chọn chỗ đóng khác»; chọn xong dải mất.
- [ ] Đi hết Mục tiêu qua lệnh thật.
- [ ] Dời Chương ở màn khác rồi quay lại: cột theo thứ tự mới.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Ô Mệnh đề ở cột công cụ Soạn thảo.

## Bàn giao

Điền trước khi mở PR.
