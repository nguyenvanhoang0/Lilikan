# P-F32 · Tìm kiếm nói thật khi mới hiện một phần, có dấu đang tìm, Ctrl+Shift+F và phím không mất chỗ

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 2:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0210-tim-kiem.md), HD-92 (đỏ) đến HD-101. TL sửa 30/12 theo mô phỏng [#1309](https://github.com/nguyenvanhoang0/Lilikan/pull/1309). Vòng 2 [#1316](https://github.com/nguyenvanhoang0/Lilikan/pull/1316): TL chốt nốt. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 10.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1316 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md)

## Mục lục đọc

**13 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F32`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/search/SearchPage.svelte` | dòng 55–120 | 55–120 | 282 |
| 2 | `app/src/lib/features/search/SearchPage.svelte` | dòng 205–260 | 205–260 | 230 |
| 3 | `app/src/lib/features/search/SearchPage.svelte` | dòng 335–415 | 335–415 | 263 |
| 4 | `app/src/lib/features/search/SearchPage.svelte` | dòng 925–1010 | 925–1010 | 168 |
| 5 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 315–366 | 315–366 | 99 |
| 6 | `app/src/lib/features/search/results.ts` | dòng 100–215 | 100–215 | 421 |
| 7 | `app/src/lib/bridge/tauri-search.ts` | dòng 150–200 | 150–200 | 178 |
| 8 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | dòng 20–110 | 20–110 | 1.472 |
| 9 | `app/src/lib/features/search/SearchPage.svelte` | dòng 179–192 | 179–192 | 66 |
| 10 | `app/src/lib/features/search/SearchPage.svelte` | dòng 488–589 | 488–589 | 283 |
| 11 | `app/src/lib/features/search/SearchResults.svelte` | dòng 122–166 | 122–166 | 107 |
| 12 | `app/src/lib/features/search/SearchResults.svelte` | dòng 192–226 | 192–226 | 76 |
| 13 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 196–223 | 196–223 | 84 |

## Mục tiêu

Tìm «Hạnh» có 361 đoạn trong 96 Chương: màn nói «Đang hiện 100 trên 361 đoạn. Gõ thêm chữ hoặc chọn phạm vi hẹp hơn để xem hết.», và không ghi số đoạn sai cho từng Chương. Nay danh sách thiếu 11 Chương và ghi Chương 1 có «1 đoạn» trong khi có 5, không câu nào báo.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Quá 100 đoạn khớp: danh sách thiếu, số sai | như Mục tiêu. **Chưa đọc đủ thì chỉ hiện số của lõi, không hiện số nào tính từ phần đã đọc:** bỏ «N đoạn» ở dòng Chương, Quyển, danh sách Chương trong Quyển, «m / x Chương có khớp», «còn N»; phân trang ghi «1–25»; vạch ở dải cao bằng nhau; xem nhanh bỏ chữ «Đoạn k / N», chỉ giữ ‹ › (phần đã đọc có một đoạn thì ẩn cả cụm); ẩn cách xếp «Nhiều đoạn nhất». Đọc đủ thì như nay |
| 2 | Đang tìm câu mới: kết quả câu cũ nằm dưới, bấm mở được | sau 200 ms hiện «Đang tìm «Bến Gió»…», danh sách cũ mờ, nút mở khóa, có `aria-busy`; lần đầu cũng có câu này. Chỉ mục vừa cập nhật mà màn tìm lại cùng câu thì không mờ |
| 3 | Đang dựng chỉ mục lần đầu: bảo «Dựng chỉ mục» mà không có nút | «Đang dựng chỉ mục lần đầu» kèm thanh chạy, chỉ khi `updating` đúng; không thì «Chưa có chỉ mục» kèm Thử lại; dựng xong thì tự tìm lại; không có lệnh dựng thì ghi «Chỉ mục sẽ tự dựng khi app chạy. Trong lúc chờ, dùng Ctrl+F trong tài liệu.» |
| 4 | Dải mật độ: mỗi Chương một nút 4–6 px, thiếu Chương không khớp | cả dải là một điều khiển, bấm chọn Chương khớp gần nhất, ← → đi qua Chương khớp; Chương không khớp là vạch thấp khi đã đọc đủ |
| 5 | Ctrl+Shift+F không làm gì; vào màn phải bấm ô tìm | phím chạy ở mọi màn, qua cổng rời màn; con trỏ vào ô tìm, chọn sẵn câu cũ; không chạy khi có hộp mở; đang ghép chữ thì chốt từ trước |
| 6 | Mười nút bấm xong mất focus: «Tìm không dấu», ✕ của điều kiện, «Bỏ hết điều kiện», «Về Nâng cao», «Hiện thêm N đoạn», «Ở lại kết quả», «Dựng chỉ mục», «Thử lại», «Đoạn khớp sau» ở đoạn cuối, «Trang sau» ở trang cuối | nút biến mất thì focus tới phần vừa đổi: ô tìm, «Thêm điều kiện», đoạn mới hiện hoặc dòng đang chọn; nút tới giới hạn dùng `aria-disabled`, không `disabled`, và Enter không chạy lệnh |
| 7 | Cấp Đoạn: xem nhanh luôn «Đoạn 1 / 1» | k / N theo Chương, ← → sang đoạn kế theo thứ tự trong Chương, tự sang trang có đoạn đó; N = 1 thì ẩn cụm |
| 8 | ↑ ↓ ở đầu, cuối danh sách vẫn sáng | mờ bằng `aria-disabled` |
| 9 | 1.100 px: nút › rơi xuống hàng riêng ở hai chỗ | cụm nút và số không gãy |
| 10 | Ba chỗ chữ (HD-101) | «Không có đoạn hay hồ sơ nào khớp…», chỉ nhắc điều kiện khi có; «Tìm không dấu «ong Sau»»; không lặp tên Quyển dưới tiêu đề Quyển |

## Phạm vi sửa

`app/src/lib/features/search/`, `app/src/lib/bridge/` (`tauri-search.ts`, `search.ts`, `sample-search.ts`), `app/src/lib/ui/basic/Button.svelte` (một thuộc tính «tới giới hạn»), `Pagination.svelte`, `app/src/lib/features/settings-general/ShortcutsGroup.svelte` (một dòng), `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép) và tệp sinh, `app/src/app/` (phím tắt), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- «Đã đọc đủ» do màn so số đoạn nhận được với `counts.segments` (lõi không trả cờ này); **chỉ đếm dòng có `segment_key` khác rỗng**, không dùng `rows.length`: lõi trả cả dòng khớp tiêu đề mà không đếm chúng. Số này cũng là số đầu ở câu «Đang hiện … trên …»; quyết định ở **một** chỗ rồi truyền xuống danh sách, dải, xem nhanh.
- Nhịp chờ là tham số mới `[tim] hien_dang_tim = 200` ms, `thu`, nguồn «TL 30/12, P-F32». Nút mở khóa **ngay** khi câu đổi; chỉ phần chữ và mờ chờ 200 ms.
- Câu khi quá 1.000 đoạn do [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) đặt: phiếu nào gộp sau thì ghép, chỉ một dòng.
- [P-E81](P-E81-tro-lai-dung-cho-dang-viet.md), [P-F19](P-F19-trang-ung-dung-thanh-tab.md) cũng sửa thư mục này: bên gộp sau lấy `main`.
- B5 chưa vẽ trạng thái đang tìm: ghi Chỗ lệch bản sao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đọc hết quá 100 đoạn ([P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md)); nút dựng lại chỉ mục.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hàng đạt; hàng 1 đến 6 có ca đỏ trước khi sửa, hàng 1 với 361 đoạn trong 96 Chương, và 90 đoạn cộng 10 dòng tiêu đề trên tổng 95.
- [x] Được đổi kỳ vọng ở `search.spec.js` (ca đếm 20 nút ở dải, bấm từng vạch bằng phím, màu từng nút, và ba ca chờ chữ «Không có kết quả») và `search-b29.spec.js` (ca tìm vạch bằng tên và `tabindex`). Kể tên ở Bàn giao.
- [ ] **Người kiểm:** xem hình trên Windows ở 1.100 và 1.440 px.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1333 đã duyệt Đạt.

## Không làm

Đổi thứ tự xếp hạng.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 mục TS, 13/13 mục phiếu. Đọc thêm: phần còn lại của `SearchPage`, `SearchResults`, `SearchPreview` (sửa chính các tệp này); `Button`, `Pagination`, `sample-search.ts`; khối phím và `commitWord` của `App.svelte`; `ORDER BY` của `n5_search/query.rs` (100 dòng đầu xếp theo độ khớp); bảng B5 dòng 872–898 (chữ khi không có kết quả).
- **Đã xong** Mười hàng của Bảng ca. «Đã đọc đủ» quyết định ở một chỗ (`complete` trong `SearchPage`), chỉ đếm dòng có `segment_key`. Nút mở khóa ngay khi câu, phạm vi hay điều kiện đổi; chữ «Đang tìm» và mờ chờ `[tim] hien_dang_tim`. `DraftResults` có thêm `chapters` để dải vẽ cả Chương không khớp; không đổi lõi.
- **Kiểm** Ca mới `app/tests/search-partial.spec.js`; bảng «ca → bộ thử» và kết quả ở PR #1333. Đổi kỳ vọng: `search.spec.js` (`measures the advanced toolbar…`, `R1 density arrows…`, `P-E13 row 21…`, `ignores a late query response…`, `R1 filters…`); `search-b29.spec.js` (`P-E13 density strip follows…`, và `P-B29 discards a resolver response…`: ca này ngoài danh sách của phiếu, đọc 100 trên 120 đoạn nên không còn «Đoạn 2 / 100»). `live-settings.spec.js` thêm dòng Ctrl+Shift+F.
- **Chỗ lệch bản sao** (B5, canvas `1798520565-0dc5`): B5 chưa vẽ trạng thái đang tìm, mới đọc một phần, dựng chỉ mục lần đầu, nút «Thử lại» ở «Chưa có chỉ mục»; dải mật độ là một điều khiển thay cho mỗi vạch một nút. Nợ hình: `no-hinh/P-F32.md`; ảnh ở `app/screenshots/P-F32/`.
- **Điểm nối** P-G08 đọc hết thì chỉ cần `complete` đúng, mọi số tự hiện lại. P-C35 đặt câu quá 1.000 đoạn ở khóa `search.results.partial`. Nút tới giới hạn dùng `atLimit` của `Button`.
- **Tiêu hao** Một phiên. Không có số đo hạn mức và ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
- **Câu hỏi cho TL**
  1. Tiêu đề khi chưa có chỉ mục giữ chữ cũ «Chưa có chỉ mục tìm kiếm», phiếu ghi «Chưa có chỉ mục». Giữ không?
  2. Ở «Theo Chương», k / N vẫn theo thứ tự lõi trả (như nay), còn cấp Đoạn theo thứ tự trong Chương. Có cần thống nhất không?
  3. Nút «Mở bản chính hiện tại» trong khung báo mốc cũ cũng mất focus khi bấm, không nằm trong mười nút của hàng 6 nên chưa sửa. Đưa vào phiếu nào?

**Đóng phiếu (TL, 30/12):** PR #1333 đã gộp vào `main` qua PR ghép #1368. TL trả lời: (1) giữ; (2) không cần thống nhất; (3) và mục Nên sửa giao [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md).
