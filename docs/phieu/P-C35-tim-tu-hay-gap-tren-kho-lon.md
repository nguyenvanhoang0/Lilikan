# P-C35 · Tìm từ hay gặp ra nhóm kết quả đầu trong 200 ms ở kho lớn

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm trong Truyện, ô tìm ở trang Ý tưởng, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. Từ số đo của [P-C28](P-C28-bo-do-kho-lon.md); [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 5. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 3 (TL 29/12). TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 2.

- **Làn** C · **Bước** Đợt 5 (10-8, hiệu năng) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Mô phỏng** #1269 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C28](P-C28-bo-do-kho-lon.md) đã gộp #1051); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-G02](P-G02-tim-y-bang-vai-tu-roi.md), [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md)

## Mục lục đọc

**11 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C35`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` | dòng 9–45 | 9–45 | 954 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 70–130 | 70–130 | 267 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 163–316 | 163–316 | 553 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 338–440 | 338–440 | 447 |
| 5 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 79–84 | 79–84 | 94 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/doc.rs` | dòng 21–46 | 21–46 | 49 |
| 7 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 610–622 | 610–622 | 61 |
| 8 | `crates/lilikan-core/src/modules/m01_idea/review.rs` | dòng 107–134 | 107–134 | 87 |
| 9 | `crates/lilikan-core/src/foundation/n5_search/tests/counts.rs` | dòng 390–440 | 390–440 | 191 |
| 10 | `app/src/lib/features/search/SearchPage.svelte` | dòng 1065–1077 | 1065–1077 | 35 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 168–313 | 168–313 | 503 |

## Mục tiêu

Ở kho 20 triệu từ, tác giả tìm «và» trong Truyện 3.000 Chương: nhóm kết quả đầu và số đếm (dừng ở trần) hiện trong 200 ms. Hôm nay mất khoảng 7,5 giây; ở kho 2 triệu từ cũng đã nửa giây.

## Bất biến

1. **Kết quả đúng như trước:** cùng tập kết quả, cùng thứ tự, cùng chỗ khớp trong 100 kết quả đầu mà màn đang xin.
2. Cụm hiếm và từ không có kết quả không chậm đi.
3. Số đếm không bao giờ nói sai: chưa đếm hết thì nói là chưa hết («Hơn 1.000 chỗ»), không ghi một số thiếu như số đủ; áp cho cả số Chương và số bản thảo khớp.
4. Không đổi luật khớp dấu, không đổi `bo_dau.py`, không đổi dạng tệp chỉ mục nếu không nêu ở kế hoạch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | «và», «va» ở cỡ vừa và cỡ lớn mười Truyện | p95 ≤ 200 ms trên máy đo |
| 2 | Từ có 4.000 chỗ khớp | 100 kết quả đầu giống từng byte cách cũ |
| 3 | Ô tìm ở trang Ý tưởng với «và», 200 ý, cỡ vừa và mười Truyện | p95 ≤ 200 ms; ý chỉ khớp trong **thân** vẫn ra; ý vừa sửa mà chỉ mục chưa kịp thì như nay |
| 4 | Cỡ vừa và mười Truyện: lọc theo Quyển (cả Quyển nhỏ trong Truyện lớn), theo loại Doc, có và không phân biệt dấu; lọc Nháp khi mọi đoạn khớp nằm ở Chương | như cách cũ, p95 ≤ 200 ms |
| 5 | Lưu một Chương trong lúc đang tìm | theo luật sẵn có khi chỉ mục đổi |
| 6 | Một Truyện 20.000 Chương | dưới 1 giây, giữ nguyên thứ tự kết quả |
| 7 | 999, 1.000, 1.001 đoạn khớp trong phạm vi đang lọc | số đủ, số đủ, «hơn 1.000 đoạn» |

**Quyết định của chủ dự án, 30/12 21:05 (ca 1 và ca 4):** nhận mức hiện tại. Ở kho mười Truyện, 20 triệu từ, p95 200 ms không bắt buộc đạt trên máy ảo Linux trước khi gộp; nghiệm thu ở lượt đo Windows 8 GB (dòng **Người kiểm**, làm ở [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)). Không sửa mã cho mục này, không đổi dạng chỉ mục.

Bốn lượt đo ở kho mười Truyện, p50 / p95 tính bằng ms, in đậm là vượt mức. Hai lượt đầu của người làm, hai lượt sau của người duyệt vòng 1 trên commit `a5c70107`:

| Tìm | Người làm, lượt 1 | Người làm, lượt 2 | Người duyệt, lượt 1 | Người duyệt, lượt 2 |
|---|---|---|---|---|
| «và» cả Truyện | (a) | 159 / 164 | 133 / 146 | 136 / 145 |
| «và» lọc Chương và Nháp | (a) | 162 / 174 | 146 / 199,8 | 141 / **215,4** |
| «và» lọc Chương | (a) | 161 / 167 | 147 / 190 | 147 / 157 |
| «va» cả Truyện | (b) | 174 / 181 | 142 / 144 | 150 / 198 |
| «va» lọc Chương và Nháp | (b) | 177 / 186 | 173 / **227,5** | 142 / 145 |
| «va» lọc Chương | (b) | 176 / **210** | 155 / **230,7** | 154 / 185 |
| «va» ở ô tìm Ý tưởng (ca 3) | 155 / **229** | 142 / 145 | dưới 200 | dưới 200 |

Lượt 1 của người làm chạy lúc máy ảo chậm, chỉ còn khoảng số: (a) ba nhóm «và» từ 175 đến 187; (b) ba nhóm «va» có p50 từ **201** đến **346**, lớn nhất **359**. Lọc Nháp, Quyển nhỏ, cụm hiếm và từ không có đều dưới 200 ở lượt 2 của người làm và cả hai lượt của người duyệt.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`, `crates/lilikan-core/src/modules/m01_idea/search.rs` và bộ thử; `src-tauri/src/search/`, `app/src/lib/features/search/SearchPage.svelte`, `app/src/lib/i18n/vi.json`, `app/src/lib/bridge/` (`search.ts`, `tauri-search.ts`, `sample-search.ts`), `app/tests/search.spec.js`, `search-b29.spec.js`, `tests/large_vault/measure.rs`, kiểu sinh; chờ PR #1178 gộp rồi mới sửa câu; `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` (thêm số sau khi sửa). Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch**, kèm số đo tách **trong** bước đối chiếu. Mô phỏng đã đo: chậm vì đối chiếu từng đoạn (8,6 giây), xếp hạng chỉ khoảng 0,25 giây. Cách làm: xét từng **Doc** một lần trước, rồi mới duyệt đoạn; dừng khi đủ `limit`. Bộ lọc hẹp (Quyển, loại Doc, thân ý) thì lập danh sách Doc hợp lệ rồi lọc **trong** câu truy vấn: mô phỏng đo 47–72 ms thay cho 213–220 ms. Không đổi thứ tự kết quả, không đếm ở nền.
- Ô tìm Ý tưởng nay gọi với `limit` lớn nhất rồi mới lọc ra ý: thêm ở N5 một trường lọc nhận nguồn Ý tưởng **cộng** danh sách Doc là thân ý trong phạm vi. Danh sách Doc gồm cả thân của ý Dùng chung mà Truyện đang dùng. Không dùng `source_parts` một mình: thân ý nằm chung nguồn `n3` với bản văn, lọc theo nguồn thì mất kết quả. [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) cùng sửa: chỉ một kiểu lọc gồm nguồn và danh sách Doc, bên gộp trước đặt kiểu, bên sau dùng lại.
- Mức trần 1.000 đoạn, đếm theo Doc, là tham số mới `tim_tran_dem = 1000`, nhóm `[hieu_nang]` của `tham_so_mac_dinh.toml`. Chạm trần thì chỉ ghi «Bản thảo · hơn 1.000 đoạn (trong N Chương của phạm vi)», bỏ số Chương và số nháp khớp. Chủ dự án đồng ý câu này 29/12 22:00. Dưới trần thì câu như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-08; tới 20 triệu từ, 20.000 Chương.
- **Ngoài miền:** tìm ý bằng nhiều từ rời ([P-G02](P-G02-tim-y-bang-vai-tu-roi.md)); tải thêm quá 100 kết quả (lệnh chưa có trang); tìm mọi Truyện một lượt; đổi cách xếp hạng; câu đọc của điểm nối Timeline khi lưu Chương có 500 neo (81–92 ms, [P-A79](P-A79-neo-khi-chu-trich-lap.md)).

## Tiến độ

- [x] Số đo tách phần (không nộp kế hoạch, theo lam-tu-dong.md mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 3 đỏ (vượt mức) trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1365 đã duyệt Đạt).
  - Quyết định của chủ dự án 30/12 21:05: mức 200 ms của ca 1, ca 4 ở kho mười Truyện chờ lượt đo Windows, không chặn gộp. Số của bốn lượt đo ở dưới Bảng ca.
- [x] Bộ thử tìm kiếm sẵn có đạt, không sửa kỳ vọng ngoài dạng số đếm; giữ nguyên `does_not_count_changed_text_before_the_index_catches_up` và `counts_the_whole_scope_when_only_one_hit_is_returned`.
- [x] Bảng số đo trước, sau từ cùng một máy, đúng lệnh ở P-C28.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1365 đã duyệt Đạt.
- [ ] **Người kiểm:** đo trên một máy Windows 8 GB.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi giao diện Tìm kiếm ngoài câu số đếm.

## Bàn giao

- **Đã đọc:** 11/11. Đọc thêm: `n4_versions/content.rs` (phí đọc một bản văn), `m01_idea/ideas.rs` `collect_page` (ý Dùng chung), DDL vị trí Doc, #1333 và #1344 (cùng tệp).
- **Đã xong:**
  - Chỉ mục trả số hàng, bậc ưu tiên, điểm; chỉ đọc chi tiết cho hàng cần trả về. Mỗi Doc tra một lần (`n5_search/matches.rs`).
  - Quyển, loại thiểu số và thân ý lọc ngay trong câu truy vấn. Bộ lọc nguồn là `SearchSources { parts, docs }`, để #1344 dùng lại.
  - Trần 1.000 đoạn: `counts_capped`, ba câu mới ở màn. Câu «Đang hiện 100 trên hơn 1.000 đoạn» và câu cho Thư viện hay lọc Nháp («Bản thảo · hơn 1.000 đoạn») là tôi thêm.
- **Số đo** ([bảng](../phat-trien/Lilikan-Do-kho-lon-2026-12-29.md#tìm-kiếm-sau-p-c35)): «và» ở mười Truyện từ 8,1 giây còn 159 ms, p95 164. Một Truyện 20.000 Chương dưới 0,75 giây.
- **Mức 200 ms ở mười Truyện:** có nhóm vượt ở cả bốn lượt đo. Chủ dự án nhận mức hiện tại (dưới Bảng ca), nên ô Nghiệm thu đầu còn trống tới lượt đo Windows.
- **Sửa sau vòng 1:** lấy main, có #1344 và #1364. Lõi còn một kiểu lọc `SearchSources { parts, docs }`; lệnh `search_query` vẫn nhận `source_parts` và đổi sang kiểu đó ở `src-tauri/src/search/wire.rs`. Thân ý gửi N5 nay chỉ gồm ý của đúng phạm vi, vì P-F12 đã tìm ý Dùng chung bằng một lượt riêng ở Thư viện.
- **Ca đỏ trên cách cũ:** ca 1 và 6 (số bản văn phải đọc), ca 4 (150 lần tra Doc thay vì 0), ca 7, lọc nguồn. Ca 3 đỏ bằng số đo (5 giây). Ca 2, 5 là hồi quy; ca 2 so từng kết quả với cách cũ giữ ở `tests/row_by_row.rs`.
- **Kiểm:** xem thân PR.
- **Ngoài phạm vi đã chạm:** `lenh_nen_v0.toml` (mô tả `search_query`), `SearchResults.svelte`, `results.ts` (số cạnh «Bản thảo»), thêm trường `sources: None` ở bộ thử N2, M2.
- **Còn mở:** đo Windows 8 GB; đối chiếu hình ([nợ hình](../phat-trien/no-hinh/P-C35.md)).
- **Tiêu hao:** 2 phiên; không đọc được % hạn mức.

**Câu hỏi cho TL:** hai câu trước TL đã trả lời 30/12 14:39 (chưa đổi dạng chỉ mục; ý Dùng chung giao P-K19). Còn một câu:

1. Từ P-F12, Truyện có ý Dùng chung thì ô tìm Ý tưởng dò chỉ mục hai lượt, Truyện rồi Thư viện. Ở kho mười Truyện ca 3 có thể vượt 200 ms (suy từ đọc mã; kho đo không có ý Dùng chung). Có đưa trường hợp này vào lượt đo ở P-C30 không?

**Đóng phiếu (TL, 30/12):** PR #1365 đã gộp vào `main` qua PR ghép #1560. Lọc nguồn dùng chung `SearchSources` với P-B87.
