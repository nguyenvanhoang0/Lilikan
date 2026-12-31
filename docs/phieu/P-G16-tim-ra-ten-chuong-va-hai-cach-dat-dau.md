# P-G16 · Tìm kiếm: ra theo tên Chương, «Hòa» và «Hoà» là một, mất điện xong vẫn thấy đủ chữ (lõi)

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. Gộp P-G23 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu mục đích 30/12 5:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0515-tim-kiem.md), MD-94, MD-95. Gộp hai việc vì cùng phải dựng lại chỉ mục một lần. TL sửa 30/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 7, 10. TL sửa 30/12 theo mô phỏng [#1459](https://github.com/nguyenvanhoang0/Lilikan/pull/1459). TL chốt 30/12 theo mô phỏng vòng 2 [#1471](https://github.com/nguyenvanhoang0/Lilikan/pull/1471). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). Chủ dự án chốt 31/12 08:03, câu 37, 38 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md): làm ở P-G57.

- **Làn** C · **Bước** Đợt 5 (10-8) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N5, N7) · **Mô phỏng** #1471 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) đã gộp #1344); **Mở khóa** [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**14 mục · khoảng 4.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G16`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/doc.rs` | dòng 15–158 | 15–158 | 422 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 128–300 | 128–300 | 673 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 186–275 | 186–275 | 285 |
| 4 | `docs/phat-trien/sqlite/bo_dau.py` | dòng 1–41 | 1–41 | 248 |
| 5 | `docs/phieu/P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md` | dòng 30–60 | 30–60 | 442 |
| 6 | `app/src/lib/editor/find-match.ts` | dòng 1–68 | 1–68 | 378 |
| 7 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 1–60 | 1–60 | 217 |
| 8 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 181–257 | 181–257 | 281 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 802–817 | 802–817 | 54 |
| 10 | `docs/phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md` | dòng 52–62 | 52–62 | 115 |
| 11 | `docs/phieu/P-C36-mo-kho-lon-nhanh.md` | dòng 24–70 | 24–70 | 807 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 316–369 | 316–369 | 177 |
| 13 | `crates/lilikan-core/src/foundation/n5_search/projectors.rs` | dòng 198–337 | 198–337 | 336 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 101–165 | 101–165 | 322 |

## Mục tiêu

Tác giả nhớ «Cầu Bến Gió» là tên một Chương: gõ vào Tìm kiếm thì Chương đó ra đầu tiên. Rà mọi chỗ nhắc nhân vật Hòa: ra đủ cả Chương gõ «Hoà» bằng bộ gõ cũ. Nay tên Chương không bao giờ ra, còn «Hòa» chỉ ra một nửa mà vẫn ghi số như đủ.

## Bất biến

