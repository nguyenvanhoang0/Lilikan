# P-G63 · Cảnh không nhảy chỗ: Enter ở đầu đoạn giữ ID, và bốn ca còn lại của cảnh giữ chỗ

- **Tạo lúc** 2026-12-31 10:00 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Soạn thảo.
- **Bản sửa của** Không có. Gộp P-E88 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Câu 6 của người làm và ba mục Nên sửa ở các lượt duyệt vòng 3, 4 của [#1462](https://github.com/nguyenvanhoang0/Lilikan/pull/1462) (P-G36). TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md). TL sửa 31/12 theo mô phỏng [#1767](https://github.com/nguyenvanhoang0/Lilikan/pull/1767). TL sửa 31/12 theo mô phỏng [#1772](https://github.com/nguyenvanhoang0/Lilikan/pull/1772). Hàng 6, 7 từ Bàn giao [#1753](https://github.com/nguyenvanhoang0/Lilikan/pull/1753) (P-G47).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1772 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) đã gộp #1462); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 5.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G63`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-G36-canh-giu-cho-theo-hai-dau.md` | dòng 24–80 | 24–80 | 1.062 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 1–202 | 1–202 | 644 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 1–200 | 1–200 | 873 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/edit.rs` | dòng 1–200 | 1–200 | 915 |
| 5 | `app/tests/editor.spec.js` | dòng 379–400 | 379–400 | 131 |
| 6 | `docs/phieu/P-B04-editor-toi-thieu.md` | dòng 30–60 | 30–60 | 344 |
| 7 | `app/src/lib/editor/extensions.ts` | dòng 139–235 | 139–235 | 449 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/span.rs` | dòng 600–695 | 600–695 | 439 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/flow.rs` | dòng 545–687 | 545–687 | 568 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/verbatim.rs` | dòng 50–131 | 50–131 | 350 |

## Mục tiêu

Sửa «nắng» thành «mưa» rồi xóa luôn từ cuối cảnh 1 sang đầu cảnh 2, app lưu một lượt; bấm Ctrl+Z một lần để lấy lại phần vừa xóa. Hai cảnh về đúng chữ của mình. Nay 36 trên 80 lượt thử, cảnh 2 nằm đè lên chữ của cảnh 1 mà không có việc nào báo.

## Bất biến

1. **Không im lặng:** cảnh không chắc chỗ thì «Cần gắn lại»; không bao giờ nhận chữ của cảnh khác mà không báo.
2. Mọi ca đang đúng của P-G36 giữ nguyên kết quả. Ca 1b là ngoại lệ duy nhất của Bất biến 3 ở phiếu đó.
3. Lượt lưu Chương có 500 cảnh không chậm hơn P-G36.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; sửa một từ ở cảnh trước thay vì cảnh sau | đoạn trở lại cùng ID và còn ít nhất nửa số chữ của lần gắn trước thì cảnh theo về đoạn đó |
| 1b | Như ca 1 mà đoạn trở lại chỉ còn dưới nửa số chữ cũ | «Cần gắn lại», nêu Chương và chữ cũ |
| 1c | Chương có hai đoạn giống hệt nhau, một đoạn bị xóa qua ranh giới rồi hoàn tác | về đúng đoạn theo ID; không chắc thì «Cần gắn lại» |
| 2 | Cảnh hết bằng dấu cách; Enter ngay trước dấu cách đó rồi viết câu mới | cảnh dừng ở chỗ xuống đoạn, câu mới không thuộc cảnh; cả khi câu mới mở đầu bằng «— » |
| 3 | Chia đoạn có ranh giới, nối đoạn đầu của cảnh sau vào nửa dưới, hoàn tác hết trong một lượt lưu | đầu cảnh sau ở đầu đoạn của nó, không ở cuối đoạn trên |
| 4 | Xóa qua ranh giới mà hai từ có chung chữ cái đầu («đêm», «đến») | ranh giới không cắt giữa một từ |
| 5 | 500 chuỗi ngẫu nhiên sửa, xóa, nối, chia, hoàn tác từng bước, gộp 1 đến 3 thao tác mỗi lượt lưu; chữ của mỗi cảnh mang một dấu riêng | sau mỗi lượt lưu, cảnh không chứa chữ mang dấu của cảnh khác, hoặc có việc «Cần gắn lại»; hoàn tác hết thì mọi cảnh về đúng vùng đầu |
| 6 | Nối hai đoạn rồi tách ở chỗ khác trong **một** lượt lưu; tên đã nối và cảnh ở phần cuối | theo chữ sang đoạn mới; không chắc thì «Cần gắn lại». Nay phép so chung chỉ nhận một lượt tách hoặc nối |
| 7 | Nguồn trích của hồ sơ (`citations`) ở đoạn vừa tách, nối, dời | đi theo đoạn như tên đã nối; nay giữ luật cũ nên mất chỗ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/anchor.rs`, `crates/lilikan-core/src/foundation/n3_editor/anchor/` và bộ thử; `crates/lilikan-core/src/modules/m02_wiki/` (chỉ nguồn trích, ca 7) và bộ thử; `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save/` (các ca qua `ed_doc_save` thật). Không lệnh, không migration, không giao diện. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- **Làm Phần 2 trước:** lỗi thật đang làm sai chỗ gắn cảnh, sửa ở giao diện, không chạm phần lõi dưới đây.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Ca 1 thử ngưỡng `keeps_half` sẵn có trước; không đạt ca 5 thì chọn «Cần gắn lại», không thêm luật đoán.
- Ca 2 do TL chọn: chỗ xuống đoạn là chỗ hết cảnh.
- Ca 1b: việc «Cần gắn lại» như P-G36 đang mở; Chương và chữ cũ màn tự đọc từ lần gắn trước, không đổi `review.rs`.
- Ca 2: câu mới mới chỉ có «— » chưa có chữ thì cũng dừng cảnh.
- Ca 5 dùng hạt giống cố định, in hạt giống khi đỏ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** cắt dán giữa hai Chương.

## Phần 2 · Enter ở đầu đoạn: chữ giữ nguyên ID đoạn, cảnh không nhảy sang đoạn trống (từ P-E88 cũ)

### Mục tiêu

Cảnh «Đêm trên đò» gắn với đoạn «Hạnh bước lên cầu.». Tác giả đặt con trỏ trước chữ «Hạnh» rồi nhấn Enter để chừa một dòng: câu «Hạnh bước lên cầu.» vẫn thuộc cảnh. Nay đoạn trống mới giữ ID cũ, câu văn nhận ID mới, nên cảnh, ghi chú nhảy sang dòng trống (mô phỏng đo 10/10 lượt).

### Bất biến

1. **ID đi theo chữ.** Tách một đoạn: phần **có chữ** giữ ID; cả hai có chữ thì phần đầu giữ, như nay.
2. Mỗi ID có ở đúng một khối; mọi khối nội dung đều có ID.
3. Hoàn tác, Làm lại trả đúng cây và ID như trước thao tác; không thêm bước hoàn tác thừa.
4. Lưu lại bản không đổi chữ không tạo revision mới chỉ vì ID.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, đoạn thường | đoạn trống nhận ID mới, câu văn giữ ID, cảnh giữ đúng câu |
| 2 | Enter ở giữa đoạn; ở cuối đoạn | phần đầu giữ ID; đoạn trống phía sau nhận ID mới, như nay |
| 3 | Enter ba lần liền ở đầu đoạn | câu văn giữ ID suốt |
| 4 | Enter ở đầu tiêu đề có chữ | giữ nguyên như nay, đã đúng: xanh cả trước lẫn sau |
| 5 | Enter ở đoạn trống | đoạn đang có giữ ID, đoạn mới nhận ID mới |
| 6 | Ca 1 rồi Ctrl+Z, Ctrl+Y; Backspace nối lại | ID về đúng, cảnh còn nguyên |
| 7 | Dán một đoạn có sẵn ID trùng vào ngay trước đoạn gốc | đoạn gốc giữ ID, đoạn dán nhận ID mới, như nay |
| 8 | Đang ghép Telex ở đầu đoạn rồi Enter | chữ không mất, như ca 1 |
| 9 | Cảnh và điểm Viết tiếp ở đoạn đó | vẫn trỏ câu văn (ghi chú do P-G01 thử) |

### Phạm vi sửa

`app/src/lib/editor/extensions.ts` và bộ thử của nó, `app/tests/editor.spec.js`, một ca ở `app/tests/live-scenes.spec.js`; vế «điểm Viết tiếp» của ca 9 thử ở `app/tests/writing-flow.spec.js`. [P-G47](P-G47-ten-khac-chi-khac-dau-va-ten-song-qua-tach-doan.md) (#1753) đang sửa `anchor/scan.rs`, `scan/flow.rs`: bên gộp sau lấy `main`. Bước đổi ID không được đặt `addToHistory: false`, để Ctrl+Z trả đúng ID. Không Rust.

### Hợp đồng

- Nay `BlockId` đặt `keepOnSplit: false`: sau Enter ở đầu đoạn, khối đầu **trống** giữ ID, khối sau **có chữ** không có ID, tức không có cặp trùng nào. Giữ thiết lập đó; nhận ra đúng trường hợp này trong bước gán ID rồi chuyển ID sang khối có chữ, khối trống nhận ID mới. Đường dán và đường nạp nội dung giữ luật hiện tại. Lượt đổi ID của lần tách ở đầu đoạn nằm **trong cùng bước hoàn tác**, như đường dán đang làm: để ngoài lịch sử thì Ctrl+Z nối hai đoạn lại sẽ giữ ID mới và cảnh mất chỗ. Ca 6 hôm nay đang đúng, là ca hồi quy: xanh cả trước lẫn sau.
- **Sửa ca cũ** `keeps a paragraph id while its text is edited or split`: chờ con trỏ về đầu dòng rồi mới bấm Enter. Nay ca chỉ xanh khi con trỏ chưa kịp về đầu dòng, tức không hề kiểm điều nó nói.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Doc 20.000 tiếng.
- **Ngoài miền:** sửa lại chỗ gắn đã sai trong kho cũ.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3, 4, 6, 7 đỏ trước khi sửa.
- [ ] Bộ thử của P-G36 đạt, không đổi kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1886 đã duyệt Đạt).
- [x] Phần 2: Mọi ca của Bảng ca; ca 1, 3, 9 đỏ trước khi sửa.
- [x] Phần 2: Ca cũ đã sửa chạy lặp 120 lượt khi máy tải nặng: 0 đỏ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1886 đã duyệt Đạt.

## Không làm

Sửa hộp Gắn lại.

## Bàn giao

- **Đã đọc** 10/10 mục phiếu, bước bắt đầu, ma-rust, ma-ts, mô phỏng #1767, #1772. Đọc thêm: cả `scan/`, duyệt vòng 3, 4 của #1462, Bàn giao P-G47.
- **Đã xong** Cả hai phần. Không migration, lệnh hay kiểu TS mới.
- **Phần 2** `assignBlockIds`: nửa trên không có chữ (kể cả chỉ có dấu cách), nửa dưới còn chữ cũ thì ID sang nửa dưới, trong cùng bước hoàn tác. Tiptap chép ID sang nửa dưới khi tách, nên cặp trùng ID có thật.
- **Phần 1** `flow.rs` xét tách, nối tới khi hết (ca 3, 6); `hunks.rs` không cắt giữa từ (ca 4); `regain.rs` cho cảnh về đoạn cùng ID còn nửa số chữ (ca 1, 1c); `stray.rs` mở «Cần gắn lại» khi cảnh bỏ lại quá nửa số chữ lúc hoàn tác hay dồn đoạn và không còn chữ nào của mình đứng ở đoạn cũ (ca 1b, 5). Ca 7: thêm vai nguồn trích vào `paragraph_roles`.
- **Kỳ vọng đổi** Dòng cuối `a_verbatim_paragraph_is_not_enough_on_its_own` của P-G36 trái ca 1c: nay cảnh về đúng đoạn theo ID. Tệp mẫu `p-g47/paragraph-moves.json`, ca `split_at_start`: dòng trống mang ID mới.
- **Ca 5** 500 chuỗi đạt (mã cũ sai 16). Ngoài bộ: 1.200 chuỗi khác sai 6.
- **Số đo** (bản gỡ lỗi, Linux, 500 cảnh) gõ 18 ms, mã cũ 23; dời cả 500 cảnh 31 ms, mã cũ 33. Chưa đo Windows.
- **Sửa vòng 1** B1: cắt một phần cảnh dán thành đoạn mới thì cảnh ở lại với phần còn đứng (`still_standing`). B2: chậm vì `span.rs` (`is_only_one`, `had_twin`) dò lại cả Chương cho từng cảnh, không phải vì `stray.rs`; nay mỗi bản cũ dò một lần. Dán lại 500 đoạn: PR cũ 26,0 giây, nay 0,19, `main` 0,18. Viết lại 500 cảnh tại chỗ: nay 0,37 (người duyệt đo ở PR cũ: 15,8), `main` 0,24. Ca đỏ trên mã cũ của PR: `a_scene_stays_where_its_text_still_stands_when_a_paragraph_is_pasted_elsewhere`, `a_scene_stays_on_the_sentences_left_in_its_paragraph`. Ca `many_scenes_share_one_search_of_the_old_text` đếm số lần dò để giữ B2. Sau khi lấy `main` mới: đủ bộ Rust, Node 810/810, Playwright bốn tệp về cảnh 216/216.
- **Kiểm** Bộ kiểm ở `AGENTS.md` đạt trên Linux; ba ca N5 về tệp chỉ đọc đỏ khi chạy bằng root, đạt bằng người dùng thường. Playwright 21 tệp có trình soạn; ca mới 10/10, ca cũ đã sửa 120/120. Còn đỏ `pending-saves.spec.js` «P-E60 case 9», đỏ cả với mã của `main`.
- **Tiêu hao** 2 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp)

1. Ca 1b: lượt lưu **kế** vẫn tự gắn lại theo ca 10 của P-G36 khi nguyên văn cuối của cảnh còn đúng một chỗ. Giữ vậy không?
2. Cảnh bị xóa hẳn mà Chương có sẵn đoạn giống hệt: nay chờ gắn lại, trước đó nhảy sang đoạn kia. Đúng ý ca 1c không?
3. Nguồn trích qua hai đoạn vẫn theo luật cũ. Cần đi theo đoạn không?
4. Từ mới gõ sát ranh giới trong cùng lượt lưu với cú xóa thuộc cảnh trước, dù có thể là chữ của cảnh sau. Giữ vậy không?
5. Hoàn tác một đoạn ngoài cảnh rồi nối nó vào cuối cảnh trong cùng lượt lưu thì đọc như gõ tiếp ở cuối cảnh, nên khi tách lại cảnh giữ luôn đoạn đó (hạt giống 50013). Giữ vậy không?

**Đóng phiếu (TL, 2/1):** PR #1886 đã gộp vào `main` qua PR ghép #1974. Cảnh giữ chỗ khi cắt dán một phần, dán lại cả Chương. Chuỗi hiếm còn lại ở P-K48, P-C53 hàng 6.
