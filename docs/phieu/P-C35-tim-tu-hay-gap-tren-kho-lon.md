# P-C35 · Tìm từ hay gặp ra nhóm kết quả đầu trong 200 ms ở kho lớn

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm trong Truyện, ô tìm ở trang Ý tưởng, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. Từ số đo của [P-C28](P-C28-bo-do-kho-lon.md); [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 5. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 3 (TL 29/12).

- **Làn** C · **Bước** Đợt 5 (10-8, hiệu năng) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Mô phỏng** #1245 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C28](P-C28-bo-do-kho-lon.md) đã gộp #1051); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**12 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C35`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` | dòng 9–45 | 9–45 | 954 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 70–130 | 70–130 | 267 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 163–316 | 163–316 | 553 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 338–440 | 338–440 | 447 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 165–290 | 165–290 | 421 |
| 6 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 74–79 | 74–79 | 94 |
| 7 | `crates/lilikan-core/src/foundation/n5_search/doc.rs` | dòng 21–46 | 21–46 | 49 |
| 8 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 184–313 | 184–313 | 428 |
| 9 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 610–622 | 610–622 | 61 |
| 10 | `crates/lilikan-core/src/modules/m01_idea/review.rs` | dòng 107–134 | 107–134 | 87 |
| 11 | `crates/lilikan-core/src/foundation/n5_search/tests/counts.rs` | dòng 390–440 | 390–440 | 191 |
| 12 | `app/src/lib/features/search/SearchPage.svelte` | dòng 830–842 | 830–842 | 26 |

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
| 4 | Lọc theo Quyển, theo loại Doc, có và không phân biệt dấu; lọc Nháp khi mọi đoạn khớp nằm ở Chương | như cách cũ, p95 ≤ 200 ms |
| 5 | Lưu một Chương trong lúc đang tìm | theo luật sẵn có khi chỉ mục đổi |
| 6 | Một Truyện 20.000 Chương | dưới 1 giây, giữ nguyên thứ tự kết quả |
| 7 | 999, 1.000, 1.001 đoạn khớp | số đủ, số đủ, «hơn 1.000 đoạn» |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`, `crates/lilikan-core/src/modules/m01_idea/search.rs` và bộ thử; `src-tauri/src/search/`, `app/src/lib/features/search/SearchPage.svelte`, `app/src/lib/i18n/vi.json`, `app/src/lib/bridge/` (`search.ts`, `tauri-search.ts`, `sample-search.ts`), `app/tests/search.spec.js`, `search-b29.spec.js`, `tests/large_vault/measure.rs`, kiểu sinh; chờ PR #1178 gộp rồi mới sửa câu; `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` (thêm số sau khi sửa). Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch**, kèm số đo tách **trong** bước đối chiếu. Mô phỏng đã đo: chậm vì đối chiếu từng đoạn (8,6 giây), xếp hạng chỉ khoảng 0,25 giây. Cách làm: xét từng **Doc** một lần trước, rồi mới duyệt đoạn; dừng khi đủ `limit`. Không đổi thứ tự kết quả, không đếm ở nền.
- Ô tìm Ý tưởng nay gọi với `limit` lớn nhất rồi mới lọc ra ý: thêm ở N5 một trường lọc nhận nguồn Ý tưởng **cộng** danh sách Doc là thân ý trong phạm vi. Không dùng `source_parts` một mình: thân ý nằm chung nguồn `n3` với bản văn, lọc theo nguồn thì mất kết quả. [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) cùng sửa: bên gộp sau lấy `main`.
- Mức trần 1.000 đoạn, đếm theo Doc, là tham số mới ở `tham_so_mac_dinh.toml` (`thu`). Chạm trần thì chỉ ghi «Bản thảo · hơn 1.000 đoạn (trong N Chương của phạm vi)», bỏ số Chương và số nháp khớp. **Chờ chủ dự án** đồng ý câu này; chưa trả lời thì làm trọn phần tốc độ, để câu hiện nay cho truyện dưới trần.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-08; tới 20 triệu từ, 20.000 Chương.
- **Ngoài miền:** tải thêm quá 100 kết quả (lệnh chưa có trang); tìm mọi Truyện một lượt; đổi cách xếp hạng; câu đọc của điểm nối Timeline khi lưu Chương có 500 neo (81–92 ms, [P-A79](P-A79-neo-khi-chu-trich-lap.md)).

## Phần 2 · Tìm ý bằng vài từ rời nhau (thêm 29/12 21:50)

Nguồn: [đối chiếu mục đích 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2112-y-tuong.md), MD-25. Ý «Hạnh giấu lá thư trong mái chèo, định đưa cho ông Sáu.» nay chỉ ra khi gõ đúng một cụm liền nhau; «thư ông Sáu» ra 0 kết quả.

- Ở trang Ý tưởng, tách ô tìm thành từng từ, lấy ý chứa **đủ mọi từ**; ý khớp nguyên cụm đứng trước. Tìm toàn kho giữ «cả cụm».
- Chữ trong dấu nháy kép thì tìm nguyên cụm. Khóa bỏ dấu dùng đúng `bo_dau.py` phiên bản 1.
- `idea_list` trả thêm trạng thái chỉ mục; đang cập nhật thì màn ghi «Đang cập nhật tìm kiếm…», không ghi «Không có mục khớp».
- Ca: «lá thư», «thư mái chèo», «thư ông Sáu», «la thu ong sau», một từ, từ trùng, 50 từ; lọc thẻ cùng lúc.
- Phạm vi thêm: `app/src/lib/features/ideas/` (một câu).

## Tiến độ

- [ ] Kế hoạch và số đo tách phần
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 3 đỏ (vượt mức) trước khi sửa.
- [ ] Bộ thử tìm kiếm sẵn có đạt, không sửa kỳ vọng ngoài dạng số đếm; giữ nguyên `does_not_count_changed_text_before_the_index_catches_up` và `counts_the_whole_scope_when_only_one_hit_is_returned`.
- [ ] Bảng số đo trước, sau từ cùng một máy, đúng lệnh ở P-C28.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** đo trên một máy Windows 8 GB.

## Không làm

Đổi giao diện Tìm kiếm ngoài câu số đếm.

## Bàn giao

Điền trước khi mở PR.