1. **Bản văn không đổi một ký tự nào;** chỉ chỉ mục và câu tìm được quy về một dạng.
2. Vùng tô trỏ đúng chữ gốc, kể cả khi hai cách đặt dấu dài khác nhau.
3. Tìm không dấu cho kết quả như nay.
4. Kho cũ tự dựng lại chỉ mục **một** lần ở nền; trong lúc đó tìm vẫn ra kết quả từ chỉ mục cũ theo luật phân tích cũ, `updating` đúng. Công bố chỉ mục mới rồi mới đổi luật.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, có dấu và không dấu | như Mục tiêu |
| 2 | Đổi tên Chương; xóa tên; bản thảo thành Chương (app chưa có lệnh ngược lại) | chỉ mục theo kịp, không cần lưu lại bài |
| 3 | Chương ở Lưu trữ; khôi phục | không ra; ra lại |
| 4 | òa/oà, óe/oé, úy/uý, có phụ âm đầu và cuối, chữ hoa, NFD | hai cách cùng ra |
| 5 | «quý», «quỳ», «giòa» và chữ có âm đệm `qu` | không bị quy nhầm sang chữ khác |
| 6 | Ctrl+F trong bài; tô vùng khớp; Thay | cùng luật; Thay chỉ đổi đúng vùng khớp, không đổi cách đặt dấu ở chỗ khác |
| 7 | Khớp tên và khớp nội dung cùng lúc; chỉ gõ một phần tên («Bến Gió») | dòng khớp tên đứng trước mọi dòng nội dung, khớp trọn tên đứng trước khớp một phần; số đoạn không đếm dòng khớp tên (nay đã đúng, là ca hồi quy) |
| 6b | Ctrl+F gõ dở «Hò» | vẫn thấy «Hòa», như nay: khớp khi chữ gốc **hoặc** chữ đã quy khớp |
| 7b | Chương có bản chính và bản dịch | một dòng khớp tên cho mỗi Chương; chỉ tên **bản dịch** khớp («Windmill Bridge») thì dòng đó ghi «EN», mở bản dịch |
| 8 | Tìm ngay sau khi nâng cấp, chỉ mục mới chưa dựng xong; kho chỉ đọc | ra như trước khi nâng cấp; kho chỉ đọc dùng mãi chỉ mục cũ, không trống |
| 9 | 3.000 Chương, dựng lại chỉ mục | thời gian ghi số đo, không chặn viết |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `crates/lilikan-core/src/modules/m01_idea/search.rs` (tự đọc phiên bản bộ phân tích: phải dùng đường đọc tương thích của N5, không thì ý tưởng trống trong lúc dựng lại); `docs/phat-trien/sqlite/bo_dau.py`, `bo_dau_mau.json`, `docs/phat-trien/hop-dong/mau-tim/`, `docs/phat-trien/hop-dong/kiem_tim_mau.py`, tham số `phien_ban_bo_phan_tich` (phiếu cho phép); `app/src/lib/editor/find-match.ts`, `app/src/lib/text/`; `app/tests/`; tệp sinh. Không đổi DDL của kho. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): phép quy đặt cạnh phép NFC ở bộ phân tích có dấu, cùng một bảng cho lõi và giao diện, có ca chuẩn chung. Đổi bộ phân tích thì tăng phiên bản và dựng lại theo Thiết kế SQLite §12.3. Cách của [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) không áp được, vì `search_query` bỏ qua mọi chỉ mục khác phiên bản: giữ luật phiên bản 1 để đọc chỉ mục cũ tới khi chỉ mục mới được công bố.
- Đổi tên Chương đã phát `structure.updated`, bản thảo thành Chương phát `structure.created` và xóa tên Doc mà không báo: bộ chiếu của Doc nghe thêm **cả hai**, không thêm sự kiện mới.
- `fold-vi.ts` giữ nguyên, chỉ để bỏ dấu; phép quy hai cách đặt dấu là hàm riêng cạnh nó. 17 ca và 52 câu mẫu chỉ đổi số phiên bản; ca mới cho phép quy để ở bộ thử riêng.
- Dòng khớp tên lấy từ Doc vai `main`, và từ bản dịch khi [P-G25](P-G25-ban-dich-thuoc-chuong.md) đã gộp (chưa gộp thì ghi Bàn giao); chữ của vai `part` vẫn tìm như nay. Ctrl+F giữ câu báo «khác chữ hoa đầu» như nay.
- #1365 đang sửa `query.rs`, `m01_idea/search.rs`: nên chờ nó gộp rồi mới bắt đầu.
- Tên Chương lấy ở `chapters.title`, không ở `docs.title` (P-A49 giữ trống).
- [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md), [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md) cùng sửa `query.rs`: bên gộp sau lấy `main`. Khớp tên hồ sơ trong bài (P-K05) theo cùng bảng: ghi vào Bàn giao để phiếu đó nhận.

## Miền hỗ trợ

- Trong miền: MHT-02; Telex, VNI; kho 20 triệu từ.
- **Ngoài miền:** sửa lỗi chính tả; phân biệt hoa thường, tìm nhiều từ rời ([P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md)).

## Phần 2 · Mất điện xong mở lại, Tìm kiếm vẫn thấy đủ chữ đã lưu (lõi) (từ P-G23 cũ)

### Mục tiêu

