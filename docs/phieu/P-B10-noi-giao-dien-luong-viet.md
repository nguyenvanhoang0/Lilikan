# P-B10 · Nối giao diện luồng viết: Thư viện → viết → lưu → đóng → Viết tiếp

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B05](P-B05-dau-luong-viet.md), [P-A13](P-A13-chuong-tra-doc-id.md), [P-C09](P-C09-sinh-tham-so-ts.md) · **Mở khóa** —

## Mục tiêu

Tác giả dùng được luồng viết thật trên app: từ Thư viện tạo Truyện, Chương, gõ, tự lưu, đóng app, mở lại vào đúng chỗ. Phiếu nhận phần giao diện tách từ P-B05 ngày 07/12 ([Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6), dùng adapter Tauri và vòng tự lưu của P-B05.

## Đọc

- P-B05 mục Bàn giao (B05-R1 đến R4) và [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6
- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4 dòng bước 4
- [05](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) §2.2 dòng SD-02, §2.5 dòng HP-01; [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.5 hai dòng tương ứng
- [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) "Mở tài liệu và Viết tiếp"
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`app/src/app/` (tuyến Studio, chọn adapter thật), `app/src/lib/features/library/`, `app/src/lib/workspace/`, `app/src/lib/bridge/`, `app/tests/`

## Hợp đồng

Dùng lệnh đã có; không thêm lệnh. Trang Thư viện gõ kiểu theo giao diện đọc hẹp ở `features/library`, không bịa trường thiếu (B05-Q6). `workspace_key` của Viết tiếp là nhãn cửa sổ, v0 là `main` (B05-Q7).

## Dữ liệu

Không ghi bảng trực tiếp; mọi ghi đi qua lệnh lõi.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; cửa sổ từ 760 px.
- Ngoài miền: như P-B05.

## Tiến độ

- [ ] B05-R1: adapter Thư viện thật trong Tauri (`isTauri()`), mẫu trên trình duyệt; nút Truyện mới, Chương mới; mở Chương cũ qua `doc_id` (P-A13)
- [ ] B05-R2: Studio mở Doc bằng `DocEditor`, nối `Autosave`; chốt `session_end` khi đổi đích, rời trang, `onCloseRequested`; ghi `ed_resume_set` cho Doc và Space (`{paragraph_id, offset}` UTF-16)
- [ ] B05-R3: khởi động gọi `vault_open` rồi `ed_resume_get(space)`; có điểm thì vào Studio, không thì vào Thư viện
- [ ] B05-R4: báo `first_window`, `library_ready`, `resume_editable` và mẫu SD-02 qua `cfg_diag_mark`
- [ ] Nhịp lưu đọc từ tham số sinh (P-C09), bỏ hằng tạm
- [ ] ~~Nối bộ ghi phiên~~ → chuyển [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md) (07/12, B10-Q1). Mô tả cũ: (nhật ký, 17 §6.6, Bàn giao P-C03): tín hiệu gõ và đổi Doc; cờ ghi là giá trị hiệu lực theo từng đích do N6 trả; vòng đời theo mở, đóng kho; ca tắt M8 vẫn ghi (chuyển từ Miền hỗ trợ P-B05, duyệt #69 vòng 1)
- [ ] ~~Lưu trạng thái khung~~ → chuyển P-B12 (07/12, B10-Q2). Mô tả cũ: `local_panes` theo Bàn giao P-A09 và quyết định A09-Q2, giữ đường dự phòng Viết tiếp (duyệt #69 vòng 1)

## Nghiệm thu

- [ ] Bộ thử Playwright với adapter mẫu: tạo Truyện, Chương, gõ, chờ nhịp lưu, tải lại trang, vào đúng Doc và vị trí
- [ ] **Người kiểm:** trên Windows tạo Truyện, Chương, gõ, đóng app, mở lại vào đúng chỗ
- [ ] **Người kiểm:** tắt tiến trình bằng Task Manager giữa lúc gõ, mở lại chỉ mất phần chưa qua nhịp lưu
- [ ] SD-02, HP-01 có dòng đúng trong `diagnostics.sqlite3` sau một vòng mở, viết, đóng, mở lại
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Bất biến kết phiên (07/12, sau duyệt vòng 1 #81)

Theo 17 §5.2, khối "Bất biến kết phiên". Bảng ca bắt buộc: {đổi Chương, rời trang, đóng cửa sổ} × {lưu thành công, lỗi có thể thử, IPC chậm} × {gõ trong lúc chốt}, cùng các ca C3–C5, C7 của duyệt vòng 1.

## Không làm

Không sao lưu, tìm kiếm, màn Lịch sử phiên bản.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
