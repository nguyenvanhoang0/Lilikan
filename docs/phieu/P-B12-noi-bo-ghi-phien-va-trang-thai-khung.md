# P-B12 · Nối bộ ghi phiên và trạng thái khung qua adapter

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Bộ ghi phiên (nhật ký) nhận tín hiệu gõ và đổi Doc từ luồng viết thật, kể cả khi tắt Hành trình viết (M8); trạng thái khung (`local_panes`) được ghi để Viết tiếp cấp không gian có đường dự phòng đúng 09; SD-02 phân biệt được điểm lấy từ khung dự phòng. Tách từ P-B10 ngày 07/12 sau duyệt vòng 1 PR #81 (câu hỏi B10-Q1, B10-Q2 và phần dự phòng của B10-Q7), vì cần sửa `src-tauri/` và N3, ngoài làn giao diện của P-B10.

## Quyết định 07/12 sau duyệt vòng 1 (PR #86)

- **Thu hẹp:** quãng viết, cụm gõ và số đếm cần tín hiệu thao tác của editor, chuyển sang [P-B14](P-B14-tin-hieu-thao-tac-editor-cho-nhat-ky.md) (C1, B12-Q2/Q3). P-B12 **không ghi quãng và dòng đếm suy từ sự kiện lưu**; chỉ ghi phiên (sử dụng, viết) và khoảng chưa đo. Nghiệm thu 1 đọc là "phiên và khoảng chưa đo đúng, kể cả khi M8 tắt; không có quãng hay dòng đếm".
- **Mở kho:** gửi `observe_recording_setting` cho mọi phạm vi đang tắt ghi ngay tại mốc mở kho (C2, Bàn giao P-C03; 17 §6.6 bất biến 3).
- **Ranh giới đồng hồ và ngủ máy (C3, C03-1):** adapter gửi `tick` mỗi `[phien] nhip_quan_sat`; giữa hai tick liên tiếp, nếu `|ΔUTC − Δđơn điệu|` vượt `[phien] lech_ranh_gioi` thì gửi tín hiệu ranh giới (khép phiên tại mốc hoạt động cuối đã biết, phiên mới từ hoạt động sau; mục này đã được thay ở khối vòng 2). Khoảng chưa đo vẫn tính theo đồng hồ đơn điệu như cũ.
- **Doc dự phòng (C4):** khi điểm đã lưu gặp `notfound.archived` hoặc `notfound.object`, N3 tra Doc dự phòng ở khung chính trước khi trả rỗng, giữ mã lý do của điểm (A09-Q2); lỗi khác giữ nguyên.
- **Phạm vi sửa (B12-Q6):** chấp nhận thêm ghi `local_panes` và `Editor::doc_scope` trong N3, `sample-commands.ts`, và khai `chrono` ở workspace.

## Quyết định 07/12 sau duyệt vòng 2 (PR #86)

- **Phiên viết sang P-B14 (B12-Q7):** phiên viết cũng xác định từ thao tác soạn thảo (17 §6.6) và API N6 gắn việc mở phiên viết với ghi dòng đếm, nên chuyển cùng quãng và dòng đếm sang P-B14. Câu "chỉ ghi phiên (sử dụng, viết)" ở khối vòng 1 sửa thành: P-B12 ghi **phiên sử dụng, khoảng chưa đo và ranh giới**; không ghi phiên viết, quãng hay dòng đếm; không sửa N6. Nghiệm thu 1 đọc là "phiên sử dụng và khoảng chưa đo đúng, kể cả khi M8 tắt".
- **C3, thiết kế lại (thay mục Ranh giới ở khối vòng 1):** đồng hồ đơn điệu của Windows (QPC) chạy cả lúc ngủ, nên chỉ so ΔUTC với Δđơn điệu không phát hiện được ngủ máy. Giữa hai tick liên tiếp, adapter gửi tín hiệu ranh giới khi:
  - (a) `|ΔUTC − Δđơn điệu|` > `[phien] lech_ranh_gioi` → lý do `clock_changed`;
  - (b) `Δđơn điệu` > `nhip_quan_sat + lech_ranh_gioi` (luồng tick không chạy: ngủ máy hoặc tiến trình bị treo) → lý do `sleep`.
  Ranh giới khép phiên tại **mốc hoạt động cuối đã biết** (17 §6.6), phiên mới mở từ hoạt động sau; tick chỉ dùng để phát hiện ranh giới, không phải mốc hoạt động (sửa câu chữ 07/12 sau duyệt vòng 3: bản trước ghi nhầm "mốc quan sát hợp lệ cuối"). Khoảng chưa đo vẫn tính theo đồng hồ đơn điệu. Máy quá tải làm tick trễ quá ngưỡng có thể tạo ranh giới thừa; chấp nhận trong khi tham số ở trạng thái thử. Đây cũng là câu trả lời B12-Q8.
