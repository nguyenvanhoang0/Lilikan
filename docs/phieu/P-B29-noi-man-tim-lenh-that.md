# P-B29 · Nối màn Tìm kiếm với lệnh thật và mở đích kết quả

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** màn của [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), `src-tauri/src/` (lệnh tìm), cầu `app/src/lib/bridge/`.
- **Bản sửa của** Không có. Dự kiến từ kế hoạch đợt 2 (09/12), viết 18/12.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** bi_chan · **Nhận** Codex (nguyenvanhoang0)
- **Cần có trước** [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-C18](P-C18-tim-loc-loai-ban-thao-va-so-dem.md), [P-C15](P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B29`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Hợp đồng | 47–50 | 40 |
| 2 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 59–67 | 177 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/target.rs` | dòng 58–175 | 58–175 | 465 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 64–67 | 64–67 | 140 |

## Mục tiêu

Màn Tìm kiếm chạy trên kho thật: gõ «ông Sáu» trả kết quả và dòng đếm từ `search_query`; bấm một kết quả mở đúng bản, đúng đoạn qua `search_target_resolve`, và báo đúng trạng thái khi đích đã đổi, đã xóa hay mốc đã dọn.

## Phạm vi sửa

`src-tauri/src/` (đăng ký `search_query`, `search_status`, `search_target_resolve` nếu chưa có; không SQL, không nghiệp vụ), `app/src/lib/bridge/`, `app/src/app/` phần màn của P-B27 chỉ khi cần đổi chỗ gọi.

Chủ dự án đã xác nhận thêm hai thành phần ở `app/src/lib/features/search/`, ca và ảnh ở `app/tests/`, cùng phần đọc mốc cũ chỉ đọc trong `crates/lilikan-core/src/foundation/n5_search/`.

Vòng 1 bổ sung dữ liệu ngữ cảnh Thư viện ở N2 và trong hợp đồng lệnh Kệ để sửa Chặn 3. Lượt chạy N5 nền dùng vòng đời phiên Tauri để sửa Chặn 6.

## Hợp đồng

- `search_query` với `doc_kinds` và `counts` (P-C18); `search_status`; `search_target_resolve` gọi `resolve_search_target` (P-C15). Req của `search_target_resolve` mang hit đã nhận và lựa chọn bản (bản chính hay mốc của hit); Res mang `doc_id`, `revision_id`, vị trí và `[n5.search] target_status`.
- Mở đích dùng đường mở Doc sẵn có của Soạn thảo, đặt con trỏ theo offset UTF-16.
- `lib_shelf_list` trả thêm `library_context_id` cho phạm vi Nháp cấp Thư viện. `search_status` chỉ đọc trạng thái.

## Quyết định của TL

- 18/12: giữ cách N5 tự chọn theo dấu truy vấn. Ẩn «Tìm có dấu» ở v0. Nguồn Wiki chỉ dùng mẫu đến P-B42.
- 18/12: thêm ca Doc dời, đường về mốc cũ đứt, báo `notfound.object` và vẫn mở được bản chính. Khi `da_doi`, mở chỗ gần nhất hoặc đầu Doc theo P-C15 và hiện ghi chú. [Quyết định TL trên #397](https://github.com/nguyenvanhoang0/Lilikan/pull/397#issuecomment-7844886984)

## Điểm nối

- `P-C18` (#388) → `n5_search/query.rs`: `SearchQueryReq.doc_kinds` (dòng 81), `SearchCounts` (dòng 87), `counts` trong kết quả.
- `P-B27` (#381) → cầu `app/src/lib/bridge/search.ts` (gọi `searchQuery`), cầu mẫu `sample-search.ts`; thay bản mẫu bằng lệnh sinh.
- `P-C15` → `n5_search/target.rs` `resolve_search_target`.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-06).

## Tiến độ

- [x] Ca Playwright đỏ trên cầu mẫu cho từng lệnh
- [x] Đăng ký lệnh ở adapter, nối cầu
- [x] Mở đích và các trạng thái theo chốt TL
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Kho thử có 120 đoạn khớp, cỡ trang 50: màn hiện 50 dòng mỗi trang còn kết quả và «120 đoạn trong 7 Chương (trên 40)»; lọc «Nháp» gọi lại với `doc_kinds = ["draft"]`.
- [x] Bấm kết quả `khop`: Soạn thảo mở đúng Doc, con trỏ ở đầu vùng khớp (đoạn có emoji đứng trước vẫn đúng).
- [x] Kết quả `da_doi` mở vị trí gần nhất hoặc đầu Doc và hiện ghi chú. `bi_xoa`, `ban_cu_da_don` hiện câu tương ứng.
- [x] Doc đã dời, mốc cũ đứt: báo lỗi của `notfound.object`, nút mở bản chính vẫn dùng được.
- [ ] Chỉ mục bắt kịp sau commit, còn `search_status` chỉ đọc. Chờ bộ nhận nền của [P-B54](P-B54-vong-doi-worker-tim-kiem.md).
- [ ] **Người kiểm:** trên Windows, tìm có dấu và không dấu trên Chương thật, mở ba kết quả, gõ Telex ngay sau khi mở. (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mức Chuyên sâu (P-T07, đợt 4); Toàn kho; giờ cập nhật chỉ mục.

## Bàn giao

- Đã đọc 12/12 mục bắt đầu, 6/6 mục sửa góp ý, 4/4 mục phiếu và 1/1 mục Rust. Đọc thêm duyệt vòng 3, quyết định TL 19/12 và phần Bất biến, Bảng ca của P-B54 để xác định phạm vi tách.
- Đã xong. Giữ ba lệnh Tìm kiếm, mặc định nháp đang mở, phân trang và mở đúng bản. Đã gỡ bộ nhận N5 khỏi phiên cùng các điểm đánh thức lúc mở kho và sau commit. `state.rs` trùng `main`. [Mã bộ nhận để P-B54 dùng](https://github.com/nguyenvanhoang0/Lilikan/blob/4e2537a66557b24ff68d9ba8f85b5fe0d7848e99/src-tauri/src/search/worker.rs)
- Kiểm. Đọc trạng thái hai lần giữ nguyên thế hệ và phần việc đã chờ. Phép thử trên kho thật gọi thân adapter cho thấy `updating` vẫn còn sau commit khi gỡ bộ nhận. Kiểm Rust toàn workspace qua CI vì máy Cloud thiếu thư viện GTK. [Checks](https://github.com/nguyenvanhoang0/Lilikan/pull/397/checks)
- Còn mở. `bi_chan` vì chỉ mục cần bộ nhận của [P-B54](P-B54-vong-doi-worker-tim-kiem.md) để bắt kịp sau commit. Nhờ Hà duyệt phần tách. Người kiểm Windows và duyệt hình B5 trên WebView2 còn chờ. Thử lại sau lỗi chỉ mục chuyển phiếu riêng theo chốt TL.
- Tiêu hao. 4 phiên. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo.

### Chỗ lệch bản sao

B5 `1797521026-cef4` (B5 đồng bộ `1797408574-7b73`). Giữ khung P-B27. Ẩn Wiki và nút «Tìm có dấu» trên kho thật theo chốt TL. Nút dựng lại chờ P-B24. Ảnh thường và 360 px hiện phạm vi «Nháp» trong `app/tests/fixtures/p-b29/`.

**Câu hỏi cho chủ dự án.** P-B54 đang ghi P-B29 là phiếu cần có trước. Cần chốt thứ tự tích hợp vì nghiệm thu P-B29 phải chờ bộ nhận của P-B54.

**Tự kiểm.** Đã đọc các quyết định trên phiếu và PR. Kiểm phần vòng đời từ diff `state.rs` và ca đọc chỉ mục còn việc. Gỡ gốc phụ thuộc của phiên vào bộ nhận. Phần bắt kịp sau commit và thử lại đã ghi ở trên.
