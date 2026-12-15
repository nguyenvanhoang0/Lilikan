# P-T05 · Thiết kế trên canvas: sao lưu, phục hồi, nhập gói và xuất

- **Tạo lúc** 2026-12-14 08:50 (UTC+07:00)
- **Ảnh hưởng đến** [docs/thiet-ke](../thiet-ke/README.md) (bảng mới được chép về sau khi chốt), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (dữ liệu màn cần từ lệnh), `app/src/lib/i18n/vi.json` (chữ giao diện TL chép), [trang Phiếu việc](README.md).
- **Bản sửa của** bản đầu cùng ngày 08:50 (rút gọn 14/12 09:00: bỏ Tìm toàn kho sang [P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md), gom lỗi vào một bảng, bỏ bớt thủ tục).

- **Làn** TL · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** —; **Mở khóa** việc giao [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) (màn sao lưu, phục hồi, 4c, thẻ việc nền; đã viết 15/12, trạng thái cho; màn nhập và xuất chưa có phiếu), nút «Chỉ chỗ mới…» ở màn 4c (nay thuộc P-B26 mục 7; P-B22 đã gộp), sau đó P-B28

## Mục lục đọc

**3 mục · khoảng 1.300 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T05`. Tài khoản làm đã nắm canvas nên đọc thêm theo nhu cầu.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 644–661 | 725 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 30–42 | 30–42 | 397 |
| 3 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | 4 · Dữ liệu và trợ giúp | 63–68 | 153 |

## Mục tiêu

Vẽ trên canvas gốc các màn mà phiếu nối giao diện (P-B26) và nút «Chỉ chỗ mới…» ở màn 4c (P-B26 mục 7) đang chờ, để dựng đúng thiết kế thay vì đoán. Hiện canvas chưa có bảng sao lưu, nhập gói hay xuất; F5 ghi các việc này là «Chưa có», «Toast» hoặc «Bảng riêng». Kiểm bằng: bảng `B4-Cai-dat` (ban đầu tên `A20`, gộp 14/12) có đủ các màn dưới đây và một bảng lỗi.

## Việc cần vẽ

Một bảng `B4-Cai-dat` trên canvas (ban đầu tên `A20`, gộp 14/12), theo `He-thiet-ke` (token, Sáng và Tối tự có, nhóm chọn đơn trên 3 mục dùng dropdown). Bảy màn có bố cục riêng:

1. **Thẻ «Kho và sao lưu»** trong Cài đặt › Dữ liệu (mở rộng mục đã có ở P10b): gói hoàn chỉnh gần nhất, độ phủ theo phạm vi (Toàn Thư viện, từng Truyện), `backup_state` (`up_to_date`, `pending`, `running`, `failed`), Sao lưu ngay, Đổi nơi lưu, Thử lại.
2. **Phục hồi Toàn Thư viện**: chọn thế hệ, tóm tắt, kết quả «kho mới đã thêm vào danh sách chọn kho», không ghi đè kho đang mở.
3. **Màn 4c (P-B22 đã gộp; dựng ở P-B26 mục 7), thêm hai đường**: «Chỉ chỗ mới…» (chọn thư mục; `vault.id_mismatch` «thư mục này thuộc kho khác») và «Dựng lại bộ tệp từ bản làm việc». Giữ chữ và nút đã có.
4. **Nhập gói, xem trước** (chưa ghi): phạm vi, mốc, đích thiếu, số mục mới và trùng.
5. **Nhập gói, quyết định mục trùng** theo `import_decision` (`reuse`, `keep_local`, `take_incoming`, `copy`), có mặc định và «áp cho tất cả»; kèm trạng thái «không có gì mới». Nhập .docx, .md theo F8 mục 6, không vẽ lại.
6. **Xuất Markdown, chọn phạm vi** (Chương, Quyển, Truyện), thư mục đích, bản chính tại một mốc nếu có.
7. **Thẻ việc nền dùng chung** cho sao lưu, phục hồi, nhập và xuất: tiến độ (`vault_job_status`), Hủy (`op.cancelled`), kết quả, Mở thư mục.

**Một bảng lỗi** thay cho từng màn lỗi: mỗi mã một dòng gồm câu chữ (lấy từ `loi.toml`) và nút làm tiếp. Gồm `io.disk_full`, `op.timeout` (`share_violation`), `target_lost`, `path_rejected`, `io.permission`, thư mục đồng bộ đám mây (chỉ cảnh báo, MHT-09), `vault.format_newer`, `io.unreadable` (nêu số ảnh thiếu), `conflict.state`, `io.legacy_encoding`, `vault.id_mismatch`, và «tên tệp xuất bị rút gọn» (một dòng, không phải lỗi).

**Một bảng đối chiếu dữ liệu** ở cuối: chữ hay số trên màn ↔ trường của lệnh nào. Màn cần dữ liệu mà lệnh chưa trả (giờ của thế hệ, số Truyện, tên mục trùng…) thì ghi dòng **Cần chốt** kèm đề xuất hẹp nhất; không tự thêm trường, không dừng chờ trả lời.

## Phạm vi sửa

Canvas gốc (bảng `B4-Cai-dat` và `canvas.json`). Chép về `docs/thiet-ke/`, `README` thiết kế, A0, F5 và `vi.json` là việc của TL sau khi chốt. Không chạm `app/src`, `src-tauri/`, `crates/`.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu hay schema; không thêm mã lỗi.

## Tiến độ

- [x] Màn 1–3 (sao lưu, phục hồi, 4c)
- [x] Màn 4–7 (nhập, xuất, thẻ việc nền)
- [x] Bảng lỗi, bảng đối chiếu dữ liệu, Bàn giao

## Nghiệm thu

- [x] Bảy màn và hai bảng có trên canvas (`A20` đã gộp vào `B4-Cai-dat`, quyết định 14/12); màn 4c giữ nguyên chữ và nút đã có.
- [x] Mọi mã lỗi có một câu và một nút làm tiếp; không có mã mới.
- [x] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa. Chủ dự án chốt 15/12 16:17; AI ghi lại lời chốt, không tự quyết.

## Không làm

Mã giao diện và nối lệnh (P-B26, P-B28); Tìm toàn kho ([P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md)); đổi hợp đồng; xuất DOCX, PDF, EPUB; ổ mạng; đối chiếu A9, A15 cho Wiki linh hoạt; các trang còn trống ở F5.

## Bàn giao

- **Phiên bản canvas trước và sau:** `1797318727-f84a` (B4 vẽ 14/12, gộp `A20`) → `1797322120-7a24` (TL rà 15/12 chiều).
- **Đã vẽ:** bảng `B4-Cai-dat` (gộp `A20`): trang Cài đặt › Dữ liệu chạy thử, bảy màn (thẻ trạng thái sao lưu, phục hồi Toàn Thư viện, 4c, nhập gói xem trước, mục trùng, xuất Markdown, thẻ việc nền), bảng lỗi 12 dòng (mỗi dòng một câu và một nút), bảng đối chiếu dữ liệu, bảng chỗ chỉnh. TL đối chiếu với `lenh_nen_v0.toml`, `loi.toml`, `file_errors.rs`, `backup/support.rs` ngày 15/12: mọi mã lỗi có trong `loi.toml`; ba lý do phụ `share_violation`, `path_rejected`, `target_lost` và `synced_destination` đúng mã mẹ; không thêm lệnh hay mã.
- **Sửa 15/12 chiều (TL):** câu `vault.format_newer` bao cả kho do bản mới hơn ghi («Gói hoặc kho này…»), vì mã này dùng cả khi mở kho; «Nhập tệp văn bản» thêm `.txt` vì `vault_import` đã nhận (F8 mục 6 chưa nêu `.txt`, canvas ghi chú).
- **Dòng Cần chốt (giữ nguyên trên B4):** giờ từng thế hệ, nơi lưu gói, số Truyện trong thế hệ, đường dẫn kho mới, tên mục trùng và nơi đang dùng, bản tại một mốc, phần trăm tiến độ, cách gọi Hủy, lệnh chọn thư mục và mở thư mục, số ảnh thiếu và số tên tệp rút gọn.
- **Chữ cần chép vào `vi.json`:** chưa chép; TL chép sau khi chốt. Gồm các câu gắn «đề xuất» ở mục 8 của B4 (`op.timeout` / `share_violation`, `io.unreadable` / `target_lost`, `input.invalid` / `path_rejected`, `io.unreadable` / `synced_destination`, `vault.format_newer` cho gói, `io.unreadable` thiếu ảnh có `{n}`, tên tệp bị rút gọn). `vi.json` hiện có khóa `loi.<nhóm>.<lỗi>` và chưa có khóa cho lý do phụ; TL chốt quy ước khóa lý do phụ khi chép.
- **Bản sao trong repo:** đã chép `B4` vào `docs/thiet-ke/bang/` và sinh `van-ban/B4-Cai-dat.md` ngày 15/12 (canvas `1797323672-45cb`, xem [README thiết kế](../thiet-ke/README.md), mục 15/12).
- **Chốt 15/12 16:17:** chủ dự án chốt thiết kế B4. TL còn: chép chữ vào `vi.json`, cập nhật A0 và F5.
