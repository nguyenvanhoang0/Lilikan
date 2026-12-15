# P-M12 · Wiki: gộp hồ sơ chuyển đích `ref`, xóa vĩnh viễn để dấu và việc cần xử lý

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md) (bảng `wiki_attribute_refs`); **Mở khóa** phiếu M7 dùng đích `ref`, phiếu chiếu tìm kiếm Wiki

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M12`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | 4. Gộp hồ sơ trùng (F7) | 82–96 | 323 |
| 2 | `docs/phat-trien/Lilikan-Chia-nhom-luu-tru-SQLite-2026-12-02.md` | 10. Ca kiểm bật tắt | 227–242 | 336 |
| 3 | `docs/phat-trien/Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md` | Đã chốt 12/12 (P-T04) | 9–24 | 309 |
| 4 | `docs/phieu/P-M02-tu-dien-truong-va-muc-con-wiki.md` | Đã chốt (12/12, thảo luận P-T04, chủ dự án đồng ý) | 24–36 | 510 |
| 5 | `docs/phieu/P-A02-so-doi-tuong-luu-tru-su-kien.md` | Mục tiêu | 6–9 | 29 |

Ngoài bảng: `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` (`wiki_merges`, `wiki_redirects`); `docs/phat-trien/sqlite/danh_muc_ma.toml` `[review_item] wiki_ref_purged`; Bàn giao của P-M02 sau khi gộp.

## Mục tiêu

Khi gộp hồ sơ X vào Y, mọi giá trị `ref` của M2 đang trỏ X trỏ Y trong cùng giao dịch và hoàn tác trả đúng về X; khi xóa vĩnh viễn một hồ sơ còn được trỏ tới, hồ sơ để lại dấu `purged_stub`, mỗi giá trị còn trỏ tới nó giữ ID và có một việc Cần xử lý cho chủ giá trị. Kiểm bằng: hai trường M2 trỏ X, gộp X vào Y → cả hai đọc ra Y; hoàn tác → cả hai về X.

## Đã chốt (12/12, thảo luận P-T04, chủ dự án đồng ý)

- Gộp: liên kết đang dùng **chuyển** sang hồ sơ giữ lại (F7); ID bị gộp còn bản ghi chuyển hướng ở `wiki_redirects`; nhật ký `wiki_merges.moved_links` ghi (bảng, ID) đã chuyển để hoàn tác.
- Xóa vĩnh viễn hồ sơ còn được trỏ tới theo KT-03: dấu `purged_stub` (N1), không chặn. Chặn chỉ áp dụng cho **xóa dòng `objects`** (LT-12). Mỗi giá trị `ref` còn trỏ tới hồ sơ đã dọn giữ ID đích và phát việc `wiki_ref_purged` (dedupe `ref:<attribute_id>`).
- Hộp xác nhận xóa vĩnh viễn nêu **số chỗ đang dùng**; phần hộp là giao diện, ngoài phiếu này (phiếu này cung cấp hàm đếm).
- Tìm bí danh cũ của hồ sơ đã dọn trả 0; hồ sơ stub không phải kết quả tìm được (phần tìm thuộc phiếu chiếu Wiki).
- Phần M7 (`moc_fact_states`) chuyển đích và để dấu theo cùng quy tắc ở phiếu M7, **không** thuộc phiếu này; M2 gọi ca dùng của M7 trong cùng giao dịch khi mô-đun M7 có mặt (N11), ngược lại bỏ qua.

## Bất biến

1. **Gộp chuyển đích trong một giao dịch.** Ví dụ: hai trường M2 trỏ X, một trường khác vốn trỏ Y; gộp X vào Y → cả ba trỏ Y; ngắt giữa chừng → cả ba còn như cũ.
2. **Hoàn tác trả đúng đích đã chuyển.** Ví dụ: hoàn tác gộp trả hai trường về X, giữ trường vốn trỏ Y ở Y.
3. **Hồ sơ bị gộp giữ ID.** Còn dòng `objects` và một chuyển hướng; đọc X qua chuyển hướng ra Y. Ví dụ: gói cũ có ID X vẫn phân giải ra Y.
4. **Xóa vĩnh viễn không chặn bởi giá trị còn trỏ tới.** Ví dụ: hai giá trị M2 trỏ X, xóa vĩnh viễn X → thành công, X còn dấu `purged_stub`, hai giá trị giữ ID X.
5. **Mỗi giá trị còn trỏ tới đích đã dọn có đúng một việc.** Ví dụ: hai giá trị → hai việc `wiki_ref_purged` khác `dedupe`; chạy lại xóa hay mở lại kho không sinh việc thứ ba.
6. **Đọc giá trị trỏ stub không lỗi.** Trả đích ở trạng thái đã dọn kèm cờ để giao diện hiện «không còn», không hiện nội dung cũ.
7. **Xóa dòng `objects` vẫn bị chặn.** Ví dụ: thao tác xóa trực tiếp hàng `objects` của hồ sơ có `wiki_attribute_refs` trỏ tới → cơ sở dữ liệu từ chối.

## Bảng ca

| # | Ca | Kết quả bắt buộc |
|---|---|---|
| 1 | Hai trường M2 trỏ X, một trường trỏ Y; gộp X vào Y | Cả ba trỏ Y |
| 2 | Hoàn tác ca 1 | Hai trường về X, một trường ở Y |
| 3 | Ngắt giữa lúc chuyển đích (điểm ngắt P-A14) | Cả ba còn trỏ như trước gộp; mở lại gộp lại được |
| 4 | Gộp X vào Y rồi đọc ID X | Ra Y |
| 5 | Xóa vĩnh viễn X còn hai giá trị trỏ tới | Thành công; `purged_stub`; hai giá trị giữ ID X |
| 6 | Như 5 | Hai việc `wiki_ref_purged`, `dedupe` khác nhau |
| 7 | Chạy lại ca 5 sau ngắt | Không sinh thêm việc |
| 8 | Đọc giá trị trỏ stub | Cờ đã dọn; không nội dung |
| 9 | Xóa hàng `objects` của X còn đích trỏ | Cơ sở dữ liệu từ chối (trigger của `objects` và khóa ngoại); ca dùng không có đường xóa dòng |
| 10 | Hàm đếm chỗ dùng của X (hộp xác nhận) | Đúng số giá trị M2 đang trỏ |
| 11 | Gộp khi mô-đun M7 tắt | Chỉ M2 chuyển đích; không lỗi |
| 12 | Gộp hồ sơ vào chính nó, hoặc vào hồ sơ đã gộp | `input.invalid` (chính nó), `conflict.state` (đã gộp); không ghi |
| 13 | Gộp X vào Y rồi xóa vĩnh viễn Y | Giá trị từng trỏ X (nay trỏ Y) giữ ID Y và có việc; chuyển hướng của X vẫn đi tới Y đã dọn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (ca dùng gộp, hoàn tác, xóa vĩnh viễn phía M2, hàm đếm chỗ dùng, bộ thử). Gọi ca dùng xóa vĩnh viễn của N1 (không ghi bảng của phần khác). Không chạm `n1_vault/`, `m07_moc/`, `app/`, `src-tauri/`, migration (bảng đã có từ P-M02).

## Hợp đồng

Không đổi lệnh hay hợp đồng đọc. Sự kiện `wiki.profile_merged` đã có ở `wiki.v1`; phát đúng như hợp đồng.

## Dữ liệu

Không migration. Ghi `wiki_merges`, `wiki_redirects`, `wiki_attribute_refs` (chuyển `target_id`), hàng việc `review_queue` mã `wiki_ref_purged`.

## Miền hỗ trợ

- Trong miền: hồ sơ cùng một kho; gộp và xóa trong một Truyện hoặc Dùng chung.
- **Ngoài miền:** gộp chéo hai kho; giá trị trỏ đối tượng không phải hồ sơ Wiki; hồ sơ dọn ở kho khác; phần M7; hộp xác nhận (giao diện).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: bất biến nói lại kèm ví dụ số, ca đỏ cho từng ô; phiên đầu chỉ nộp kế hoạch)
- [x] Gộp và hoàn tác (ca 1 đến 4, 11, 12)
- [x] Xóa vĩnh viễn, việc cần xử lý (ca 5 đến 10, 13)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] 13 ca có bộ thử, đỏ trước khi sửa (ca 9 hồi quy, xanh trên mã cũ)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Giao diện gộp và hộp xác nhận; phần M7; chiếu tìm kiếm khi gộp hay xóa; đề xuất «có thể trùng» (`wiki_duplicate`); gộp tự động.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu + 5/5 mục phiếu + 1/1 mục Rust. Phiên tiếp tục đọc 5/5 mục bước và xác nhận kèm điều kiện trên PR #253. Đọc thêm mục tự duyệt L3, hướng dẫn A02-1, DDL và sổ chủ liên quan, chữ ký giao dịch/sự kiện N1, `wiki.v1` và phần đọc/kiểm `ref` ở `m02_wiki/value.rs` để đối chiếu chủ ghi, điểm ngắt và cách đọc stub.
- **Đã xong** Commit `d67cb6c`. Gộp, phân giải ID cũ, hoàn tác theo đúng vị trí lưu ở `moved_links`, đếm giá trị và dọn hồ sơ. Bộ dọn N1 giữ ID đích, bỏ nội dung M2, phát cờ stub khi đọc và gọi ca dùng N2 ghi một việc cho mỗi giá trị. Chủ dự án đã cho phép bổ sung điểm nối N2 trong cùng giao dịch.
- **Kiểm** Commit đỏ `351953e`. Ca 1/11 còn hai đích X; ca 2 không trả hai vị trí về X; ca 3/7 hụt điểm ngắt; ca 4 phân giải ra X; ca 5 còn nội dung; ca 6/13 thiếu việc; ca 8 thiếu cờ; ca 10 đếm 0; ca 12 thiếu hai mã lỗi. Ca 9 hồi quy, xanh trên mã cũ. 16 bộ thử cho 13 ca đạt, gồm nhật ký thật, mở lại sau ngắt, gửi lại cùng `op_id` trong một lần chạy và chặn sửa stub. Rust toàn workspace, DDL, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt.
- **Còn mở** Ca dùng M7 và phần giao diện thuộc phiếu sau. Kết quả CI theo PR.
- **Tiêu hao** Hai phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.

**Câu hỏi cho chủ dự án**

- Hàng `wiki_profiles` tối thiểu còn giữ khóa ngoại cho chuyển hướng và nhật ký. M2 tháo liên kết thân bài; dữ liệu Doc do N3 sở hữu. Khi bổ sung vòng đời thân bài Wiki, N3 sẽ dọn Doc ở cùng lượt lưu trữ/xóa hay bằng ca dùng riêng?
- Gộp giới hạn trong cùng phạm vi Truyện hoặc Dùng chung. Trường hợp gộp từ Truyện sang Dùng chung cần TL xác định quy tắc phạm vi truy cập nếu đưa vào miền.