Viết xong Chương 12, lưu, rồi mất điện. Mở lại: chữ còn đủ, và tìm «đèn dầu» ra đúng đoạn vừa viết. Nay chữ còn, nhưng lô chỉ mục cuối có thể mất trong khi con trỏ đã tiến: Tìm kiếm không thấy đoạn đó, vẫn báo đã đủ, và không tự sửa cho tới khi Chương được sửa lại.

### Bất biến

1. Chỉ mục có đủ mọi sự kiện mà con trỏ nói là đã xong; không đủ thì app **biết** và làm lại phần thiếu, không báo đã đủ.
2. Chữ trong `workspace` không bao giờ phụ thuộc chỉ mục.
3. Lượt lưu Chương không chậm hơn nay.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tệp chỉ mục lùi về trước lô cuối, `workspace` giữ nguyên | mở lại: bắt kịp đúng phần thiếu, tìm ra; không dựng lại từ đầu |
| 2 | Tệp chỉ mục lùi về trước nhiều lô | như ca 1 |
| 3 | Tiến trình bị dừng sau commit chỉ mục, trước khi con trỏ tiến | chỉ mục đi trước con trỏ **đúng lô đang dở**: làm lại lô đó, không trùng hàng, không dựng lại từ đầu |
| 4 | Chỉ mục khớp con trỏ | mở như nay, không làm lại gì |
| 5 | Mốc của chỉ mục vượt sự kiện **cuối cùng của kho**; thiếu tệp; tệp hỏng | theo luật dựng lại sẵn có |
| 5b | Chỉ mục cũ chưa có mốc (bản trước phiếu này) | mở được ngay, dựng lại ở nền một lần |
| 5c | Phần thiếu dài hơn hạn giữ sự kiện (90 ngày) | dựng lại từ đầu, không báo đã đủ |
| 5d | Kho chỉ đọc mà chỉ mục lùi, khác phiên bản hoặc chưa có mốc | không ghi gì; trạng thái nói chưa đủ, không báo đã cập nhật |
| 6 | Phục hồi, nhập gói, đổi kho | không lấy mốc của kho cũ |

### Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` (một hàm lùi con trỏ của bên nhận, chỉ N5 gọi; phiếu cho phép); `docs/phat-trien/sqlite/` phần chỉ mục nếu cần một cột ở `search_meta` (tệp dựng lại được). Không đổi độ bền của `workspace`, không lệnh mới.

### Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): chọn một: (a) `search_meta` giữ số sự kiện cuối, ghi **cùng giao dịch** với lô, lúc mở so với con trỏ, lệch thì làm lại từ mốc của chỉ mục; (b) commit chỉ mục ghi bền trước khi con trỏ tiến. TL nghiêng về (a): thử được bằng cách trả tệp cũ về, và không làm chậm commit.
- Câu ở `docs/phat-trien/sqlite/` còn nói con trỏ là nguồn duy nhất của «đã lập chỉ mục tới đâu»: sửa theo cách đã chọn.
- Mất điện thật không dựng được ở bộ thử: ca 1, 2 chép tệp chỉ mục trước lô rồi trả lại.
- [P-C36](P-C36-mo-kho-lon-nhanh.md) sửa lúc mở chỉ mục, [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) thêm nguồn: bên gộp sau lấy `main`.
- Kho chỉ đọc mà chỉ mục chưa đủ: lõi ở đây chỉ bảo đảm không ghi gì và không báo đã đủ; cờ `stalled` (đã có từ [P-G26](P-G26-chi-muc-loi-de-lai-dau.md)) đúng ở cả ba trường hợp của ca 5d.

### Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; mất điện ở máy có ổ đĩa tuân lệnh ghi bền.
- **Ngoài miền:** ổ đĩa nói dối về ghi bền; sửa tệp bằng công cụ khác.

## Tiến độ

- [ ] Kế hoạch ghi ở thân PR
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Phần 2
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4 đỏ trước khi sửa.
- [ ] 17 ca chuẩn bỏ dấu và 52 câu hỏi mẫu đạt, không đổi kỳ vọng.
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Phần 2: Số đo mở kho và lập chỉ mục 200 Chương trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md)).

## Bàn giao

Điền trước khi mở PR.
