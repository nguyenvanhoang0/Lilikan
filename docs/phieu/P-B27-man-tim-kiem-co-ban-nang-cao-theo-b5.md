# P-B27 · Màn Tìm kiếm Cơ bản và Nâng cao theo canvas B5

- **Tạo lúc** 2026-12-15 15:50 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/app/` (trang Tìm kiếm mới, thanh điều hướng), `app/src/lib/bridge/` (cầu tìm và bản mẫu), `app/src/lib/i18n/vi.json`, [P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md) (nguồn thiết kế).
- **Bản sửa của** Không có.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** [P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md) (đã đạt 15/12 16:17), [P-C12](P-C12-tim-co-dau-khong-dau-dung-unicode.md), [P-C15](P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md) (đã xong); **Mở khóa** P-B29 (đăng ký lệnh `search_*` ở adapter, nối vòng đời chỉ mục); P-T07 chờ thêm hợp đồng đọc M3, M5, M7

## Mục lục đọc

**6 mục · khoảng 6.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B27`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao. Bản sao bảng B5 ở `docs/thiet-ke/bang/B5-Tim-toan-kho.dc.html` (có từ 15/12, PR #257); chữ của bảng ở mục 1. Trang Tìm kiếm trong A0 là bản ghép từ B5 sáng 15/12 (chưa có phạm vi Thư viện và các điều kiện ẩn): khi A0 và B5 khác nhau thì theo B5.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | toàn tệp | 1–182 | 3.096 |
| 2 | `docs/phieu/P-T06-thiet-ke-canvas-tim-toan-kho.md` | Việc cần vẽ | 25–39 | 410 |
| 3 | `docs/phieu/P-T06-thiet-ke-canvas-tim-toan-kho.md` | Bàn giao | 62–70 | 422 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.9. Neo tự động, cấp tổng hợp và quan hệ chưa xác định | 523–548 | 1.992 |
| 5 | `docs/phieu/P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md` | Nội dung cần làm | 21–27 | 132 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 30–82 | 30–82 | 244 |

Ngoài bảng: `docs/phat-trien/hop-dong/lenh_nen_v0.toml` dòng của `search_query`, `search_status`, `search_index_rebuild`; `docs/phat-trien/hop-dong/doc/wiki.v1.toml` mục `find_by_name`; `app/src/lib/bridge/commands.ts` (cách thêm một bộ lệnh và bản mẫu).

## Mục tiêu

Tác giả vào Tìm kiếm, gõ «ông Sáu», thấy Hồ sơ Wiki rồi Bản thảo gom theo Chương với vùng khớp được tô, đổi có dấu và không dấu một chạm, xem nhanh chỉ đọc, mở đúng đoạn theo bốn trạng thái đích của P-C15, và (mức Nâng cao) thu hẹp bằng điều kiện, đổi cấp kết quả. Kiểm bằng ca Playwright trên cầu mẫu và bảng Nghiệm thu.

## Việc cần làm

1. **Trang Tìm kiếm.** Tuyến `search` và đích cho nút Tìm kiếm ở thanh điều hướng. «Trở lại vùng viết» và Esc giữ truy vấn (trong bộ nhớ của app, không ghi đĩa). Nút đoạn «Mức» Cơ bản và Nâng cao ở đầu trang; đổi mức không xóa điều kiện.
2. **Ô tìm và «Trong».** Phạm vi: Truyện đang mở (mặc định), Quyển, Chương, Thư viện (bản thảo độc lập) theo `search_query.scope`. «Toàn kho» **không dựng** (chờ chủ dự án). Nhãn «Khớp có dấu» hoặc «Khớp không dấu» kèm lý do và một đường đổi; ✕ xóa truy vấn.
3. **Bốn cấp.** Dòng «Tìm, Phạm vi, Khớp, Kết quả» trên danh sách, đổi theo từng thao tác (17 §6.9).
4. **Kết quả.** Hồ sơ Wiki trước (`wiki.v1.find_by_name`, gộp theo ID, ghi «khớp tên» hoặc «khớp bí danh», chỉ bí danh đã xác nhận, tối đa 20), rồi Bản thảo gom theo Chương (Cơ bản) hoặc theo Đoạn, Chương, Quyển (Nâng cao). Đoạn trích tô vùng `match_utf16` (nửa mở [đầu, cuối) theo UTF-16, khớp trực tiếp với chỉ số chuỗi JavaScript); hai lượt khớp chồng nhau tô vùng gộp. Mỗi trang 25 mục; ở Nâng cao chọn 25, 50, 100 (lựa chọn của giao diện).
5. **Nâng cao.** «＋ Thêm điều kiện»: Nguồn, Loại bản thảo, Nhãn hồ sơ (đọc từ `wiki_type_catalog`, có nhãn tự tạo). **Không dựng** Trạng thái Chương, Bản, Thẻ ở v0 (chưa có dữ liệu để lọc đúng); Truyện chỉ khi có Toàn kho. «Kết quả theo», «Sắp xếp», dải mật độ theo Chương. Mục Chuyên sâu (quan hệ, mốc, mệnh đề) không hiện (P-T07).
6. **Xem nhanh chỉ đọc.** ‹ Đoạn k / N › (← →), ↑ ↓ sang kết quả khác. «Mở ở đoạn này» (mốc trong kết quả) và «Mở bản chính hiện tại» (chế độ tip) gọi điểm mở của P-C15; bốn trạng thái `khop`, `da_doi`, `bi_xoa`, `ban_cu_da_don` và lỗi `notfound.object` («Không mở được mốc của đoạn này») mỗi cái một câu và một việc làm tiếp; chữ cho tác giả không hiện mã.
7. **Trạng thái chỉ mục.** Đã cập nhật, đang cập nhật (`search_status.updating`: kết quả có thể chưa có thay đổi vừa lưu, tự làm mới khi xong), đang dựng lại sau phục hồi (khung chờ có thanh chạy), chưa có chỉ mục (nút «Dựng chỉ mục» gọi `search_index_rebuild`).
8. **Rỗng và không có kết quả.** Ghi đủ truy vấn, phạm vi và số điều kiện; nút theo việc còn làm được («Tìm không dấu», «Bỏ hết điều kiện»).
9. **Cầu và bản mẫu.** Thêm bộ lệnh tìm vào `app/src/lib/bridge/` cùng bản mẫu (bốn trạng thái chỉ mục, năm tình huống đích, kết quả nhiều Chương, đoạn có ký tự ngoài BMP) cho Playwright; bản Tauri thật chỉ đăng ký tên, nối thật là P-B29.

Ví dụ: truy vấn «ông Sáu» trong Mùa gió chướng, kết quả đầu là đoạn «Ông Sáu đứng đợi…» với `match_utf16` = [0, 7); mark phủ đúng bảy đơn vị UTF-16, kể cả khi đoạn có chữ Hán hay emoji đứng trước.

## Phạm vi sửa

`app/src/app/` (trang Tìm kiếm, tuyến, thanh điều hướng), `app/src/lib/features/search/` (mới), `app/src/lib/ui/` (chỉ thành phần dùng chung còn thiếu: nút đoạn, ô chọn nhiều có ô lọc, thanh phân trang, theo catalog), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`. Không chạm `src-tauri/`, `crates/`, `docs/phat-trien/`.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu hay schema. Giao diện chỉ dùng trường `search_query` đang trả (đoạn, `segment_key`, `match_utf16`, tiêu đề Quyển, Chương, `revision_id`). Số đếm và mẫu số chưa có ở hợp đồng; xem Cần chốt.

## Dữ liệu

Không migration. Bản mẫu chỉ ở `app/`.

## Miền hỗ trợ

- Trong miền: truy vấn có dấu và không dấu theo `bo_dau.py` v1; đoạn dài, nhiều chỗ khớp (chỉ tô vùng đầu tiên hoặc vùng gộp); vùng tô UTF-16 với ký tự ngoài BMP; Chương đã xóa, đã dời, mốc cũ đã dọn (P-C15).
- Ngoài miền: Toàn kho nhiều Truyện; lọc Trạng thái Chương, Bản, Thẻ; số lần khớp trong một đoạn; tìm quan hệ, cảnh, mốc (P-T07).
- **Đã chốt 18/12 (chủ dự án đồng ý đề xuất TL; trước là dòng Cần chốt của B5):**
  - (a) Dòng đếm: `search_query` trả thêm `counts` gồm `segments` (tổng đoạn khớp), `chapters_matched`, `chapters_in_scope` (mẫu số X) và `drafts_matched`, tính trên toàn phạm vi, không trên phần đã cắt giới hạn (lõi ở [P-C18](P-C18-tim-loc-loai-ban-thao-va-so-dem.md)). Hiện «N đoạn trong M Chương (trên X)»; Nháp đếm riêng, không vào mẫu số. Cầu mẫu có `counts`.
  - (b) Lọc Loại bản thảo: `search_query` nhận `doc_kinds` theo `[n5.search] doc_kind` (`chapter`, `draft`), lõi lọc trước khi cắt giới hạn (P-C18).
  - (c) Giờ cập nhật chỉ mục: không hiện ở v0; hiện «Chỉ mục đã cập nhật» không giờ.
  - (d) «2 chỗ khớp trong đoạn này»: bỏ ở v0.
  - (e) «Đoạn k» lấy từ `segment_key`.
  - (f) Toàn kho: chưa làm đợt này.
  - (g) Nhãn loại Wiki: đọc từ danh mục, khóa `vi.json` theo mã loại.
  - (h) Mở đích: lệnh `search_target_resolve` (đã thêm vào `lenh_nen_v0.toml`) gọi `resolve_search_target` của P-C15; adapter ở [P-B29](P-B29-noi-man-tim-lenh-that.md). Phiếu này gọi qua cầu mẫu.

## Tiến độ

- [x] Trang Tìm kiếm, ô tìm, «Trong», trạng thái chỉ mục
- [x] Kết quả, vùng tô, dòng bốn cấp, phân trang
- [x] Nâng cao, xem nhanh, hai nút mở và bốn trạng thái đích
- [x] `vi.json`, ca Playwright, Bàn giao

## Nghiệm thu

- [x] Ca: «ông Sáu» → Hồ sơ Wiki trước, Bản thảo gom Chương; mỗi dòng đúng số đoạn đã nhận; hồ sơ có hai bí danh hiện một dòng («khớp bí danh» khi khớp bí danh).
- [x] Ca: `match_utf16` [đầu, cuối) tô đúng, gồm đoạn có emoji hoặc chữ Hán đứng trước, và vùng gộp khi hai lượt khớp chồng nhau.
- [x] Ca: đổi có dấu ↔ không dấu một chạm; gõ không dấu khớp cả chữ có dấu, đoạn ghi «không dấu» ở xem nhanh.
- [x] Ca: năm tình huống đích (bình thường, bản chính đã đổi, Chương đã xóa, mốc đã dọn, Doc đã dời mốc đứt) × hai nút mở ra đúng bảng B5, mỗi trạng thái một câu và một việc làm tiếp.
- [x] Ca: bốn trạng thái chỉ mục; đang dựng lại thì thay kết quả bằng khung chờ; «Dựng chỉ mục» gọi đúng lệnh một lần.
- [x] Ca: «Trở lại vùng viết» rồi quay lại vẫn giữ truy vấn; Esc cùng hiệu quả.
- [x] Ca: Nâng cao có điều kiện, «Kết quả theo» đổi Đoạn, Chương, Quyển giữ lựa chọn; về Cơ bản thì điều kiện giữ nhưng không áp và băng báo số điều kiện; không có Trạng thái Chương, Bản, Thẻ, Toàn kho.
- [x] Ca: bàn phím (↑ ↓ ← →, Tab) tới đủ điều khiển; năm chủ đề đọc được.
- [ ] **Người kiểm:** chủ dự án xem trên Windows (độ mượt khi gõ, hình theo B5); phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md). (chờ người kiểm)
  - Để trống khi đóng 18/12: chủ dự án chưa xem trên Windows; phần hình đã ghi dòng P-B27 vào sổ nợ hình, không chặn đóng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (xem Checks trên PR)
  - Để trống theo quy tắc tạm CI Windows (`duyet-pr.md` §1): CI 4/5 trên `591ee3c`, job Lõi Rust Windows chỉ đỏ ở nhóm ca b17, b33, b34 sau hai lần chạy lại, cùng các ca đỏ trên `main`; PR không chạm `src-tauri`. Các lệnh kiểm khác đạt (duyệt vòng 2 của Hà). Ghi 18/12 khi chủ dự án nói gộp.

## Không làm

Nối lệnh thật và vòng đời chỉ mục (P-B29); mức Chuyên sâu ([P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)); Toàn kho; lọc Trạng thái Chương, Bản, Thẻ; số lần khớp trong đoạn; thay thế hay tìm trong Wiki linh hoạt; đổi hợp đồng.

## Bàn giao

- Đã đọc: 6/6 mục bước + 6/6 mục phiếu. Đọc thêm B5 HTML (điều kiện, dải và chế độ chữ), mục phạm vi của phiếu, Picker, cầu mẫu và ca hiện hành để sửa tại điểm nối. Áp dụng báo cáo vòng 1 và các chốt ngày 18/12 trên PR #381.
- Phiên bản canvas của B5 đã dựng theo: bản sao `1797521026-cef4` (B5 chép ở lần `1797408574-7b73`).
- Đã xong: bộ lọc thêm mới chọn hết, bỏ chọn hết trả 0 cho nguồn tương ứng và vẫn tính khi tạm ngưng ở Cơ bản. Dải mật độ nhận phím, mở nhóm và đặt focus khi kích hoạt. Bí danh ghi «chưa xác nhận», có «Về tìm chữ». Picker dùng chung, phân trang ẩn ở một trang, Quyển hiện 5 Chương đầu. Đã cập nhật 5 ảnh.
- Kiểm: Playwright `tests/search.spec.js --grep 'R1 '` đỏ 8 ca trên `941ef50`, xanh 8 ca sau sửa. `cargo fmt/clippy/test`, SQLite, hợp đồng, `tools/check_*.py`, `pnpm check/lint/format:check` đạt. CI xem trên PR #381. Người kiểm Windows còn chờ.
- Còn mở: P-B29 nối adapter và mở đích thật. Đã chốt dùng `lib_chapter_list` theo phạm vi/ngữ cảnh, nối `SearchHit.source_id` với `Chapter.doc_id`, lấy thông tin Quyển từ `lib_story_get`.
- Tiêu hao: hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo trong phiên Codex; 2 phiên.

### Chỗ lệch bản sao

- Theo P-C18, mẫu số là Chương chưa Lưu trữ trong phạm vi. Cầu mẫu bỏ hit Lưu trữ, giữ mẫu số trước khi lọc, và bỏ phần Chương trong Thư viện hoặc khi chỉ lọc Nháp.
- Dải dùng hit của fixture. P-B29 chỉ hiện số 0 khi có đủ dữ kiện cho Chương đó. Cửa sổ 360 px xếp hai vùng dọc, dùng token gần nhất. Nhãn giờ chỉ mục bỏ theo chốt 18/12.

**Câu hỏi cho chủ dự án:** Nguồn thứ tự và ID đã chốt ở trên. Nếu P-B29 cần số đoạn đủ từng Chương khi hit bị cắt, ghi việc bổ sung hợp đồng N5.

**Đóng 18/12 (TL):** Đã gộp 18/12 16:17 (`be81954`, PR #381) theo lệnh chủ dự án, sau duyệt vòng 2 Đạt của Hà trên `591ee3c` (Thường, L3; TL giữ Hạng Thường ở [quyết định trên #381](https://github.com/nguyenvanhoang0/Lilikan/pull/381#issuecomment-7835676475)). TL gộp `main` vào nhánh (`1ef9308`) để gỡ xung đột sổ nợ hình. CI 4/5: Lõi Rust Windows đỏ b17, b33 theo quy tắc tạm `duyet-pr.md` §1. Còn ô Người kiểm hình trên Windows. Mở khóa P-B29 (còn chờ P-C18).