- **C5:** lượt gửi lại cùng `op_id` không phải hoạt động mới; adapter nhớ `op_id` đã báo nhật ký và không báo lại.
- **B12-Q9:** giữ cách adapter ghép các lệnh đọc có sẵn qua N2/N6 để lấy phạm vi tắt ghi (K7); lệnh đọc danh sách ở N6 chỉ làm khi đo thấy mở kho chậm.
- **Vòng 3 là vòng cuối trước Dừng vá**, chỉ xét C3 và C5. Ca bắt buộc: ngủ Windows (ΔUTC = Δđơn điệu = 60.000 ms giữa hai tick → hai phiên sử dụng); chỉnh đồng hồ tới; có tick hợp lệ sau hoạt động cuối rồi ngủ → phiên cũ khép tại hoạt động cuối; gửi lại cùng `op_id` (cùng revision, mốc kết phiên không đổi).

## Đọc

- P-B10 Bàn giao; P-C03 Nghiệm thu, Bàn giao; P-A09 Bàn giao (A09-Q2, A09-Q3)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.5 (SD-02), §6.6 (bộ ghi phiên)
- [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) "Mở tài liệu và Viết tiếp" (Viết tiếp ở cấp không gian, quyết định 06/12)
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2; DDL và sổ chủ sở hữu của `local_panes`

## Phạm vi sửa

`src-tauri/src/`, `crates/lilikan-core/src/foundation/n3_*/` (chỉ phần tín hiệu nguồn điểm của `ed_resume_get`), `app/src/lib/workspace/`, `app/src/app/`, `app/tests/`, kiểu TS sinh lại. Thêm hay đổi lệnh: qua `lenh_nen_v0.toml` trong cùng PR, ghi lý do.

## Tiến độ

- [ ] Nối bộ ghi phiên: tín hiệu gõ và đổi Doc; cờ ghi là giá trị hiệu lực theo từng đích do N6 trả; vòng đời theo mở, đóng kho; ca tắt M8 vẫn ghi (17 §6.6)
- [ ] Ghi trạng thái khung `local_panes` khi mở, đổi Doc ở khung chính (theo A09-Q2)
- [ ] `ed_resume_get(space)` trả tín hiệu nguồn của điểm (điểm đã lưu hay Doc dự phòng từ khung); giao diện dùng tín hiệu này cho cờ dự phòng của SD-02 thay `reason !== null`

## Nghiệm thu

- [ ] Gõ ở hai Doc rồi đóng kho: nhật ký có phiên và quãng đúng, kể cả khi M8 tắt
- [ ] Xóa điểm Viết tiếp cấp không gian, khởi động: mở Doc ở khung chính theo `local_panes`, SD-02 ghi lượt dự phòng
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi bất biến kết phiên của P-B10, không thêm nút "Trở lại vùng viết" hay phép đo thủ công (B10-Q7).

## Bàn giao

(chưa có)
