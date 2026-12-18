# P-B29 · Nối màn Tìm kiếm với lệnh thật và mở đích kết quả

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** màn của [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), `src-tauri/src/` (lệnh tìm), cầu `app/src/lib/bridge/`.
- **Bản sửa của** Không có. Dự kiến từ kế hoạch đợt 2 (09/12), viết 18/12.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** Codex (nguyenvanhoang0)
- **Cần có trước** [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-C18](P-C18-tim-loc-loai-ban-thao-va-so-dem.md), [P-C15](P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B29`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Hợp đồng | 47–50 | 40 |
| 2 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 59–67 | 177 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/target.rs` | dòng 58–160 | 58–160 | 363 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 64–67 | 64–67 | 152 |

## Mục tiêu

Màn Tìm kiếm chạy trên kho thật: gõ «ông Sáu» trả kết quả và dòng đếm từ `search_query`; bấm một kết quả mở đúng bản, đúng đoạn qua `search_target_resolve`, và báo đúng trạng thái khi đích đã đổi, đã xóa hay mốc đã dọn.

## Phạm vi sửa

`src-tauri/src/` (đăng ký `search_query`, `search_status`, `search_target_resolve` nếu chưa có; không SQL, không nghiệp vụ), `app/src/lib/bridge/`, `app/src/app/` phần màn của P-B27 chỉ khi cần đổi chỗ gọi.

Chủ dự án đã xác nhận thêm hai thành phần ở `app/src/lib/features/search/`, ca và ảnh ở `app/tests/`, cùng phần đọc mốc cũ chỉ đọc trong `crates/lilikan-core/src/foundation/n5_search/`.

## Hợp đồng

- `search_query` với `doc_kinds` và `counts` (P-C18); `search_status`; `search_target_resolve` gọi `resolve_search_target` (P-C15). Req của `search_target_resolve` mang hit đã nhận và lựa chọn bản (bản chính hay mốc của hit); Res mang `doc_id`, `revision_id`, vị trí và `[n5.search] target_status`.
- Mở đích dùng đường mở Doc sẵn có của Soạn thảo, đặt con trỏ theo offset UTF-16.

## Điểm nối

- `P-C18` (#388) → `n5_search/query.rs`: `SearchQueryReq.doc_kinds` (dòng 81), `SearchCounts` (dòng 87), `counts` trong kết quả.
- `P-B27` (#381) → cầu `app/src/lib/bridge/search.ts` (gọi `searchQuery`), cầu mẫu `sample-search.ts`; thay bản mẫu bằng lệnh sinh.
- `P-C15` → `n5_search/target.rs` `resolve_search_target`.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-06).

## Tiến độ

- [x] Ca Playwright đỏ trên cầu mẫu cho từng lệnh
- [x] Đăng ký lệnh ở adapter, nối cầu
- [x] Mở đích và bốn trạng thái
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Kho thử có 120 đoạn khớp, giới hạn 50: màn hiện 50 dòng và «120 đoạn trong 7 Chương (trên 40)»; lọc «Nháp» gọi lại với `doc_kinds = ["draft"]`.
- [x] Bấm kết quả `khop`: Soạn thảo mở đúng Doc, con trỏ ở đầu vùng khớp (đoạn có emoji đứng trước vẫn đúng).
- [x] Kết quả `da_doi`, `bi_xoa`, `ban_cu_da_don`: hiện câu của trạng thái, không mở sai chỗ.
- [ ] **Người kiểm:** trên Windows, tìm có dấu và không dấu trên Chương thật, mở ba kết quả, gõ Telex ngay sau khi mở. (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mức Chuyên sâu (P-T07, đợt 4); Toàn kho; giờ cập nhật chỉ mục.

## Bàn giao

- Đã đọc 12/12 mục bước + 4/4 mục phiếu, thêm 1/1 Rust và 1/1 TypeScript. Đọc thêm phạm vi và nghiệm thu P-B29, Bàn giao và quyết định #381 để nối Chương/Quyển, bảng B5 và README để đối chiếu, khung Bàn giao và danh sách tự duyệt.
- Đã xong: ba lệnh Tauri nối N5. Màn hiển thị số đếm toàn phạm vi và gửi loại bản thảo trước giới hạn. Studio kiểm revision rồi đặt con trỏ UTF-16. Mốc cũ còn tồn tại mở chỉ đọc từ cùng snapshot đã giải đích. Đích đổi hiện thông báo trước khi chuyển tới đoạn lõi đã dò lại. Mã cuối `6a804fa`.
- Kiểm: 9 ca IPC và ca đo B5 xanh trên Chromium có sẵn. Ca đỏ chạm từng lệnh và đường mở mốc cũ. Python, kiểu sinh và bộ kiểm TypeScript đạt. Máy Cloud thiếu thư viện phát triển GTK, xem Checks cho Rust toàn workspace. Ca Windows chờ người kiểm.
- Còn mở: đối chiếu hình B5 trên WebView2, kiểm Telex và tìm trên kho thật ở Windows.
- Tiêu hao: 1 phiên. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo.

### Chỗ lệch bản sao

Bản sao `1797521026-cef4` (B5 đồng bộ `1797408574-7b73`). Giữ thứ tự và kích thước theo khung P-B27. Trên Tauri, nguồn Wiki và nút dựng lại chờ IPC tương ứng. N5 tự bắt kịp chỉ mục, cỡ danh sách giới hạn số hit trả về. Ảnh thường, rỗng, lỗi và cửa sổ hẹp ở `app/tests/fixtures/p-b29/`.

**Câu hỏi cho chủ dự án.** Có cần tham số để ép khớp có dấu với truy vấn toàn chữ không dấu? Hiện N5 tự chọn theo truy vấn. Nháp cấp Thư viện cần nguồn trả ngữ cảnh Thư viện.

**Tự kiểm.** Đã đọc các quyết định dẫn tới từ phiếu và #381. Đã quan sát ca đỏ trước sửa. Sửa ở cầu IPC, nguồn dữ liệu N5 và đường mở theo revision. Các giới hạn giao diện còn lại ghi ở trên.
