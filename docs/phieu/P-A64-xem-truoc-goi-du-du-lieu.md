# P-A64 · Xem trước nhập gói: đủ số, tên và mốc sửa cho màn

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** `n1_vault/import`, `vault_import_preview`; màn nhập gói của [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md).
- **Bản sửa của** Không có. Tách từ phiếu nối nhập gói: màn cần tên mục, số mục mới và trùng hệt, mốc sửa, lý do không chép riêng được, lệnh chưa trả. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) (cùng phép so và cùng kiểu xem trước, #766 đang làm); **Mở khóa** phiếu nối nhập gói (dự kiến)

## Mục lục đọc

**7 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A64`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 38–150 | 38–150 | 570 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 30–137 | 30–137 | 326 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 209–273 | 209–273 | 200 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 58–82 | 58–82 | 103 |
| 5 | `src-tauri/src/import_export.rs` | dòng 152–240 | 152–240 | 202 |
| 6 | `app/src/lib/features/transfer/transfer.ts` | dòng 1–48 | 1–48 | 262 |
| 7 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 160–202 | 160–202 | 394 |

TL tính lại Mục lục khi P-A62 gộp.


## Mục tiêu

Gói «Mua-gio-chuong» có 138 mục: 14 mục kho chưa có, 120 mục giống hệt, 3 mục khác nhau, 1 Chương cùng ID phiên bản mà khác nội dung. `vault_import_preview` trả đúng bốn số đó, và với bốn mục cần chọn thì trả tên («Chương 12 · Cầu Bến Gió», «Ông Sáu»), lần sửa ở kho và trong gói, Truyện nào đang dùng, có chép riêng được không và vì sao. Nhập ngay sau đó chỉ hỏi đúng bốn mục này.

## Bất biến

1. **Xem trước và nhập nói như nhau.** Mục được báo cần chọn đúng bằng mục mà `vault_import` từ chối ghi khi chưa có quyết định; mục không báo thì nhập không hỏi.
2. **Mỗi mục đếm một lần.** Đơn vị đếm là mục tác giả nhận ra: Truyện, Quyển, Chương, bản thảo, hồ sơ, ý tưởng, cảnh và đối tượng mô-đun có tên khác. Revision, vị trí, neo, con đi theo cha tính vào mục chứa nó. Mới + giống hệt + khác + xung đột định danh = tổng số mục.
3. **Một Chương khác nhau là một câu hỏi.** Doc chính và bản ghi con của Chương gộp vào Chương; lựa chọn gửi theo ID mà `vault_import` nhận cho Chương đó.
4. **Không đoán.** Không đọc được tên hay mốc sửa thì trả trống, không lấy giờ xuất gói làm giờ sửa.
5. **Chỉ đọc.** Kho và gói không đổi, kể cả khi kho chỉ đọc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đúng bốn số, bốn mục; nhập không quyết định dừng ở đúng bốn ID |
| 2 | Xuất gói rồi nhập lại ngay | mới 0, khác 0 |
| 3 | Kho trống | tất cả là mới |
| 4 | Sửa chữ một Chương ở máy | một mục khác, có hai mốc sửa, không mục nào cho Doc hay revision |
| 5 | Sửa tên hồ sơ Dùng chung có hai Truyện dùng | một mục, kèm tên hai Truyện |
| 6 | Sửa một bản ghi con (Phần của cảnh) | một mục ở cảnh, không ở Truyện |
| 7 | Chương vào Lưu trữ cùng Quyển | mục có `copy_blocked` kèm loại, ID, tên của Quyển |
| 8 | Mục đã xóa vĩnh viễn ở máy | theo quy tắc hiện nay của phép nhập, không đếm là mới |
| 9 | Gói có phần app chưa hiểu | phần đó nêu ở `unsupported_codecs`, không vào bốn số |
| 10 | Mục có trường xung đột trong `conflicts` | nằm trong mục chứa nó |
| 11 | Chương không tên; bản thảo không tên | tên trống, giao diện tự ghi nhãn |
| 12 | Sau P-A62: Chương khác, cảnh chỉ khác số lần gắn | cảnh vẫn nêu kèm `settled_by_keeping` như P-A62 |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử; `src-tauri/src/import_export.rs` (chiếu sang Res) và bộ thử; kiểu TS sinh lại. Không đổi phép nhập, không thêm lệnh, không đổi mã lỗi.

## Hợp đồng

- `VaultImportPreviewRes::Ready` thêm: `story_title` (trống khi gói Toàn Thư viện), `package_utc_ms`, `new_count`, `same_count`, `items`. Trường cũ giữ nguyên nghĩa.
- `items` là các mục cần chọn, xếp theo thứ tự kể rồi theo loại, tên: `{ id, kind, title, chapter_no, using_stories: [{ id, title }], identity_conflict, local_utc_ms, incoming_utc_ms, copy_blocked }`. `chapter_no` lấy ở kho. `copy_blocked` là `null` hoặc `{ parent_kind, parent_id, parent_title, reason_key }` từ `copy_restrictions`.
- `take_incoming_allowed`: `false` khi loại đó hiện trả `conflict.state` cho «Lấy bản gói», để màn không hiện nút hỏng. Người làm liệt kê loại nào ở Bàn giao.
- Tên và mốc sửa của mục mô-đun đi qua một phương thức mới có mặc định của codec, để N1 không đọc bảng của mô-đun. Codec chưa cài thì trả trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; gói trong trần đọc gói hiện có, tới 500 mục khác nhau.
- Ngoài miền: xem khác nhau từng chữ; kho bị sửa giữa xem trước và nhập (nhập kiểm lại).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Đếm và gộp mục ở lõi
- [ ] Tên, mốc sửa, lý do; chiếu ở adapter
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt.
- [ ] Ca đối chiếu ở Bất biến 1 chạy trên mọi gói mẫu của bộ thử nhập.
- [ ] Bộ thử nhập, phục hồi hiện có đạt, không nới kỳ vọng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn nhập gói thật (phiếu nối sau phiếu này); cài «Lấy bản gói» cho codec chưa có.

## Bàn giao
