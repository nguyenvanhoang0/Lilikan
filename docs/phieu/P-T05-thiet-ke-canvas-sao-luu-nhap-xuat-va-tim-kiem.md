# P-T05 · Thiết kế trên canvas: sao lưu, phục hồi, nhập gói, xuất và Tìm toàn kho

- **Tạo lúc** 2026-12-14 08:50 (UTC+07:00)
- **Ảnh hưởng đến** [docs/thiet-ke](../thiet-ke/README.md) (bảng mới được chép về sau khi chốt), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (dữ liệu màn cần từ lệnh), `app/src/lib/i18n/vi.json` (chữ giao diện TL chép), [trang Phiếu việc](README.md).
- **Bản sửa của** Không có.

- **Làn** TL · **Bước** Đợt 2 (2b) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** san_sang · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** —; **Mở khóa** việc viết và giao P-B26 (màn sao lưu, nhập, xuất) và P-B27 (màn tìm), hai phiếu còn là dự kiến; nút «Chỉ chỗ mới…» ở màn 4c của [P-B22](P-B22-man-chua-mo-kho-theo-a19.md); sau đó P-B28, P-B29

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T05`; không mở cả tệp. Đọc đủ 6/6 mục trước khi vẽ, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 30–42 | 30–42 | 379 |
| 3 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | 4 · Dữ liệu và trợ giúp | 63–68 | 153 |
| 4 | `docs/thiet-ke/van-ban/F8-Ca-du-lieu-con-lai.md` | 6 · Nhập tệp .docx, .md | 90–109 | 166 |
| 5 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 84–102 | 84–102 | 134 |
| 6 | `docs/phieu/P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md` | Nội dung cần làm | 21–27 | 113 |

Ngoài bảng: mở canvas gốc, đọc `He-thiet-ke`, A19 (khung và hộp sự cố), A0 (Thư viện, Cài đặt), F7, F8, M06 (bản 02/12, chỉ tham khảo) và `Trang-thai` §3 (mẫu kết quả tìm). Đọc `loi.toml` cho chữ lỗi và `danh_muc_ma.toml` cho `backup_state` và `import_decision`.

## Mục tiêu

Vẽ lên canvas gốc các màn mà phiếu nối giao diện đang chờ, đủ trạng thái và chữ, để phiếu UI/UX dựng bằng dữ liệu mẫu theo đúng thiết kế thay vì đoán. Kiểm bằng: mỗi nhóm bên dưới có bảng trên canvas, mỗi màn có đủ trạng thái liệt kê, và bảng đối chiếu dữ liệu cuối bảng khớp lệnh trong `lenh_nen_v0.toml` (chỗ chưa khớp là dòng **Cần chốt**, không phải chỗ tự thêm).

## Cách làm

Làm trực tiếp trên canvas gốc (artifact «Lilikan · Thiết kế UI/UX»), một bảng mới cho mỗi nhóm. Theo `He-thiet-ke`: token màu và chữ có sẵn, Sáng và Tối, khổ 1000×600 và 360×600, nhóm chọn đơn trên 3 mục dùng dropdown, vùng kéo được hai chiều. Chữ giao diện là câu hoàn chỉnh dùng khóa dịch được; chữ lỗi lấy từ `loi.toml` (mỗi mã một câu, nêu việc người dùng làm tiếp được).

**Nhóm 1 · Sao lưu** (P-A16; bảng mới `A20`, mục 1)
- 1a Thẻ «Kho và sao lưu» trong Cài đặt › Dữ liệu: gói hoàn chỉnh gần nhất, độ phủ theo phạm vi (Toàn Thư viện và từng Truyện), `backup_state` (`up_to_date`, `pending`, `running`, `failed`), nút Sao lưu ngay, Đổi nơi lưu, Thử lại.
- 1b Tiến độ một lượt sao lưu (`vault_job_status`) và Hủy (`op.cancelled`).
- 1c Lỗi: đĩa đầy (`io.disk_full`), khóa chia sẻ hết thời gian chờ (`op.timeout`, lý do `share_violation`), mất ổ (`target_lost`), đường dẫn quá dài (`path_rejected`), không có quyền (`io.permission`), thư mục đích là chỗ đồng bộ đám mây (cảnh báo `synced_destination`, MHT-09: chỉ phát hiện và cảnh báo).

**Nhóm 2 · Phục hồi và chỉ chỗ mới** (P-A17; `A20`, mục 2)
- 2a Phục hồi Toàn Thư viện từ một thế hệ: danh sách thế hệ, tóm tắt (ngày, phạm vi), tiến độ, kết quả «kho mới đã thêm vào danh sách chọn kho», không ghi đè kho đang mở.
- 2b Lỗi: gói của bản Lilikan mới hơn (`vault.format_newer`), gói hỏng hoặc thiếu ảnh (`io.unreadable`, nêu số ảnh thiếu), thư mục đích có tệp lạ (`conflict.state`), không có quyền đọc (`io.permission`).
- 2c Màn 4c của P-B22 thêm hai đường: «Chỉ chỗ mới…» (chọn thư mục, kết quả, và `vault.id_mismatch` «thư mục này thuộc kho khác») và «Dựng lại bộ tệp từ bản làm việc» (hỏi nơi lưu, tiến độ). Giữ nguyên chữ và nút đã có của 4c.

**Nhóm 3 · Nhập gói vào kho đã có** (P-A18; `A20`, mục 3). Phần nhập .docx, .md theo bốn bước đã có ở F8 mục 6; không vẽ lại, chỉ thống nhất chữ và kiểu bước với F8.
- 3a Chọn gói và kết quả kiểm.
- 3b Xem trước (chưa ghi): phạm vi, mốc, đích thiếu, số mục mới và số mục trùng.
- 3c Quyết định cho mục trùng theo `import_decision` (`reuse`, `keep_local`, `take_incoming`, `copy`), có mặc định và «áp cho tất cả».
- 3d Tiến độ, kết quả, và «không có gì mới» khi nhập lại gói giống hệt.
- 3e Lỗi: `io.unreadable`, `io.legacy_encoding` (tệp dùng bảng mã cũ, v0 chỉ báo), `vault.format_newer`, `conflict.state`.

**Nhóm 4 · Xuất Markdown** (P-A19; `A20`, mục 4)
- 4a Chọn phạm vi (một Chương, một Quyển, cả Truyện) và thư mục đích; chọn bản chính tại một mốc nếu có.
- 4b Tiến độ và Hủy; 4c Kết quả (số tệp, Mở thư mục); thử lại không tạo tệp trùng.
- 4d Lỗi: như nhóm 1 cho ghi tệp, cộng tên tệp bị rút gọn (báo một dòng, không phải lỗi).

**Nhóm 5 · Tìm toàn kho** (P-C12, P-C15; bảng mới `M06` thay bản 02/12 đã gỡ, ghép vào A0)
- 5a Màn tìm: ô truy vấn, «Trong» (Truyện), Khớp có dấu hoặc Không dấu, nhóm kết quả Wiki và Bản thảo, đoạn trích có tô vùng khớp (vùng khớp đầu tiên theo thứ tự trong đoạn, kể cả khi hai lượt khớp chồng nhau).
- 5b Trạng thái chỉ mục: đã cập nhật (kèm giờ), đang cập nhật (`search_status.updating`), đang dựng lại sau khi phục hồi, trống.
- 5c Xem nhanh chỉ đọc và «Mở ở đoạn này»; «Trở lại vùng viết» giữ truy vấn (đã có ở M06 02/12).
- 5d Trạng thái đích theo `resolve_search_target` của P-C15: `khop`, `da_doi` (mở gần đoạn cũ), `bi_xoa` (Doc ở Lưu trữ hoặc đã xóa), `ban_cu_da_don` (bản cũ đã bị dọn theo giữ lịch sử). Mỗi trạng thái một câu và một việc người dùng làm tiếp được.

**Bảng đối chiếu dữ liệu** (cuối mỗi nhóm trên canvas): mỗi chữ hay số hiển thị ↔ trường của lệnh nào (`vault_backup_list`, `vault_job_status`, `vault_import_preview`, `search_status` …). Chỗ màn cần dữ liệu mà lệnh chưa trả (ví dụ giờ của thế hệ, số Truyện trong thế hệ, tên mục trùng): ghi thành dòng **Cần chốt** kèm đề xuất hẹp nhất, không tự thêm trường. TL xử lý các dòng này ở PR chốt sau phiếu.

## Phạm vi sửa

Chỉ canvas gốc (các bảng mới `A20` và `M06`, trang Đã ghép vào A0 và `canvas.json`). Sau khi chốt, TL mở PR TL chép bảng về `docs/thiet-ke/bang/`, chạy `python3 tools/design_to_text.py`, cập nhật `docs/thiet-ke/README.md` (mục thay đổi, phiên bản canvas, sha256) và `vi.json` cho chữ cần dùng. Không chạm `app/src`, `src-tauri/`, `crates/`.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu hay schema. Dữ liệu màn cần mà lệnh chưa có đi qua dòng Cần chốt, TL sửa hợp đồng bằng PR riêng.

## Dữ liệu

Không migration. Dữ liệu trên màn là dữ liệu mẫu của canvas, đặt tên và số theo gói D03 và truyện «Mùa gió chướng» đang dùng ở các bảng khác.

## Miền hỗ trợ

Chỉ các mã MHT liên quan. Màn phải thể hiện được ranh giới: đĩa đầy và khóa chia sẻ (trong miền), thư mục đồng bộ đám mây (chỉ cảnh báo), ổ mạng (ngoài miền, không vẽ), bảng mã TCVN3 và VNI (chỉ báo, không chuyển), gói định dạng mới hơn (từ chối rõ).

## Tiến độ

- [ ] Đọc mục lục, mở canvas, ghi phiên bản canvas bắt đầu
- [ ] Nhóm 1 và 2 (sao lưu, phục hồi, chỉ chỗ mới) kèm bảng đối chiếu dữ liệu
- [ ] Nhóm 3 và 4 (nhập gói, xuất) kèm bảng đối chiếu dữ liệu
- [ ] Nhóm 5 (Tìm toàn kho), ghép vào A0, cập nhật F5 (dòng «Chưa có» thành đã có bảng)
- [ ] Bàn giao: phiên bản canvas mới, danh sách dòng Cần chốt, chữ cần chép vào `vi.json`

## Nghiệm thu

- [ ] Mỗi màn ở nhóm 1 đến 5 có đủ trạng thái đã liệt kê, ở Sáng và Tối, khổ 1000×600 và 360×600.
- [ ] Mọi mã lỗi liệt kê có một câu chữ lấy từ `loi.toml`, nêu việc làm tiếp; không có mã mới.
- [ ] Bảng đối chiếu dữ liệu có mặt ở mỗi nhóm; mọi chỗ lệnh chưa đủ ghi dòng Cần chốt với đề xuất.
- [ ] Màn 4c của P-B22 giữ nguyên chữ và nút đã có, chỉ thêm hai đường ở nhóm 2c.
- [ ] A0 và F5 phản ánh bảng mới (F5: dòng Phục hồi từ gói, Xuất gói, Tìm toàn kho không còn «Chưa có»).
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa. AI không tự tick ô này.

## Không làm

Mã giao diện và nối lệnh (P-B26 đến P-B29); đổi hợp đồng lệnh hay mã lỗi; Ý tưởng, Duyệt nhanh, Cần xử lý, Tiến độ và lần đăng (còn trống ở F5, phiếu khác); thiết kế dữ liệu Wiki linh hoạt (đối chiếu A9, A15 là việc riêng); xuất DOCX, PDF, EPUB; ổ mạng.

## Bàn giao

(Người làm điền khi xong, tối đa khoảng 400 chữ)
- Đã đọc: N/N
- Phiên bản canvas trước và sau:
- Đã vẽ: bảng nào, mục nào
- Dòng Cần chốt:
- Chữ cần chép vào `vi.json`:
- Tiêu hao:
