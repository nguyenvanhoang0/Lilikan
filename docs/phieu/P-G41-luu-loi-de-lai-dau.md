# P-G41 · Lưu, sao lưu, phục hồi lỗi thì để lại một dòng để tìm nguyên nhân

- **Tạo lúc** 2026-12-30 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Tệp báo lỗi.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md), MD-182 (05 DL-03, DL-04, DL-09); tách khỏi P-G11 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md) mục 6. TL sửa 30/12 theo mô phỏng [#1502](https://github.com/nguyenvanhoang0/Lilikan/pull/1502). TL sửa 30/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2030.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1517](https://github.com/nguyenvanhoang0/Lilikan/pull/1517).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Mô phỏng** #1517 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-G26](P-G26-chi-muc-loi-de-lai-dau.md) đã gộp #1409); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**10 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G41`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 168–237 | 168–237 | 271 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 320–420 | 320–420 | 295 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/storage.rs` | dòng 221–378 | 221–378 | 344 |
| 4 | `src-tauri/src/editor.rs` | dòng 214–260 | 214–260 | 208 |
| 5 | `src-tauri/src/backup.rs` | dòng 110–207 | 110–207 | 309 |
| 6 | `src-tauri/src/backup/manual.rs` | dòng 49–135 | 49–135 | 284 |
| 7 | `src-tauri/src/backup/automatic.rs` | dòng 308–392 | 308–392 | 278 |
| 8 | `src-tauri/src/state.rs` | dòng 284–366 | 284–366 | 218 |
| 9 | `src-tauri/src/state.rs` | dòng 127–137 | 127–137 | 42 |
| 10 | `src-tauri/src/state.rs` | dòng 379–391 | 379–391 | 34 |

## Mục tiêu

Người thử báo «thỉnh thoảng chưa lưu được rồi tự hết». Mở tệp báo lỗi thấy đúng tối đó có ba đợt: mã lỗi gì, bao lâu thì hết. Nay không còn dấu nào.

## Bất biến

1. Việc lưu không bao giờ chờ, chậm hay lỗi vì phần này.
2. Tệp báo lỗi không chứa chữ của truyện, tên, ID hay đường dẫn.
3. Một đợt lỗi cho đúng một dòng, dù thử lại bao nhiêu lần.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lưu lỗi năm lượt trong 40 giây rồi được | **một** dòng cho cả đợt: mã lỗi đầu tiên, 40 giây, loại «đã qua» |
| 2 | Lưu lỗi tới lúc đóng kho | một dòng, loại «chưa qua» |
| 3 | Hai bài cùng lỗi | mỗi bài một đợt riêng |
| 4 | Mã lỗi đổi giữa đợt | vẫn một dòng, theo mã đầu |
| 5 | Sao lưu lỗi; phục hồi lỗi | một dòng mỗi lượt |
| 5b | Lưu quá `cho_ket_qua_toi_da` rồi vẫn xong: màn đã báo chưa lưu được, lõi thì không thấy lỗi nào | một dòng `op.timeout`, loại «đã qua» |
| 5c | Đang lỗi lưu thì app treo hay sập, đi đường đóng dự phòng | đợt đang mở vẫn được ghi, loại «chưa qua» |
| 5d | Lỗi rồi tác giả bỏ phần chưa lưu, ba giờ sau mới tắt app | «chưa qua», thời gian tính từ lượt lỗi đầu tới lượt lỗi **cuối**, không phải ba giờ |
| 5e | Quyền sửa vừa sang khung khác (`conflict.edit_rights`); chỉ lỗi đúng một lượt | cũng là một đợt |
| 6 | Tác giả tự hủy; thư mục kho vắng nên chờ | không ghi, vì không phải lỗi |
| 7 | Không ghi được tệp báo lỗi | bỏ qua, việc lưu không chậm hơn và không lỗi theo |
| 8 | Đọc lại tệp | không có chữ của truyện, tên Truyện, ID hay đường dẫn |

## Phạm vi sửa

`src-tauri/src/editor.rs`, `backup.rs`, `backup/manual.rs`, `backup/automatic.rs`, `state.rs` (đóng kho, `finish_incident`) và bộ thử; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (loại mẫu mới, phiếu cho phép); tệp sinh. Không migration, không giao diện, không lệnh mới.

## Hợp đồng

- Nhịp thử lại nằm ở giao diện, adapter chỉ thấy từng lượt lưu: giữ **trong bộ nhớ** một đợt cho mỗi bài. Lượt lỗi đầu mở đợt; lượt lưu được, hay lúc đóng kho, đóng đợt và ghi.
- Mỗi dòng có một mã và một khoảng thời gian; không ghi số lần thử. Bốn loại mẫu mới: `save_recovered`, `save_unrecovered`, `backup_failed`, `restore_failed`; `result_code` là mã của `loi.toml`. Khai ở `[diagnostics]` thành bốn khóa `save_recovered_kind`, `save_unrecovered_kind`, `backup_failed_kind`, `restore_failed_kind`, theo khuôn `search_index_kind`. Với sao lưu, phục hồi thì khoảng thời gian là thời lượng của lượt đó.
- Đợt khóa theo **đích lưu** (`DocTarget`: tài liệu và phiên bản). Adapter đo từng lượt lưu bằng đồng hồ đơn điệu, quá `cho_ket_qua_toi_da` mà lõi trả được thì tính là lỗi `op.timeout`; quá hạn mà lõi trả lỗi thì giữ mã thật của lõi; đã có đợt đang mở thì giữ mã đầu. Lưu được mà chữ không đổi cũng khép đợt.
- `finish_incident` có hạn 500 ms: xả đợt đang mở **trước** `finish_before` sẵn có, chỉ bằng `try_lock` và `try_send`, không chờ, không gọi `close_vault`; `finish_before` giữ nguyên.
- **Sao lưu, phục hồi:** chỉ tính lỗi của chính lượt sao lưu hay phục hồi; không tính chỉ mục tìm dựng lại lỗi sau khi phục hồi xong, đọc danh sách gói, nối hay dựng lại thư mục.
- **Phiếu này làm trước [P-G40](P-G40-moc-cu-hong-khong-chan-mo-app.md), [P-G42](P-G42-giao-dien-khong-dung-duoc-tu-mo-lai.md) nếu được:** đổi tay cầm `SearchIndexReporter` thành dạng chung nhận loại mẫu và mã, để hai phiếu kia chỉ thêm loại của mình. Giữ `SearchIndexReporter` làm lớp bọc mỏng, để không phải sửa `search/indexing.rs`. Phiếu kia gộp trước thì bên gộp sau lấy `main` rồi nhập về một chỗ.
- Theo khuôn `search_index` của P-G26, kể cả cách đổi mã lạ thành `internal.bug`.
- [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) đổi nhịp thử lại: không ảnh hưởng, vì đợt tính theo kết quả từng lượt.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06, MHT-10, MHT-11.
- **Ngoài miền:** gửi báo lỗi đi; hiện số này trong app.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 5, 5b, 5c đỏ trước khi sửa.
- [ ] Bộ thử đóng phiên (b17, b33) không chậm hơn.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp lưu.

## Bàn giao

Điền trước khi mở PR.
