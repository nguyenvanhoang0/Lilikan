# P-B87 · Đăng ký nguồn tìm của Ý tưởng và Wiki vào chỉ mục của app

- **Tạo lúc** 2026-12-22 20:20 (UTC+07:00)
- **Ảnh hưởng đến** `src-tauri/src/backup.rs`, worker chỉ mục của [P-B54](P-B54-vong-doi-worker-tim-kiem.md) (#484), [P-B41](P-B41-lenh-tauri-y-tuong.md), [P-B42](P-B42-lenh-tauri-wiki.md), màn Tìm kiếm ([P-B29](P-B29-noi-man-tim-lenh-that.md)).
- **Bản sửa của** Không có. Câu hỏi 1 của mô phỏng P-B41 (#585), chủ dự án đồng ý mở phiếu 22/12 20:03. Hai bộ chiếu `IdeaSearchProjector`, `WikiSearchProjector` đã có ở lõi nhưng app chỉ chốt sổ mặc định, vốn chỉ có bản văn. Sửa 23/12 (TL) theo mô phỏng #700, chủ dự án đồng ý 22:07: ai đánh thức worker, phạm vi N5, ca 4 đủ lớn; cả báo cáo định kì 16:30. [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 2; câu 1 của [P-K07](P-K07-bai-viet-cua-muc-wiki.md) (TL 29/12). Phạm vi rộng thêm nên cần mô phỏng vòng 2. TL sửa theo mô phỏng [#1217](https://github.com/nguyenvanhoang0/Lilikan/pull/1217) 29/12.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #1217 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C11](P-C11-cap-nhat-fts5-sau-khi-ghi.md), [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md), [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md) đã gộp) ([P-B54](P-B54-vong-doi-worker-tim-kiem.md) đã gộp #484); **Mở khóa** ca tìm của [P-B46](P-B46-noi-trang-y-tuong.md)

## Mục lục đọc

**15 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B87`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup.rs` | dòng 32–166 | 32–166 | 439 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 28–70 | 28–70 | 166 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/projectors.rs` | dòng 78–114 | 78–114 | 123 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 192–300 | 192–300 | 394 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 165–225 | 165–225 | 207 |
| 6 | `app/src/lib/bridge/tauri-search.ts` | dòng 16–40 | 16–40 | 66 |
| 7 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 72–86 | 72–86 | 70 |
| 8 | `src-tauri/src/search/wire.rs` | dòng 51–71 | 51–71 | 60 |
| 9 | `app/src/lib/features/search/SearchPage.svelte` | dòng 453–460 | 453–460 | 13 |
| 10 | `app/src/lib/bridge/tauri-search.ts` | dòng 140–150 | 140–150 | 36 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/receipts.rs` | dòng 168–176 | 168–176 | 36 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 210–250 | 210–250 | 102 |
| 13 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 410–454 | 410–454 | 203 |
| 14 | `docs/phat-trien/sqlite/index/0001_n5_tim_kiem.sql` | dòng 1–40 | 1–40 | 226 |
| 15 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 152–215 | 152–215 | 219 |

## Mục tiêu

Tác giả ghi ý «Trả kiếm bên cầu», gắn thẻ «Kết truyện», trong thân ý không có hai chữ đó. Tìm «kết truyện» trong danh sách Ý tưởng của app đang chạy: ra đúng ý. Hiện nay chỉ tìm được theo chữ trong thân.

## Điểm nối

- `SearchProjectors::register`, `SearchIndex::bind` (chốt một lần cho mỗi lượt mở kho).
- Chỗ chốt sổ: `src-tauri/src/backup.rs` (sau phục hồi) và worker của P-B54 (phiên thường). TL điền dòng của worker khi P-B54 gộp.
- **Đánh thức worker** là việc của P-B54 (Quyết định TL ở #484, 23/12): một chỗ chung sau mọi lượt ghi Workspace, gồm lệnh Ý tưởng, Wiki và nhập gói. P-B87 không thêm lời gọi ở từng lệnh; ca 1, 3, 5 kiểm chỗ chung đó. Nhập gói đặt bên nhận `search` về `rebuild_needed`, lượt chạy kế dựng lại từ mọi bộ chiếu.
- Bên dùng: `search_ideas` đọc hit `source_kind = "idea"`; màn Tìm kiếm bỏ mọi hit không phải bản văn ở `toDocResult`.

## Phạm vi sửa

`src-tauri/src/` (một hàm dựng sổ dùng chung, các chỗ chốt sổ, bộ thử), `app/src/lib/bridge/tauri-search.ts` và bộ thử của nó nếu ca 4 cần. `crates/lilikan-core/src/foundation/n5_search/query.rs` (trường `source_parts`), `src-tauri/src/search/wire.rs` và kiểu sinh lại. `n5_search/index.rs`, `rebuild.rs`, `query.rs` (`search_status`) và `docs/phat-trien/sqlite/index/`, chỉ cho điều «Kho đã có chỉ mục cũ» (phiếu cho phép). Kiểu không có `Default`, nên các chỗ dựng `SearchQueryReq` khác ở lõi (`m01_idea/search.rs`, bộ thử của `m01_idea`, `m02_wiki`, `n2_library`, `n5_search`) chỉ thêm `source_parts: None`, không đổi nghiệp vụ. Ca đỏ vì phần khác của lõi thì dừng, báo TL.

## Hợp đồng

- Một hàm `search_projectors()` cạnh `package_codecs()`, đăng ký bản văn, `IdeaSearchProjector`, `WikiSearchProjector`. Hàm trả sổ còn thêm được, vì hai bộ thử thêm bộ chiếu riêng. **Mọi** chỗ chốt sổ trong `src-tauri`, kể cả bộ thử, dùng hàm này; không còn `SearchProjectors::default()` ở nơi khác.
- Mô-đun sau thêm nguồn tìm bằng một dòng ở hàm này.
- **Kho đã có chỉ mục cũ:** app thật nay tạo được ý và thẻ ([P-B46](P-B46-noi-trang-y-tuong.md)). Chỉ mục nhớ danh sách nguồn đã chiếu; khác danh sách đang đăng ký thì tự dựng lại **một** lần ở nền, trong lúc đó tìm báo đang cập nhật như luật sẵn có. Danh sách lưu trong tệp chỉ mục bằng migration `index/0002`; so theo **tập**, không theo thứ tự đăng ký. Phép so chỉ thêm ở `update_batch`, `search_status` và `start_search_after_restore`, **không** gộp vào `matches`: trong lúc dựng lại, tìm bản văn vẫn trả từ chỉ mục cũ, `updating = true`. Kho chỉ đọc không chạy migration: coi là «chưa biết», không báo lỗi, không báo đang cập nhật mãi.
- **Bài của mục Wiki** (Doc loại `body`): màn Tìm kiếm không hiện, nhờ `doc_kinds` màn luôn gửi. **Không** bỏ Doc `body` khỏi nguồn `n3`: nội dung ý tưởng dùng chung loại Doc này, bỏ đi thì không tìm được ý theo chữ trong thân (mô phỏng chạy thử, 10 ca đỏ). Tìm chữ trong bài Wiki để phiếu sau.
- Kết quả nhìn thấy ở màn Tìm kiếm không đổi: hit mô-đun không hiện thành Chương hay bản nháp, số đếm giữ nguyên.
- **Lọc ở lõi, không lọc sau:** được thêm trường tùy chọn `source_parts: Option<Vec<String>>` vào `SearchQueryReq` (N5). Có thì câu truy vấn, `limit` và số đếm chỉ tính các nguồn đó; vắng thì như cũ; danh sách rỗng trả không kết quả; mã lạ không khớp gì, không báo lỗi. Màn Tìm kiếm gửi `source_parts: ["n3"]`. Thêm 23/12 (TL, chủ dự án đồng ý 09:08), chạm N5 ngoài làn B nên ghi lý do trong PR.
- Không đổi tên lệnh, mã lỗi hay schema của kho; tệp chỉ mục được thêm `index/0002`.
- **Phần trùng với [P-B54](P-B54-vong-doi-worker-tim-kiem.md):** #484 đã đăng ký hai nguồn cho phiên thường. Phiếu này chuyển đoạn đó thành hàm dùng chung; phần còn lại là chỗ sau phục hồi, `source_parts` và danh sách nguồn.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; mở kho thường, mở sau phục hồi, nhập gói vào kho đang mở.
- Trong miền: kho có chỉ mục dựng trước phiếu này, ngoại lệ của MHT-02.
- **Ngoài miền:** nút dựng lại chỉ mục.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Hàm dựng sổ và các chỗ chốt sổ
- [x] Trang kết quả bản văn, Bàn giao

## Nghiệm thu

- [x] Ca 0 · Kho có ý gắn thẻ, chỉ mục dựng bằng bản cũ; mở bằng bản mới: tìm theo thẻ ra đúng ý, mở lần hai không dựng lại.
- [x] Ca 0b (hồi quy, xanh trên mã cũ) · Hồ sơ có bài viết: tìm một câu trong bài ở màn Tìm kiếm không ra hàng nào.
- [x] Ca 0c · Tìm một câu trong thân ý ở danh sách Ý tưởng: vẫn ra ý.
- [x] Ca 0d · Đang dựng lại vì đổi nguồn: tìm bản văn vẫn có kết quả.
- [x] Ca 1 · Phiên thường: tạo ý, gắn thẻ, **không lưu Chương nào**, chờ worker bắt kịp; tìm theo tiêu đề và theo thẻ đều ra.
- [x] Ca 2 · Tạo hồ sơ «Hạnh» có bí danh «Cô Ba», phục hồi kho từ bản sao lưu: chỉ mục có nguồn `m02_wiki`, tìm «co ba» ở lõi ra hồ sơ.
- [x] Ca 3 · Lưu trữ ý: tìm không còn ra; khôi phục thì ra lại.
- [x] Ca 4 · Truyện **bật Wiki**, có 100 đoạn và 10 hồ sơ cùng khớp một chữ: màn Tìm kiếm hiện đủ 100 đoạn qua các trang, số đếm chỉ tính bản văn, không có hàng lạ. (Màn luôn xin lõi 100 kết quả, nên ít hơn mức này thì ca xanh cả khi chưa lọc.)
- [x] Ca 5 · Nhập gói có ý và hồ sơ vào kho đang mở: chỉ mục bắt kịp thì tìm ra.
- [x] Ca 6 · Vắng `source_parts`: kết quả và số đếm như trước phiếu.
- [ ] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1344 đã duyệt Đạt.

## Không làm

Hiện nhóm Ý tưởng, Hồ sơ Wiki trên màn Tìm kiếm; nguồn tìm của Timeline, Mệnh đề; nút dựng lại chỉ mục.

## Bàn giao

- **Đã đọc** 15/15 mục, mô phỏng [#1217](https://github.com/nguyenvanhoang0/Lilikan/pull/1217). Đọc thêm `n1_vault/storage/{mod,migration,writer}.rs` (kho chỉ đọc có chạy migration không) và `search/worker.rs` (đoạn phải chuyển thành hàm chung).
- **Đã xong**
  - `search_projectors()` ở `backup.rs`: worker của phiên, chỗ sau phục hồi và hai bộ thử đều dùng. Sau phục hồi, chỉ mục có ngay ý và hồ sơ.
  - `index/0002` thêm cột `search_meta.projected_sources`, mỗi dòng `<phần>/<loại nguồn>`, xếp theo chữ. Khác tập đang đăng ký thì dựng lại một lần; trong lúc đó tìm bản văn vẫn trả từ chỉ mục cũ. Kho chỉ đọc bỏ qua phép so.
  - `source_parts` lọc trong câu truy vấn, trước giới hạn và số đếm. Màn Tìm kiếm gửi `["n3"]`.
- **Ca đỏ** Trả ba chỗ về hành vi cũ: ca 0, 2, 4 đỏ. Ca 0d đỏ khi gộp phép so vào `matches`, ca kho chỉ đọc đỏ khi bỏ điều kiện chỉ đọc, ca mở lần hai đỏ khi so theo thứ tự đăng ký. Ca 0b, 0c, 1, 3, 5, 6 là hồi quy, xanh trên mã cũ vì [P-B54](P-B54-vong-doi-worker-tim-kiem.md) đã đăng ký hai nguồn cho phiên thường.
- **Kiểm** (Linux) fmt, Clippy, SQLite, hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check đạt; `search.spec.js`, `search-b29.spec.js` 92/92. `cargo test`: chỉ ba ca `p_c13_…read_only…`, `…denies_effective_index_write…` đỏ vì chạy bằng root, đạt bằng người dùng thường. Chưa chạy bộ Playwright còn lại và Windows.
- **Chạm ngoài phạm vi** Bộ thử của N1 (`storage/tests.rs`, `tests/migrations.rs`) ghi cứng «index có một migration», nên thêm `index/0002` là đỏ; chỉ sửa số đếm và điều kiện chọn dòng sổ. `sqlite/README.md` (bảng khoảng số) và mô tả `search_query` ở `lenh_nen_v0.toml` ghi theo thay đổi này.
- **Bộ thử cũ đổi kỳ vọng** `review_round_two_keeps_registry_…`: mở lại bằng sổ thiếu nguồn thì chỉ mục nay dựng lại theo sổ mới, trước đây giữ dòng cũ.
- **Sửa sau duyệt vòng 1** Hai lỗi Chặn đều ở bộ thử, không đổi mã chạy thật.
  - B1, `b87_restored_vault_…`: bỏ lượt bật lại mô-đun sau phục hồi, vì bản sao lưu đã mang đúng mức; đặt lại mức cũ ghi sự kiện mà không đánh thức worker. Chạy 32 lượt, 16 lượt cùng lúc: cũ 18 đỏ, mới 32 đạt. Ca nhập gói (ca 5) thừa cùng kiểu nên bỏ luôn, 32 lượt đạt.
  - B2, `p_b87_restore_start_…`: dọn kho thử của N5 nay chờ mọi bên nhả Vault (khóa tiến trình của kho) rồi mới xóa. `p_b87_fixture_cleanup_…` đỏ 8/8 khi bỏ chỗ chờ, đạt 32/32 khi có.
  - Nên sửa, `b54_worker_rests_…`: chưa đổi gì, theo dõi ở CI kế tiếp như báo cáo đề nghị.
  - Lấy `main` về vì PR xung đột ở `lenh_nen_v0.toml` và tệp sinh; giữ cả hai dòng, sinh lại. Chạy lại đủ bộ kiểm trên bản đã gộp.
- **Còn mở** CI ở commit cuối, nhất là Windows.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức.
- **Câu hỏi cho TL** Phiếu dặn «ca đỏ vì phần khác của lõi thì dừng». Người làm hiểu các ca N1 ở trên đỏ vì chính `index/0002` phiếu cho phép nên sửa tiếp, theo lệ của P-C31, P-C32. Nếu TL muốn khác thì báo ở PR.

**Đóng phiếu (TL, 30/12):** PR #1344 đã gộp vào `main` qua PR ghép #1415. Đúng: ca N1 đỏ vì chính `index/0002` phiếu cho phép thì sửa tiếp, theo lệ P-C31, P-C32.
