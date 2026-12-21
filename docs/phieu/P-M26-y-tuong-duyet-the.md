# P-M26 · Ý tưởng: duyệt thẻ có hàng đợi, lưu vị trí theo máy và hoàn tác

- **Tạo lúc** 2026-12-20 21:10 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Ý tưởng, Duyệt nhanh (P-B46, dự kiến), lệnh Tauri duyệt thẻ (phiếu lệnh sau P-B41), `docs/phat-trien/sqlite/kiem_tra.py` và `README.md` (bảng `local_<tiền tố>` của mô-đun, thêm 20/12), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Dự kiến đợt 3 (17/12, 7A bước 3). Viết 20/12 theo lệnh chủ dự án 20:56: lượt duyệt dở lưu **theo máy** (bảng `local_idea_review_*`, không vào gói), không đụng codec P-M32; phục hồi kho hay sang máy khác thì bắt đầu lượt mới, vòng đời đã chấm vẫn còn. Sửa 21/12 theo báo cáo định kì 00:30, 06:30: Lưu trữ trong giao dịch chấm, kiểm `idea.review` cho mọi hành động, lượt hết thẻ vẫn mở để hoàn tác. Sửa 21/12 theo mô phỏng #493 (nhóm 4): mục Chốt 21/12 ở Hợp đồng.

- **Làn** D · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) đã gộp); **Mở khóa** P-B46 (dự kiến), lệnh Tauri duyệt thẻ

## Mục lục đọc

**7 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M26`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 4. Danh sách, tìm kiếm và duyệt nhanh | 641–658 | 448 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/lifecycle.rs` | dòng 1–64 | 1–64 | 251 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 60–130 | 60–130 | 299 |
| 4 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | dòng 1–30 | 1–30 | 179 |
| 5 | `docs/phat-trien/sqlite/workspace/m01_idea/0002_vong_doi_va_luot_dung.sql` | dòng 1–14 | 1–14 | 137 |
| 6 | `docs/phat-trien/sqlite/README.md` | dòng 25–32 | 25–32 | 97 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 10–25 | 10–25 | 80 |

## Mục tiêu

Tác giả bắt đầu duyệt các ý «Mới» của Truyện A: hàng đợi chụp bộ lọc và thứ tự lúc bắt đầu. Chấm thẻ 1 Giữ, thẻ 2 Để sau, bỏ qua thẻ 3, Lưu trữ thẻ 4, hoàn tác lượt cuối (thẻ 4 về hoạt động, quay lại thẻ 4), đóng phiên rồi mở lại: tiếp tục đúng thẻ 4. Một ý trong hàng đợi bị sửa ở nơi khác thành «Giữ» trước khi tới lượt: hàng đợi bỏ qua thẻ đó. Kho 5.475 ý không thẻ: bắt đầu lượt và lấy thẻ kế vẫn dùng được, số đo ghi vào Bàn giao.

## Bất biến

