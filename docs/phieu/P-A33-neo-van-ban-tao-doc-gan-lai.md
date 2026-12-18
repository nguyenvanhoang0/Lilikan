# P-A33 · Soạn thảo: tạo neo văn bản, đọc lần gắn hiện hành và gắn lại có lịch sử

- **Tạo lúc** 2026-12-17 20:20 (UTC+07:00)
- **Ảnh hưởng đến** phiếu phần cảnh có neo (P-M21, dự kiến), lượt dùng ý tưởng có neo (sau P-M17), liên kết Wiki trong bản văn (đợt sau).
- **Bản sửa của** Không có. Tách 17/12: bảng `text_anchors`, `anchor_revisions` thuộc N3 đã có nhưng chưa có ca dùng ghi, nên P-M21 chưa viết được.

- **Làn** A · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** không; **Mở khóa** P-M21 (dự kiến)

## Mục lục đọc

**4 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A33`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.1. Neo văn bản và ba trục tự sự | 303–328 | 978 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 34–66 | 34–66 | 193 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 422–429 | 422–429 | 305 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 1–66 | 1–66 | 257 |

## Mục tiêu

Mô-đun khác gắn được một vùng chữ của một revision làm neo, đọc lại đúng vùng ở lần gắn hiện hành, gắn lại sang revision mới mà vẫn giữ lần gắn cũ để mở căn cứ lịch sử. Gắn «chậu me» ở đoạn p7 revision r3 với offset 12–19, rồi gắn lại sang r5 với offset 14–21. Lần gắn 1 vẫn đọc r3 12–19, lần gắn hiện hành là 2.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (tệp mới `anchor.rs` và bộ thử). Không đổi DDL, lệnh Tauri; không tự dò neo khi lưu Doc (phiếu sau).

## Hợp đồng

- Ca dùng nhận `&Transaction` của bên gọi: tạo neo (`doc_id`, `context_id`, `anchor_role`, `owner_part`, lần gắn đầu); gắn lại (thêm `binding_no` kế tiếp, `attachment_code` = `relinked` hoặc `fuzzy` theo bên gọi, đổi `current_binding_no`); đánh dấu mất (`lost`, giữ biên của lần gắn trước); đọc lần gắn hiện hành và một lần gắn theo số. Tên cuối người làm chọn theo kiểu N3.
- Lần gắn: `revision_id` thuộc `doc_id`; hai biên là `(paragraph_id, offset)` theo Unicode scalar, đầu gồm cuối loại trừ (17 §6.1); đoạn phải có trong nội dung của revision đó; offset ≤ độ dài đoạn; biên đầu không sau biên cuối theo thứ tự đoạn. Sai thì `input.invalid`, không ghi.
- `boundary_excerpt`: chữ trong vùng cắt tối đa theo tham số có sẵn nếu có, không thì lưu nguyên vùng (ghi lựa chọn ở Bàn giao; không tự thêm tham số).
- `owner_part` là mã phần trong `[phan]`; chỉ bên tạo neo được gắn lại hoặc đánh dấu mất (khác → `conflict.state`).
- Không xóa lần gắn cũ; dọn lịch sử revision không được làm mất revision mà một lần gắn còn trỏ (kiểm với bảo vệ revision của N4; thiếu điểm nối thì dừng và hỏi).

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: Doc một nhánh, vài nghìn neo mỗi Doc. **Ngoài miền:** tự dò neo theo bản đồ sửa của editor, việc «Cần gắn lại», neo qua nhiều Doc.

## Bất biến

1. `current_binding_no` luôn trỏ lần gắn có thật của chính neo.
2. Lần gắn đã ghi không bị sửa hay xóa.
3. Mọi lần gắn chỉ trỏ revision có thật của đúng Doc.

## Bảng ca

| Ca | Thao tác | Kết quả |
|---|---|---|
| 1 | Tạo neo p7 12–19 ở r3 | lần gắn 1 `exact`, hiện hành 1 |
| 2 | Gắn lại sang r5 p7 14–21 | lần gắn 2 `relinked`, hiện hành 2; đọc lần 1 vẫn r3 12–19 |
| 3 | Biên đầu p8, biên cuối p7 | `input.invalid`, không ghi |
| 4 | Đoạn p9 không có ở r3 | `input.invalid` |
| 5 | Offset 40 ở đoạn dài 30 | `input.invalid` |
| 6 | Đoạn có dấu tổ hợp NFD «ă» + dấu | offset đếm theo Unicode scalar |
| 7 | Phần khác gắn lại neo của M4 | `conflict.state` |
| 8 | Bên gọi hủy giao dịch sau khi tạo neo | không còn hàng nào |
| 9 | Dọn lịch sử khi r3 còn lần gắn trỏ tới | r3 còn đọc được |

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Tạo, gắn lại, đánh dấu mất, đọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca hồi quy ghi rõ).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Ô CI chờ lượt kiểm của bản sửa. Theo [quyết định TL 18/12](https://github.com/nguyenvanhoang0/Lilikan/pull/353#issuecomment-7827744093), P-A33 được duyệt khi CI Windows còn đỏ ở B17, B33 hoặc B35.

## Không làm

Tự dò neo khi lưu; Cần gắn lại; phần cảnh (P-M21); lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 6/6 mục bước sửa góp ý + 4/4 mục phiếu. Đã rà báo cáo vòng 1 và quyết định chủ dự án. Tra thêm 17 §7.5 và `loi.toml` cho MHT-10. Xem N1 `storage/mod.rs`, `workspace_marks.rs` và `backup/tests.rs` để đối chiếu hủy giao dịch, điểm chặn SQLite và cách giới hạn trang.
- **Đã xong** `de6c6aa`. N3 giữ lỗi ghi khi SQLite đã hủy giao dịch, lùi phần ghi neo khi giao dịch còn hoạt động và hủy cả lượt ghi khi dọn điểm lưu lỗi. Tạo và gắn lại khi hết chỗ trả `db.disk_full` với `retry = true`, giữ con trỏ và lịch sử đã commit. Ví dụ bảy scalar dùng «chậu me», ca NFC «chậu mai» vẫn thử tám scalar.
- **Kiểm** `cargo test --locked -p lilikan-core foundation::n3_editor::tests::anchor` đỏ 3 ca trên mã trước sửa. Hai ca hết chỗ trả `db.integrity` và ca lỗi dọn điểm lưu còn giao dịch mở. Sau sửa 13/13 ca đạt. Rust toàn workspace, SQLite, hợp đồng, các `tools/check_*.py` và ba kiểm tra app đều đạt. CI theo PR #353.
- **Còn mở** Duyệt vòng 2. Theo quyết định TL, việc dùng chung duyệt cây đoạn, trích chữ và tải danh mục `[phan]` thuộc lượt dọn mã riêng. Khi dùng chung phải giữ đơn vị offset của từng bên gọi. P-M21 dùng điểm nối N3 khi đủ điều kiện của phiếu đó.
- **Tiêu hao** 4 phiên. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh chưa có số đo.

**Câu hỏi cho chủ dự án**

Không có câu hỏi mở theo quyết định của vòng 1.
