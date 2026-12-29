# P-A97 · Bản thảo trong Truyện dời được, đưa nhiều bản một lượt, giữ thứ tự tác giả xếp (lõi)

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** bản thảo ở Thư viện, Truyện, Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-18, MD-19. Lõi chỉ dời được bản thảo đang ở Thư viện.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md), [P-A66](P-A66-xoa-quyen-con-ban-thao.md) đã gộp); **Mở khóa** [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md)

## Mục lục đọc

**4 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A97`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 30–140 | 30–140 | 426 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 70–130 | 70–130 | 243 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/draft_placement.rs` | dòng 1–110 | 1–110 | 388 |
| 4 | `docs/phieu/P-A52-doi-ban-thao-doc-lap-vao-truyen.md` | dòng 30–70 | 30–70 | 898 |

## Mục tiêu

Tác giả có 35 bản nháp ở Thư viện. Một lượt đưa cả 35 vào Quyển 1, theo đúng thứ tự đã chọn. Đưa nhầm Quyển thì dời sang Quyển 2, hoặc Hoàn tác cả lượt.

## Bất biến

1. ID, chữ, lịch sử, phiên bản, ghi chú của bản thảo giữ nguyên.
2. Một lượt là một giao dịch: một bản không dời được thì không bản nào dời.
3. Hoàn tác chỉ trả lại các bản chưa đổi chỗ tiếp; trả về đúng nơi và đúng chỗ xếp cũ.
4. Không đổi thứ tự khi tác giả chỉ sửa chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đúng thứ tự, một lượt, Hoàn tác được |
| 2 | Dời trong cùng Truyện: Quyển sang Quyển, ra ngoài Quyển | giữ ngữ cảnh, không đụng Doc |
| 3 | Đưa vào Truyện rồi Hoàn tác khi chưa sửa; khi đã sửa chữ | về Thư viện; đã sửa thì vẫn về, chữ mới còn |
| 4 | Bản thảo đã có cảnh, liên kết của Truyện, rồi Hoàn tác | `conflict.state`, nêu lý do |
| 5 | Lên, xuống, tới một chỗ bất kỳ | thứ tự bền sau khi mở lại |
| 6 | Danh sách theo «Sửa gần nhất» và «Thứ tự của tôi» | hai cách đọc, phân trang ổn định |
| 7 | Một bản đang mở để viết, hoặc có bản cứu chưa xử lý | từ chối cả lượt, nêu đúng bản đó |
| 8 | Gửi lại cùng `op_id`; danh sách bản khác | kết quả cũ; `conflict.state` |
| 9 | Sao lưu, phục hồi | giữ thứ tự |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh mới dời nhiều, hoàn tác; `lib_draft_list` thêm cách xếp; phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration: `doc_placements.sort_key` đã có.

## Hợp đồng

- Theo khuôn `lib_chapters_move`, `lib_chapters_move_undo`. Tên lệnh nêu ở kế hoạch. `lib_draft_move` giữ nguyên.
- Tối đa 200 bản một lượt.
- Dời giữa hai ngữ cảnh dùng lại `move_draft`; dời trong một Truyện chỉ đổi chỗ xếp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 2.000 bản thảo.
- **Ngoài miền:** dời sang Truyện khác; đưa bản thảo của Truyện về Thư viện ngoài đường Hoàn tác.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử của P-A52, P-A66 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
