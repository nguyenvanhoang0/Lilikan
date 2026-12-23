# P-B87 · Đăng ký nguồn tìm của Ý tưởng và Wiki vào chỉ mục của app

- **Tạo lúc** 2026-12-22 20:20 (UTC+07:00)
- **Ảnh hưởng đến** `src-tauri/src/backup.rs`, worker chỉ mục của [P-B54](P-B54-vong-doi-worker-tim-kiem.md) (#484), [P-B41](P-B41-lenh-tauri-y-tuong.md), [P-B42](P-B42-lenh-tauri-wiki.md), màn Tìm kiếm ([P-B29](P-B29-noi-man-tim-lenh-that.md)).
- **Bản sửa của** Không có. Câu hỏi 1 của mô phỏng P-B41 (#585), chủ dự án đồng ý mở phiếu 22/12 20:03. Hai bộ chiếu `IdeaSearchProjector`, `WikiSearchProjector` đã có ở lõi nhưng app chỉ chốt sổ mặc định, vốn chỉ có bản văn.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B54](P-B54-vong-doi-worker-tim-kiem.md) ([P-C11](P-C11-cap-nhat-fts5-sau-khi-ghi.md), [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md), [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md) đã gộp); **Mở khóa** P-B46, P-B47 (dự kiến)

## Mục lục đọc

**6 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B87`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup.rs` | dòng 30–145 | 30–145 | 349 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 28–70 | 28–70 | 166 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/projectors.rs` | dòng 74–110 | 74–110 | 123 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 192–300 | 192–300 | 394 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 165–225 | 165–225 | 253 |
| 6 | `app/src/lib/bridge/tauri-search.ts` | dòng 16–40 | 16–40 | 66 |

## Mục tiêu

Tác giả ghi ý «Trả kiếm bên cầu», gắn thẻ «Kết truyện», trong thân ý không có hai chữ đó. Tìm «kết truyện» trong danh sách Ý tưởng của app đang chạy: ra đúng ý. Hiện nay chỉ tìm được theo chữ trong thân.

## Điểm nối

- `SearchProjectors::register`, `SearchIndex::bind` (chốt một lần cho mỗi lượt mở kho).
- Chỗ chốt sổ: `src-tauri/src/backup.rs` (sau phục hồi) và worker của P-B54 (phiên thường). TL điền dòng của worker khi P-B54 gộp.
- Bên dùng: `search_ideas` đọc hit `source_kind = "idea"`; màn Tìm kiếm bỏ mọi hit không phải bản văn ở `toDocResult`.

## Phạm vi sửa

`src-tauri/src/` (một hàm dựng sổ dùng chung, các chỗ chốt sổ, bộ thử), `app/src/lib/bridge/tauri-search.ts` và bộ thử của nó nếu ca 4 cần. Không sửa N5 và mô-đun: ca đỏ vì lõi thì dừng, báo TL.

## Hợp đồng

- Một hàm `search_projectors()` cạnh `package_codecs()`, đăng ký bản văn, `IdeaSearchProjector`, `WikiSearchProjector`. **Mọi** chỗ chốt sổ trong `src-tauri`, kể cả bộ thử, dùng hàm này; không còn `SearchProjectors::default()` ở nơi khác.
- Mô-đun sau thêm nguồn tìm bằng một dòng ở hàm này.
- Kết quả nhìn thấy ở màn Tìm kiếm không đổi: hit mô-đun không hiện thành Chương hay bản nháp, số đếm giữ nguyên. Lõi tính hit mô-đun vào `limit`, nên cầu nối phải bảo đảm trang bản văn vẫn đủ dòng khi còn kết quả.
- **Lọc ở lõi, không lọc sau:** được thêm trường tùy chọn `source_parts: Option<Vec<String>>` vào `SearchQueryReq` (N5). Có thì câu truy vấn, `limit`, con trỏ trang và số đếm chỉ tính các nguồn đó; bỏ trống thì như cũ. Màn Tìm kiếm gửi nguồn bản văn. Thêm 23/12 (TL, chủ dự án đồng ý 09:08), chạm N5 ngoài làn B nên ghi lý do trong PR.
- Không đổi tên lệnh, mã lỗi hay schema.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; mở kho thường, mở sau phục hồi, nhập gói vào kho đang mở.
- Ngoài miền: chỉ mục dựng trước phiếu này của kho đã có ý hoặc hồ sơ (chưa bản nào có giao diện tạo hai loại này); người thử dựng lại chỉ mục.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Hàm dựng sổ và các chỗ chốt sổ
- [ ] Trang kết quả bản văn, Bàn giao

## Nghiệm thu

- [ ] Ca 1 · Phiên thường: tạo ý, gắn thẻ, chờ worker bắt kịp; tìm theo tiêu đề và theo thẻ đều ra.
- [ ] Ca 2 · Tạo hồ sơ «Hạnh» có bí danh «Cô Ba», phục hồi kho từ bản sao lưu: chỉ mục có nguồn `m02_wiki`, tìm «co ba» ở lõi ra hồ sơ.
- [ ] Ca 3 · Lưu trữ ý: tìm không còn ra; khôi phục thì ra lại.
- [ ] Ca 4 · Truyện có 60 đoạn và 10 hồ sơ cùng khớp một chữ, cỡ trang 50: màn Tìm kiếm hiện đủ 50 đoạn ở trang đầu, số đếm chỉ tính bản văn, không có hàng lạ.
- [ ] Ca 5 · Nhập gói có ý và hồ sơ vào kho đang mở: chỉ mục bắt kịp thì tìm ra.
- [ ] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh.

## Không làm

Hiện nhóm Ý tưởng, Hồ sơ Wiki trên màn Tìm kiếm; nguồn tìm của Timeline, Mệnh đề; nút dựng lại chỉ mục.

## Bàn giao
