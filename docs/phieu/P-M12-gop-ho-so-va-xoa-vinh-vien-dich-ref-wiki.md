# P-M12 · Wiki: gộp hồ sơ chuyển đích `ref`, xóa vĩnh viễn để dấu và việc cần xử lý

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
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
2. **Hoàn tác trả đúng đích đã chuyển.** Ví dụ: hoàn tác gộp trả hai trường về X, giữ trường vốn trỏ Y ở Y. Nếu tác giả đã thay một giá trị trong nhật ký, hoàn tác trả `conflict.state` và giữ toàn bộ lượt gộp, kể cả khi liên kết mới trùng đích và vị trí cũ.
3. **Hồ sơ bị gộp giữ ID.** Còn dòng `objects` và một chuyển hướng; đọc X qua chuyển hướng ra Y. Ví dụ: gói cũ có ID X vẫn phân giải ra Y.
4. **Xóa vĩnh viễn không chặn bởi giá trị còn trỏ tới.** Ví dụ: hai giá trị M2 trỏ X, xóa vĩnh viễn X → thành công, X còn dấu `purged_stub`, hai giá trị giữ ID X.
5. **Mỗi giá trị còn trỏ tới đích đã dọn có đúng một việc.** Ví dụ: hai giá trị → hai việc `wiki_ref_purged` khác `dedupe`. Nếu giá trị thôi trỏ stub X và stub Y vừa được dọn, mở lại việc cũ với đích Y và cùng ID. Xử lý lại cùng stub giữ trạng thái việc.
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
| 14 | Gộp X vào Y; tác giả bỏ rồi đặt lại đích Y của giá trị A, kể cả ở cùng mili giây với lượt gộp; mở lại kho và hoàn tác | `conflict.state`; A và các giá trị khác giữ đích sau gộp, chuyển hướng và nhật ký vẫn có hiệu lực |
| 15 | Dọn X và xử lý việc của A; tác giả đổi A từ X sang Y; dọn Y rồi gửi lại cùng lượt dọn | Một việc cho A với ID cũ, đích Y và trạng thái mở. Ghi lại cùng stub sau khi giải quyết giữ trạng thái việc |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (ca dùng gộp, hoàn tác, xóa vĩnh viễn phía M2, hàm đếm chỗ dùng, bộ thử). Gọi ca dùng xóa vĩnh viễn của N1 (không ghi bảng của phần khác). Không chạm `n1_vault/`, `m07_moc/`, `app/`, `src-tauri/`, migration (bảng đã có từ P-M02).

## Hợp đồng

Không đổi lệnh hay hợp đồng đọc. Sự kiện `wiki.profile_merged` đã có ở `wiki.v1`; phát đúng như hợp đồng.

## Dữ liệu

Không migration. Ghi `wiki_merges`, `wiki_redirects`, `wiki_attribute_refs` (chuyển `target_id`), hàng việc `review_queue` mã `wiki_ref_purged`.

## Miền hỗ trợ

- Trong miền: hồ sơ cùng một kho; gộp và xóa trong một Truyện hoặc Dùng chung.
- **Ngoài miền:** gộp chéo hai kho; gộp giữa Truyện và Dùng chung (`conflict.state` trước khi ghi); giá trị trỏ đối tượng không phải hồ sơ Wiki; hồ sơ dọn ở kho khác; phần M7; hộp xác nhận (giao diện).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: bất biến nói lại kèm ví dụ số, ca đỏ cho từng ô; phiên đầu chỉ nộp kế hoạch)
- [x] Gộp và hoàn tác (ca 1 đến 4, 11, 12, 14)
- [x] Xóa vĩnh viễn, việc cần xử lý (ca 5 đến 10, 13, 15)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] 15 ca có bộ thử, đỏ trước khi sửa (ca 9 hồi quy, xanh trên mã cũ)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh ([CI của PR #253](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49505590570)).

## Không làm

Giao diện gộp và hộp xác nhận; phần M7; chiếu tìm kiếm khi gộp hay xóa; đề xuất «có thể trùng» (`wiki_duplicate`); gộp tự động.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu, báo cáo duyệt vòng 1 và quyết định TL trên PR #253. Đọc thêm Bất biến, Bảng ca, Miền hỗ trợ, Bàn giao của phiếu và DDL `review_queue` để đối chiếu kết quả và trạng thái việc. Tra đường ghi `ref` trong M2 và đường ghi việc của N2 để sửa đúng chủ bảng.
- **Đã xong** B1 (`cc302b6`) ghi lại lần thay `ref` trong nhật ký gộp, cùng giao dịch với sửa giá trị. Hoàn tác trả `conflict.state` trước mọi cập nhật nếu có giá trị đã thay. B2 (`7950216`) để N2 mở lại cùng hàng việc với stub mới khi stub cũ hết được trỏ tới. Xử lý lại cùng stub giữ ID và trạng thái. Ca sự kiện gộp kiểm thêm nguồn, đích và `op_id`.
- **Kiểm** `cargo test --locked -p lilikan-core 'lifecycle::review_b' -- --nocapture` ở `38ea413` cho 3 đỏ, 2 xanh. Hai ca B1 đỏ vì hoàn tác đổi A và B về X, kể cả cùng thời điểm. Ca B2 đỏ vì việc của A vẫn đóng và mang đích X. Sau sửa, 21 bộ thử cho 15 ô xanh, gồm sửa giá trị ngoài nhật ký, ngắt giữa lượt ghi, stub cũ còn được trỏ và gửi lại cùng stub. Rust toàn workspace, DDL, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt. CI theo PR.
- **Còn mở** Gộp Truyện → Dùng chung thuộc phần thực hiện đầy đủ F7. M2 tháo liên kết thân bài khi dọn hồ sơ. Thời điểm dọn Doc thuộc phiếu vòng đời thân bài có N3 tham gia, theo quyết định TL. M7 và giao diện thuộc phiếu khác.
- **Tiêu hao** Ba phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.

**Câu hỏi cho chủ dự án**

Các câu hỏi của vòng 1 đã được TL chốt trên PR #253.
