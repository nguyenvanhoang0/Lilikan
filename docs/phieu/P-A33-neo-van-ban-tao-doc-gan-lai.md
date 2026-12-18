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

Mô-đun khác gắn được một vùng chữ của một revision làm neo, đọc lại đúng vùng ở lần gắn hiện hành, gắn lại sang revision mới mà vẫn giữ lần gắn cũ để mở căn cứ lịch sử. Kiểm bằng: gắn «chậu mai» ở đoạn p7 revision r3 (offset 12–19), gắn lại sang r5 offset 14–21: lần gắn 1 vẫn đọc r3 12–19, lần gắn hiện hành là 2.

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
  Bốn job CI đã xanh. Job Lõi Rust trên Windows từng đỏ ở B17, B33 và B35. [Quyết định TL 18/12](https://github.com/nguyenvanhoang0/Lilikan/pull/353#issuecomment-7827744093) cho phép duyệt vòng 1 khi CI còn đỏ ở các ca này.

## Không làm

Tự dò neo khi lưu; Cần gắn lại; phần cảnh (P-M21); lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục bước tiếp tục, 4/4 mục phiếu và 1/1 mục Rust. Tra thêm phần Bàn giao và Phiếu Cơ chế, danh sách tự duyệt L3, mẫu PR, PR #337 và quyết định trên #353. Đối chiếu sổ chủ ghi, danh mục mã, lỗi, tham số, chữ ký N3/N4, ca giữ revision và `referenced_revisions` của N4 để dùng khóa ngoại hiện có. Xem `n3_editor/tests.rs`, `resume.rs` và `common/breakpoint.rs` để dựng fixture, lấy quy ước nút đoạn và đặt điểm ngắt P-A14.
- **Đã xong** Bản mã và bộ thử ở `d8adb43`. N3 nhận giao dịch bên gọi, tạo lần `exact`, đọc hiện hành hoặc lịch sử, gắn lại `relinked`/`fuzzy` và thêm lần `lost` từ lần ngay trước. Chỉ chủ neo được đổi lần gắn. Con trỏ và lịch sử cùng lùi khi ngắt. Các điều kiện #353 đã có ca: r3/r5 thật, sai Doc hoặc ngữ cảnh, biên 30/40, NFD và trích qua đoạn bằng một LF, lỗi giữa hai câu ghi, và dọn mốc đối chứng trong khi r3 vẫn đọc được.
- **Kiểm** Đối chứng SQLite trên mã cũ đỏ ở ca 1–7. Ca 8 xanh khi hủy giao dịch. Ca giữ revision của N4 trên mã cũ xanh cho ca 9. Mười bộ thử N3 đạt. Bộ kiểm Rust toàn workspace, SQLite, hợp đồng, mọi `tools/check_*.py` và ba kiểm tra app đều đạt. Kết quả CI theo PR.
- **Còn mở** Duyệt vòng 1 theo hạng Cơ chế. Theo dõi CI sau khi cập nhật `main` trên PR #353. P-M21 dùng điểm nối N3 khi đủ điều kiện của phiếu đó.
- **Tiêu hao** 3 phiên. Không có số đo phần trăm hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Không còn câu hỏi mở. Theo quyết định trên #353, giữ vai trò do bên gọi cung cấp, lưu nguyên trích đoạn, chèn một LF giữa hai đoạn và dùng «chậu mai» NFC cho vùng 8 scalar.