1. **Lượt duyệt dở là dữ liệu theo máy.** Bảng mới của M1 mang tiền tố `local_idea_review_` (đóng gói `may`, ở `workspace.sqlite3`, không vào gói, không qua codec P-M32), migration `docs/phat-trien/sqlite/workspace/m01_idea/0003_*.sql`. Không khóa ngoại tới `ideas` (xóa vĩnh viễn ý không bị chặn); bộ kiểm đã nhận tiền tố `local_idea` (TL sửa 20/12).
2. **Chụp lúc bắt đầu.** Bắt đầu lượt ghi phạm vi, bộ lọc (vòng đời, mặc định `new`; thẻ; chữ) và danh sách ID theo thứ tự của danh sách ý lúc đó; sau đó không thêm ý mới vào lượt.
3. **Đọc mới nhất trước mỗi thẻ.** Lấy thẻ kế đọc trạng thái hiện tại; ý đã mất, đã Lưu trữ hay không còn khớp bộ lọc (do sửa ở nơi khác) thì bỏ qua và tiến vị trí, không lỗi.
4. **Chấm thẻ trong một giao dịch.** Kiểm `idea.review` trước mọi hành động chấm, kể cả Lưu trữ và Bỏ qua. Giữ, Để sau đổi vòng đời qua cùng đường của `set_idea_lifecycle` (ghi `idea.changed`); Lưu trữ gọi `archive::archive(tx, …)` của N1 trong giao dịch của lượt chấm: tách phần thân của `archive_idea` (Lưu trữ ý cùng Doc nội dung) thành hàm nhận `tx` trong `m01_idea`, vì `archive_idea` tự mở giao dịch riêng và chỉ kiểm `idea.quick`; khôi phục khi hoàn tác làm tương tự với `restore_idea`. Bỏ qua chỉ tiến vị trí. Ghi bước (ý, hành động, trạng thái trước, mốc `updated_utc_ms` sau khi chấm) và vị trí trong cùng giao dịch Workspace.
5. **Hoàn tác lùi từng bước** theo thứ tự ngược: trả vòng đời trước hoặc khôi phục từ Lưu trữ, rồi đặt vị trí về thẻ đó. Ý đã đổi ở nơi khác sau bước (mốc `updated_utc_ms` hoặc trạng thái Lưu trữ khác bản ghi bước) thì trả `conflict.state` kèm trạng thái hiện tại, không ghi; gửi lại với `force = true` thì ghi. Bước Bỏ qua hoàn tác chỉ lùi vị trí. Hoàn tác bước của ý đã bị xóa vĩnh viễn trả `notfound.object`, không ghi; gửi lại với `force = true` thì chỉ lùi vị trí.
6. **Đóng và mở lại.** Vị trí và các bước giữ trong bảng; danh sách lượt đang mở theo phạm vi. Lượt đã hết thẻ **vẫn mở** để tác giả hoàn tác lần chấm cuối; lượt chỉ đóng khi tác giả đóng hoặc bắt đầu lượt mới cùng phạm vi. Mọi ghi có `op_id`, gửi lại cùng `op_id` không chấm hay hoàn tác hai lần (MHT-06).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đủ trạng thái như Mục tiêu, mở lại ở thẻ 4 |
| 2 | Ý thêm sau khi bắt đầu | không vào lượt |
| 3 | Ý trong hàng bị sửa thành Giữ ở nơi khác | bỏ qua, vị trí tiến |
| 4 | Ý trong hàng bị xóa vĩnh viễn | bỏ qua, không lỗi khóa ngoại |
| 5 | Hoàn tác Giữ khi ý đã sửa tiêu đề ở nơi khác | `conflict.state` kèm trạng thái hiện tại; `force = true` thì về `new` |
| 6 | Hoàn tác ba lần liền | về đúng ba thẻ theo thứ tự ngược |
| 7 | `idea.review` tắt | bắt đầu và chấm trả `conflict.state` kèm `detail = "idea.review"` |
| 7b | `idea.review` tắt, `idea.quick` bật, chấm Lưu trữ | `conflict.state` kèm `detail = "idea.review"`; ý không bị Lưu trữ |
| 8 | Gửi lại chấm cùng `op_id` | một bước, vị trí tiến một lần |
| 9 | Sao lưu rồi phục hồi | ý giữ vòng đời đã chấm; không có lượt duyệt dở; sao lưu không lỗi vì bảng `local_` |
| 10 | Kho 5.475 ý không thẻ | bắt đầu lượt, lấy 100 thẻ kế; ghi số đo vào Bàn giao |
| 11 | Chấm thẻ cuối rồi hoàn tác | lượt còn mở, thẻ cuối trở lại; lượt có trong danh sách đang mở |
| 12 | Hoàn tác bước Lưu trữ khi ý đã bị xóa vĩnh viễn; rồi `force = true` | `notfound.object`, không ghi; lần sau chỉ lùi vị trí |
| 13 | Lưu trữ bằng chấm thẻ, ghi bước lỗi sau khi Lưu trữ (trigger thử) | cả lượt chấm quay lui: ý còn hoạt động, không có bước, vị trí không tiến |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (tệp mới cho duyệt thẻ, bộ thử) và migration `docs/phat-trien/sqlite/workspace/m01_idea/0003_*.sql`, kèm mục sổ chủ sinh bằng `kiem_tra.py --tao-so`. Bộ thử Workspace ở `foundation/n1_vault/storage/tests.rs` đọc số bảng và số migration từ `so_chu_so_huu.toml` và thư mục migration, nên không sửa tay (sửa 21/12, mô phỏng #493, #501). Không lệnh Tauri.

## Hợp đồng

- Ca dùng (tên người làm đặt): bắt đầu lượt, lượt đang mở theo phạm vi, thẻ kế, chấm (`keep`, `later`, `skip`, `archive`), hoàn tác (`force`), đóng lượt. Mã hành động mới TL thêm vào `danh_muc_ma.toml` khi kế hoạch cần; không tự đặt.
- Ngưỡng thời gian cho ca 10 chưa chốt: người làm ghi số đo, TL đưa vào `tham_so_mac_dinh.toml` sau.
- Không đổi `ideas`, không đổi codec `m01_idea`.

**Chốt 21/12** (mô phỏng #493, chủ dự án đồng ý 09:03):

- **Ca 9 khi P-M32 chưa gộp:** bộ thử `m01_idea` đăng ký một codec giả tối thiểu để kiểm bảng `local_idea_review_*` không chặn sao lưu, phục hồi và không vào gói. Phần «giữ vòng đời qua codec thật» thuộc nghiệm thu của P-M32.
- **Tính năng:** bắt đầu lượt và cả bốn hành động chấm kiểm `idea.review`; chấm Lưu trữ kiểm thêm `idea.quick`. Hoàn tác và đọc lượt đang mở vẫn chạy khi `idea.review` tắt, để tác giả không kẹt bước hoàn tác.
- **Dấu phát hiện sửa ở nơi khác** (Bất biến 5): mỗi bước lưu và so nhóm dấu (`lifecycle_code`, cờ Lưu trữ, `ideas.updated_utc_ms`, `objects.archive_op_id`, `objects.updated_utc_ms`, tiêu đề, `body_revision_id`), vì Lưu trữ và khôi phục không đổi `ideas.updated_utc_ms` và hai thao tác cùng mili giây cũng không. Ý đã xóa vĩnh viễn giữ quy tắc ở Bất biến 5: `notfound.object`; gửi lại với `force = true` chỉ lùi vị trí (giữ theo #510, để ngăn hoàn tác không bị kẹt).
- **Ý Dùng chung:** lượt duyệt chỉ chụp ý do phạm vi đó sở hữu (`Owned`), không chụp ý Dùng chung từ Thư viện.
- **Bộ lọc:** `lifecycle_code` (mặc định `new`), một `tag_id` tùy chọn, `text` tùy chọn (gọi `search_ideas` trước khi mở giao dịch ghi Workspace). Thêm hàm truy vấn danh sách ID gọn, không đọc thân Doc của từng ý.
- **Mã hành động** lấy từ `[m01.idea] review_action` (`keep`, `later`, `skip`, `archive`; TL thêm 21/12).
- **Khóa ngoại:** bảng `local_idea_review_*` không có khóa ngoại tới `ideas` lẫn `scopes`, để không bao giờ chặn dọn kho.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; một máy, kho tới 5.475 ý.
- Ngoài miền: chuyển lượt duyệt dở sang máy khác hay qua phục hồi; chấm điểm ưu tiên, lưu bộ lọc, xử lý nhiều ý cùng lúc (IDEA-09, Nâng cao).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Migration, bắt đầu, thẻ kế, chấm, hoàn tác
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri và giao diện duyệt nhanh; IDEA-09 (Nâng cao); đưa lượt duyệt vào gói.

## Bàn giao

- **Đã đọc 6/6 mục bước + 7/7 mục phiếu**. Đọc thêm quyết định trên #515 và phạm vi, Bàn giao P-M45 để đối chiếu lỗi sau rebase. Tra N5 `query.rs::search_status`, `index.rs::event_head`, `consumer_state` để xác định độ trễ, N1 `Vault::write` để đặt chỗ kiểm lại, `loi.toml` để tránh đặt mã mới.
- **Đã xong** lượt duyệt theo máy, lọc ý sở hữu, giữ thứ tự, chấm và hoàn tác trong giao dịch. Bắt đầu, đọc và chấm trả `ReviewOutcome::IndexPending` khi chưa thể xét chữ. Gửi lại cùng `op_id`. Kiểm mốc nguồn khi ghi kể cả nếu N5 đã theo kịp lần sửa xen giữa. Lượt không lọc chữ vẫn độc lập với N5. Đã kiểm sửa cùng mili giây, quyền, quay lui sau Lưu trữ và phục hồi với codec thử.
- **Kiểm** `cargo test -p lilikan-core --lib tests::m26` trước sửa có 4 ca B1 đỏ. Vị trí lên 1/1, mất lượt cũ, lỗi chấm thay vì chờ, chốt danh sách cũ khi có sửa xen giữa. Sau sửa 21/21 đạt. Rust fmt, Clippy, test, SQLite, hợp đồng, mọi tools/check_*.py và ba lệnh pnpm đạt. Linux debug, 5.475 ý chỉ có tiêu đề, không tag, mở lượt 36,43 ms, đọc 100 thẻ 473,12 ms, tính cả Bỏ qua 1,033 giây.
- **Còn mở** P-M32 kiểm codec thật. TL chốt ngưỡng đo.
- **Tiêu hao** 3 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Ca 7, 7b còn ghi `conflict.state`. P-M45 đã gộp trước, nên bộ thử theo `module.off` trên main, giữ nguyên `require_feature`. TL có cập nhật hai dòng phiếu theo P-M45 không?
