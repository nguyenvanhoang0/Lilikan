# P-B29 · Nối màn Tìm kiếm với lệnh thật và mở đích kết quả

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** màn của [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), `src-tauri/src/` (lệnh tìm), cầu `app/src/lib/bridge/`.
- **Bản sửa của** Không có. Dự kiến từ kế hoạch đợt 2 (09/12), viết 18/12.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Codex (nguyenvanhoang0)
- **Cần có trước** [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-C18](P-C18-tim-loc-loai-ban-thao-va-so-dem.md), [P-C15](P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md); **Mở khóa** [P-B54](P-B54-vong-doi-worker-tim-kiem.md)

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B29`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Hợp đồng | 47–50 | 40 |
| 2 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 59–67 | 177 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/target.rs` | dòng 58–175 | 58–175 | 465 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 64–67 | 64–67 | 161 |

## Mục tiêu

Màn Tìm kiếm chạy trên kho thật: gõ «ông Sáu» trả kết quả và dòng đếm từ `search_query`; bấm một kết quả mở đúng bản, đúng đoạn qua `search_target_resolve`, và báo đúng trạng thái khi đích đã đổi, đã xóa hay mốc đã dọn.

## Phạm vi sửa

`src-tauri/src/` (đăng ký `search_query`, `search_status`, `search_target_resolve` nếu chưa có; không SQL, không nghiệp vụ), `app/src/lib/bridge/`, `app/src/app/` phần màn của P-B27 chỉ khi cần đổi chỗ gọi.

Chủ dự án đã xác nhận thêm hai thành phần ở `app/src/lib/features/search/`, ca và ảnh ở `app/tests/`, cùng phần đọc mốc cũ chỉ đọc trong `crates/lilikan-core/src/foundation/n5_search/`.

Bổ sung dữ liệu ngữ cảnh Thư viện ở N2 và trong hợp đồng lệnh Kệ. Vòng đời bộ nhận nền của phiên thuộc P-B54.

## Hợp đồng

- `search_query` với `doc_kinds` và `counts` (P-C18); `search_status`; `search_target_resolve` gọi `resolve_search_target` (P-C15). Req của `search_target_resolve` mang hit đã nhận và lựa chọn bản (bản chính hay mốc của hit); Res mang `doc_id`, `revision_id`, vị trí và `[n5.search] target_status`.
- Mở đích dùng đường mở Doc sẵn có của Soạn thảo, đặt con trỏ theo offset UTF-16.
- `lib_shelf_list` trả thêm `library_context_id` cho phạm vi Nháp cấp Thư viện. `search_status` chỉ đọc trạng thái.

## Quyết định của TL

- 18/12: giữ cách N5 tự chọn theo dấu truy vấn. Ẩn «Tìm có dấu» ở v0. Nguồn Wiki chỉ dùng mẫu đến P-B42.
- 18/12: thêm ca Doc dời, đường về mốc cũ đứt, báo `notfound.object` và vẫn mở được bản chính. Khi `da_doi`, mở chỗ gần nhất hoặc đầu Doc theo P-C15 và hiện ghi chú. [Quyết định TL trên #397](https://github.com/nguyenvanhoang0/Lilikan/pull/397#issuecomment-7844886984)
- 19/12 20:38. Nghiệm thu P-B29 trên kho thử đã bắt kịp chỉ mục. Khi `updating = true`, màn hiện «Đang cập nhật chỉ mục». P-B54 nhận bước Người kiểm trên Chương thật và phần chỉ mục bắt kịp sau commit. [Quyết định TL trên #397](https://github.com/nguyenvanhoang0/Lilikan/pull/397#issuecomment-7868135068)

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
- [x] Bộ thử cập nhật chỉ mục của kho thử trước khi gọi IPC. `search_query` tìm được Chương đã lưu và `search_target_resolve` mở đúng mốc, đúng offset UTF-16.
- [x] Đọc `search_status` giữ nguyên phần việc chờ. Khi `updating = true`, màn hiện «Đang cập nhật chỉ mục» ngay cả trước khi nhập truy vấn.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #397, Hà Đạt, gộp 1c57061 20/12).

## Không làm

Mức Chuyên sâu (P-T07, đợt 4); Toàn kho; giờ cập nhật chỉ mục. Vòng đời bộ nhận, chỉ mục bắt kịp sau commit và bước Người kiểm tìm trên Chương thật đã chuyển sang P-B54 ca 1.

## Bàn giao

- Đã đọc 12/12 mục bắt đầu, 5/5 mục tiếp tục, 4/4 mục phiếu và mỗi mục Rust, TypeScript. Đọc thêm quyết định TL 19/12 20:38, nhắc TL 20/12 và P-B54 ca 1 để xác nhận nghiệm thu và thứ tự.
- Đã xong. Ba lệnh Tìm kiếm dùng chỉ mục của kho, giữ mặc định nháp đang mở, phân trang và mở đúng bản. Mở khóa P-B54. Bộ thử chuẩn bị chỉ mục trước khi tìm. `search_status` chỉ đọc. [Mã bộ nhận để P-B54 dùng](https://github.com/nguyenvanhoang0/Lilikan/blob/4e2537a66557b24ff68d9ba8f85b5fe0d7848e99/src-tauri/src/search/worker.rs)
- Kiểm. Ca IPC lưu và tìm Chương trong kho thử đã bắt kịp chỉ mục, rồi giải đích tại offset UTF-16 6. Ca Playwright kiểm `updating = true` trước truy vấn. Kiểm Rust toàn workspace qua CI vì máy Cloud thiếu thư viện GTK. [Checks](https://github.com/nguyenvanhoang0/Lilikan/pull/397/checks)
- Còn mở. Phiếu `dang_lam` theo quyết định TL. Nhờ Hà duyệt phần đổi của vòng bổ sung. Bước Người kiểm trên Chương thật đã sang P-B54. Duyệt hình B5 trên WebView2 còn ở nợ hình. Thử lại sau lỗi chỉ mục chuyển phiếu riêng.
- Tiêu hao. 5 phiên. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo.

### Chỗ lệch bản sao

B5 `1797521026-cef4` (B5 đồng bộ `1797408574-7b73`). Giữ khung P-B27. Ẩn Wiki và nút «Tìm có dấu» trên kho thật theo chốt TL. Nút dựng lại chờ P-B24. Ảnh thường và 360 px hiện phạm vi «Nháp» trong `app/tests/fixtures/p-b29/`.

**Câu hỏi cho chủ dự án.** Không còn câu hỏi trong lượt này.

**Tự kiểm.** Đã đọc các quyết định trên phiếu và PR. Ca «Đang cập nhật» là ca hồi quy của hành vi có sẵn. Bộ thử chuẩn bị chỉ mục tại gốc dữ liệu. Phần bắt kịp sau commit và thử lại theo chốt TL đã ghi ở trên.
