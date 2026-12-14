# P-T05 · Thiết kế trên canvas: sao lưu, phục hồi, nhập gói và xuất

- **Tạo lúc** 2026-12-14 08:50 (UTC+07:00)
- **Ảnh hưởng đến** [docs/thiet-ke](../thiet-ke/README.md) (bảng mới được chép về sau khi chốt), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (dữ liệu màn cần từ lệnh), `app/src/lib/i18n/vi.json` (chữ giao diện TL chép), [trang Phiếu việc](README.md).
- **Bản sửa của** bản đầu cùng ngày 08:50 (rút gọn 14/12 09:00: bỏ Tìm toàn kho sang [P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md), gom lỗi vào một bảng, bỏ bớt thủ tục).

- **Làn** TL · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** san_sang · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** —; **Mở khóa** việc viết và giao P-B26 (màn sao lưu, nhập, xuất, còn là dự kiến), nút «Chỉ chỗ mới…» ở màn 4c của [P-B22](P-B22-man-chua-mo-kho-theo-a19.md), sau đó P-B28

## Mục lục đọc

**3 mục · khoảng 1.300 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T05`. Tài khoản làm đã nắm canvas nên đọc thêm theo nhu cầu.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 628–645 | 725 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 30–42 | 30–42 | 386 |
| 3 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | 4 · Dữ liệu và trợ giúp | 63–68 | 153 |

## Mục tiêu

Vẽ trên canvas gốc các màn mà phiếu nối giao diện (P-B26) và nút «Chỉ chỗ mới…» của P-B22 đang chờ, để dựng đúng thiết kế thay vì đoán. Hiện canvas chưa có bảng sao lưu, nhập gói hay xuất; F5 ghi các việc này là «Chưa có», «Toast» hoặc «Bảng riêng». Kiểm bằng: bảng `A20` có đủ các màn dưới đây và một bảng lỗi.

## Việc cần vẽ

Một bảng mới `A20` trên canvas, theo `He-thiet-ke` (token, Sáng và Tối tự có, nhóm chọn đơn trên 3 mục dùng dropdown). Bảy màn có bố cục riêng:

1. **Thẻ «Kho và sao lưu»** trong Cài đặt › Dữ liệu (mở rộng mục đã có ở P10b): gói hoàn chỉnh gần nhất, độ phủ theo phạm vi (Toàn Thư viện, từng Truyện), `backup_state` (`up_to_date`, `pending`, `running`, `failed`), Sao lưu ngay, Đổi nơi lưu, Thử lại.
2. **Phục hồi Toàn Thư viện**: chọn thế hệ, tóm tắt, kết quả «kho mới đã thêm vào danh sách chọn kho», không ghi đè kho đang mở.
3. **Màn 4c của P-B22, thêm hai đường**: «Chỉ chỗ mới…» (chọn thư mục; `vault.id_mismatch` «thư mục này thuộc kho khác») và «Dựng lại bộ tệp từ bản làm việc». Giữ chữ và nút đã có.
4. **Nhập gói, xem trước** (chưa ghi): phạm vi, mốc, đích thiếu, số mục mới và trùng.
5. **Nhập gói, quyết định mục trùng** theo `import_decision` (`reuse`, `keep_local`, `take_incoming`, `copy`), có mặc định và «áp cho tất cả»; kèm trạng thái «không có gì mới». Nhập .docx, .md theo F8 mục 6, không vẽ lại.
6. **Xuất Markdown, chọn phạm vi** (Chương, Quyển, Truyện), thư mục đích, bản chính tại một mốc nếu có.
7. **Thẻ việc nền dùng chung** cho sao lưu, phục hồi, nhập và xuất: tiến độ (`vault_job_status`), Hủy (`op.cancelled`), kết quả, Mở thư mục.

**Một bảng lỗi** thay cho từng màn lỗi: mỗi mã một dòng gồm câu chữ (lấy từ `loi.toml`) và nút làm tiếp. Gồm `io.disk_full`, `op.timeout` (`share_violation`), `target_lost`, `path_rejected`, `io.permission`, thư mục đồng bộ đám mây (chỉ cảnh báo, MHT-09), `vault.format_newer`, `io.unreadable` (nêu số ảnh thiếu), `conflict.state`, `io.legacy_encoding`, `vault.id_mismatch`, và «tên tệp xuất bị rút gọn» (một dòng, không phải lỗi).

**Một bảng đối chiếu dữ liệu** ở cuối: chữ hay số trên màn ↔ trường của lệnh nào. Màn cần dữ liệu mà lệnh chưa trả (giờ của thế hệ, số Truyện, tên mục trùng…) thì ghi dòng **Cần chốt** kèm đề xuất hẹp nhất; không tự thêm trường, không dừng chờ trả lời.

## Phạm vi sửa

Canvas gốc (bảng `A20` và `canvas.json`). Chép về `docs/thiet-ke/`, `README` thiết kế, A0, F5 và `vi.json` là việc của TL sau khi chốt. Không chạm `app/src`, `src-tauri/`, `crates/`.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu hay schema; không thêm mã lỗi.

## Tiến độ

- [ ] Màn 1–3 (sao lưu, phục hồi, 4c)
- [ ] Màn 4–7 (nhập, xuất, thẻ việc nền)
- [ ] Bảng lỗi, bảng đối chiếu dữ liệu, Bàn giao

## Nghiệm thu

- [ ] Bảy màn và hai bảng có trên `A20`; màn 4c giữ nguyên chữ và nút đã có.
- [ ] Mọi mã lỗi có một câu và một nút làm tiếp; không có mã mới.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa. AI không tự tick ô này.

## Không làm

Mã giao diện và nối lệnh (P-B26, P-B28); Tìm toàn kho ([P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md)); đổi hợp đồng; xuất DOCX, PDF, EPUB; ổ mạng; đối chiếu A9, A15 cho Wiki linh hoạt; các trang còn trống ở F5.

## Bàn giao

- Phiên bản canvas trước và sau:
- Đã vẽ:
- Dòng Cần chốt:
- Chữ cần chép vào `vi.json`:
