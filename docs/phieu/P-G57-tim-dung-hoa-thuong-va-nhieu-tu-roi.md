# P-G57 · Tìm kiếm: chỉ đúng «Lan», và tìm đoạn có đủ các từ dù không liền nhau

- **Tạo lúc** 2026-12-31 08:30 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:03, câu 37, 38 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 31/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2030.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0713-tim-kiem.md). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md). TL sửa 1/1 theo mô phỏng [#1911](https://github.com/nguyenvanhoang0/Lilikan/pull/1911). TL sửa 1/1 theo mô phỏng [#1927](https://github.com/nguyenvanhoang0/Lilikan/pull/1927). TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md). Câu cho TL ở báo cáo duyệt [#1887](https://github.com/nguyenvanhoang0/Lilikan/pull/1887). TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md).

- **Làn** C · **Bước** Đợt 5 (10-8) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5), Hợp đồng, UI/UX · **Mô phỏng** #1927 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K19](P-K19-tim-ho-so-theo-noi-dung.md), [P-U11](P-U11-tim-trong-moi-truyen.md), [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md), [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) ([P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md) đã gộp #1676); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G57`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/search/SearchPage.svelte` | dòng 1–130 | 1–130 | 498 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 1–330 | 1–330 | 1.376 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/matches.rs` | dòng 24–100 | 24–100 | 365 |
| 4 | `src-tauri/src/search/wire.rs` | dòng 51–130 | 51–130 | 208 |
| 5 | `app/src/lib/editor/find-match.ts` | dòng 1–117 | 1–117 | 606 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/matches.rs` | dòng 120–157 | 120–157 | 153 |
| 7 | `crates/lilikan-core/src/foundation/n5_search/matches.rs` | dòng 300–366 | 300–366 | 285 |

## Mục tiêu

Tìm nhân vật Lan: gõ «Lan» ra cả «lan can», «lần», «lăn». Bấm «Chỉ đúng «Lan»»: còn đúng những chỗ viết «Lan». Tìm một cảnh chỉ nhớ có «đèn» và «mưa»: gõ «đèn mưa» ra đoạn có đủ hai từ dù cách nhau, đoạn có cụm «đèn mưa» liền nhau đứng trước.

## Bất biến

1. Mặc định như nay với một từ: không phân biệt hoa thường, không dấu thì khớp cả có dấu.
2. Số ở dòng đếm bằng số đoạn tìm được, ở mọi cách tìm.
3. Vùng tô trỏ đúng chữ gốc.
4. Không dựng lại chỉ mục, không đổi bộ phân tích.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | «Chỉ đúng «Lan»»; từ đứng đầu câu | khớp đúng hoa thường và đúng dấu. «Lan can» ở đầu câu vẫn ra: màn ghi «có thể gồm chữ đầu câu» |
| 3 | Gõ «lan» chữ thường | có công tắc «Phân biệt hoa thường»; nút «Chỉ đúng…» chỉ hiện khi câu gõ có chữ hoa hoặc có dấu |
| 4 | «Ông Sáu» và «Phân biệt hoa thường» | cả cụm đúng hoa thường |
| 5 | «đèn mưa», cả hai ở một đoạn, cách nhau ba câu | ra; tô cả hai chỗ; cụm liền nhau đứng trước, rồi tới gần nhau nhất |
| 5b | Dòng đếm của câu nhiều từ | «12 đoạn đúng cụm · 40 đoạn có đủ từ», bấm được để chỉ xem đúng cụm; «Theo Chương» theo lựa chọn đó |
| 6 | «đèn» ở đoạn 3, «mưa» ở đoạn 9 | không ra: phạm vi là một đoạn |
| 7 | «"đèn mưa"» trong nháy kép, kể cả ngoặc cong | chỉ cụm liền nhau, như nay |
| 7b | Chỉ có một dấu nháy («"Đi»), hoặc trong nháy không có chữ nào | bỏ qua dấu đó, tìm như câu thường |
| 8 | Một từ lặp («từ từ»); từ rất hay gặp («và đèn») | đòi đủ hai lần (phép AND của FTS5 gộp từ trùng, nên đếm lại trên chữ của đoạn); vẫn trong mức thời gian của P-C35 |
| 9 | Dòng khớp tên Chương, nhóm Hồ sơ Wiki, «Theo Chương» | cùng cách tìm đang chọn |
| 9b | «Tìm chỗ nhắc tên và bí danh» của ông Sáu; đoạn «ông Bảy về lúc sáu giờ» | cách gọi luôn là nguyên cụm: đoạn này không ra |
| 9c | Bản văn tiếng Anh: tìm «Seraph», «Heart Sword» khi bài viết «Seraphina», «Heart Swords» (MD-341) | từ **cuối** của câu tìm khớp cả phần đầu của từ; số đếm gồm cả các chỗ đó. Cách gọi ở ca 9b và câu trong nháy kép giữ trọn từ |
| 9d | Bản văn tiếng Việt, tìm «Seraph» ra 0 | giữ trọn từ; khi ra 0 thì mời «Tìm cả từ bắt đầu bằng «Seraph»» |
| 9e | Ở «Mọi Truyện» ([P-U11](P-U11-tim-trong-moi-truyen.md)) | cùng cách tìm, cùng bốn cờ; trần đếm và số đoạn đọc tối đa tính riêng từng Truyện |
| 10 | Ctrl+F trong bài | có «Phân biệt hoa thường»; nhiều từ vẫn là cụm liền nhau như nay |
| 11 | Đổi cách tìm rồi quay lại từ Chương | giữ cách tìm và chỗ đang xem |
| 12 | Kho 20 triệu từ | ghi số đo cho ca 1, 5, 8 |
| 13 | Tìm hồ sơ theo nội dung ([P-K19](P-K19-tim-ho-so-theo-noi-dung.md)): từ có ở cả 5.000 hồ sơ nay mất 0,6 đến 1,3 giây, từ hiếm 10 ms | dưới 200 ms, hoặc có trần; trần chỉ cắt **sau khi** đã lấy giao mọi từ, nếu không «và sẹo» mất hồ sơ đúng. Ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/search.rs`, `src-tauri/src/wiki.rs` (chỉ ca 13); `crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `src-tauri/src/search/`, `src-tauri/src/tests/search.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `search_query`, `search_chapter_counts`, phiếu cho phép), `docs/phat-trien/hop-dong/mau-tim/` (ca mẫu mới, không sửa ca cũ); `app/src/lib/features/search/`, `app/src/lib/editor/` (thanh Tìm), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một số, phiếu cho phép); tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `search_query` **và** `search_chapter_counts` của [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md) nhận thêm hai cờ riêng `match_case`, `match_accents` và cách ghép từ `match_mode` (`phrase`, `all_terms`; trống thì tự chọn: có nháy kép thì `phrase`, từ hai từ thì `all_terms`). Cờ thứ tư `match_prefix` cho ca 9c, 9d: trống thì theo ngôn ngữ **của từng bài** (`docs.language_tag`: `en` khớp phần đầu của từ cuối, `vi` giữ trọn từ), `true` khi bấm lời mời ở ca 9d. `match_case`, `match_accents` vắng thì như nay; `match_mode`, `match_prefix` vắng thì theo luật tự chọn vừa nêu. Ngôn ngữ đọc từ `docs` lúc dò kết quả, không đổi khuôn chỉ mục. Nơi tìm cách gọi (ca 9b) gửi thẳng `phrase`, `match_prefix: false`. «Phân biệt hoa thường» bật cờ đầu; «Chỉ đúng «Lan»» bật cả hai, nên «Lăn» cũng bị loại.
- Kết quả **thêm** `matches_utf16` là danh sách vùng tô; `match_utf16` giữ nguyên, là vùng đầu và là chỗ mở tới.
- Phân biệt hoa thường là bước lọc trên chữ gốc của đoạn đã khớp, vì chỉ mục đã gộp hoa thường; đếm trên phần đã lọc. Mức đếm 1.000 của P-C35 áp **sau** khi lọc; lọc mà phải đọc quá nhiều đoạn thì dừng và ghi «hơn …» như nay, không để tác giả chờ. Số đoạn đọc tối đa đặt ở `tham_so_mac_dinh.toml` (phiếu cho phép). Một ca so tổng của hai lệnh.
- Câu có từ hai từ và không có nháy kép: «đủ từ», cụm liền nhau xếp trước. Đây là đổi mặc định cho câu nhiều từ: kể tên ca mẫu đổi thứ tự ở Bàn giao; không câu nào được **mất** kết quả đang có.
- Hai phép quy của [P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md) vẫn áp trước khi so.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; kho 20 triệu từ.
- **Ngoài miền:** «hoặc», «trừ», ký tự đại diện; tự phân biệt tên riêng với chữ đầu câu.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5 đỏ trước khi sửa; ca 1, 5, 7 qua lệnh thật.
- [ ] 52 câu hỏi mẫu: không câu nào mất kết quả.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tìm theo nghĩa.

## Bàn giao

Điền trước khi mở PR.
