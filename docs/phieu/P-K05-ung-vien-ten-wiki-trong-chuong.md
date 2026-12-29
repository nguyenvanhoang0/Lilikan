# P-K05 · Tìm tên hồ sơ có thể có trong một Chương để tác giả duyệt

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý, Duyệt Wiki sau Chương.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md), [P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md); **Mở khóa** [P-E48](P-E48-man-duyet-wiki-sau-chuong.md)

## Mục lục đọc

**4 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K05`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A7-Duyet-Wiki-sau-chuong.md` | dòng 1–80 | 1–80 | 1.103 |
| 2 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 176–186 | 176–186 | 179 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 70–225 | 70–225 | 555 |
| 4 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–64 | 32–64 | 861 |

## Mục tiêu

Chương 20 nhắc «Lan» bốn lần, «lan can» một lần, «ông hàng xóm» hai lần. Lõi trả «Lan» với bốn chỗ, đánh dấu «lan can» là khớp mơ hồ, và «ông hàng xóm» vì là bí danh của Ông Tư. Chỗ đã xác nhận hoặc từ chối không trả lại.

## Bất biến

1. Chỉ đọc: tìm không ghi gì.
2. So tên theo tiếng có dấu, không phân biệt hoa thường; khác dấu không khớp. Ví dụ «Lan» không khớp «Làn».
3. Tên dài thắng tên ngắn nằm trong nó: «Ông Sáu Đò» không báo thêm «Ông Sáu».
4. Khớp là một phần của cụm khác (viết thường giữa câu, hoặc liền chữ khác) thì `ambiguous`.
5. Một tên trỏ hai hồ sơ: trả cả hai, không chọn thay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Chạy lại sau khi xác nhận hai chỗ | chỉ trả hai chỗ còn lại |
| 3 | Sửa chữ quanh chỗ đã từ chối, lưu, chạy lại | không hỏi lại |
| 4 | Hai hồ sơ cùng tên «Sáu» | trả cả hai cho mỗi chỗ |
| 5 | Tên ở dạng NFC và NFD | cùng khớp, vùng đúng |
| 6 | Quyết định trên revision cũ | `conflict.stale`, không ghi |
| 7 | Hồ sơ ở Lưu trữ | không trả |
| 8 | Tên một chữ cái | không tìm |
| 9 | Để sau một chỗ, chạy lại; sao lưu, phục hồi | không trả tới khi mở lại từ Cần xử lý; dấu còn |
| 10 | Một lượt đủ bốn loại, mục cuối sai | không có hồ sơ mới, liên kết hay dấu nào |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; hai lệnh ở `src-tauri/src/wiki.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. Không migration.

## Hợp đồng

- `find_candidates(doc, revision)`: theo hồ sơ, mỗi chỗ có vùng, mức chắc (`exact`, `ambiguous`), lý do. Không tự xác nhận.
- `decide_candidates(...)`: bốn loại quyết định trong **một** giao dịch: xác nhận, từ chối, để sau, tạo hồ sơ mới rồi xác nhận (vùng chữ do tác giả chọn). Hỏng một mục thì không ghi mục nào. Xác nhận, từ chối đi qua [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md).
- Lệnh `wiki_candidate_list`, `wiki_candidate_decide`.
- «Để sau» ghi ở `wiki_suggestion_marks`, Chương đã duyệt tới revision nào ghi ở `wiki_chapter_reviews`; hai bảng đã có, chưa mã nào ghi. Codec M2 phải mang cả hai trước khi có lệnh ghi.
- Việc `wiki_candidate` ở Cần xử lý chỉ tạo khi lượt ghi có mục «Để sau», theo khóa gộp sẵn có trong danh mục.
- Tắt Wiki: `module.off`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-12; Chương 20.000 tiếng, 2.000 tên.
- **Ngoài miền:** đoán tên chưa có hồ sơ; đại từ; AI.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đủ 10 ca của Bảng ca, đỏ trước khi sửa.
- [ ] 20.000 tiếng × 2.000 tên: dưới một giây ở bản phát hành; ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-E48](P-E48-man-duyet-wiki-sau-chuong.md)); đề xuất giá trị trường.

## Bàn giao

Điền trước khi mở PR.
