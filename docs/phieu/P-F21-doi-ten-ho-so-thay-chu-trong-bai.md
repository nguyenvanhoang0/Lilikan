# P-F21 · Đổi tên hồ sơ thì thay được chữ trong bản văn, có xem trước và Hoàn tác

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-41 (phần 2). Chủ dự án chốt chức năng này 14/12 (17 §6.9, «Đổi tên Wiki có tùy chọn thay văn bản»), tới nay chưa phiếu nào nhận. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 6. TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md). TL sửa 1/1 theo mô phỏng [#1713](https://github.com/nguyenvanhoang0/Lilikan/pull/1713). TL sửa 1/1 theo mô phỏng [#1723](https://github.com/nguyenvanhoang0/Lilikan/pull/1723). TL sửa 1/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0130.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX, Hợp đồng · **Mô phỏng** #1723 đã duyệt 1/1 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) đã gộp #1323) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F21`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 81–213 | 81–213 | 599 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 535–535 | 535–535 | 89 |
| 3 | `docs/phieu/P-E58-thay-hang-loat-khong-tinh-chu-go.md` | dòng 20–61 | 20–61 | 388 |
| 4 | `app/src/lib/features/wiki-browse/RenameDialog.svelte` | dòng 1–49 | 1–49 | 197 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 213–255 | 213–255 | 192 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 24–265 | 24–265 | 930 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 34–63 | 34–63 | 102 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 413–525 | 413–525 | 423 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/anchor_save.rs` | dòng 30–57 | 30–57 | 104 |
| 10 | `app/src/lib/editor/create-editor.ts` | dòng 395–415 | 395–415 | 58 |

## Mục tiêu

Tới Chương 30, đổi «Ông Sáu» thành «Ông Tám». Hộp đổi tên có «Thay chữ ở 42 chỗ đã xác nhận»; xem trước từng chỗ, bỏ chọn hai chỗ là lời kể cũ, bấm Đổi tên. Bốn mươi chỗ đổi, liên kết còn nguyên. Hoàn tác thì cả tên và chữ trở lại.

## Bất biến

1. Chỉ thay ở liên kết **đã xác nhận của đúng hồ sơ**; chỗ khớp chữ mà chưa xác nhận không bị đụng.
2. Đổi tên và thay chữ là **một giao dịch**: lỗi ở một Chương thì không Chương nào đổi, tên cũng không đổi.
3. Mỗi Chương bị đổi có revision mới và mốc trong Phiên bản; liên kết ở mọi chỗ vừa thay vẫn là đã xác nhận.
4. Hoàn tác trả đúng những chỗ của lượt đó. Chỗ đã sửa tay sau lượt thay thì giữ, nói còn bao nhiêu.
5. Chữ thay hàng loạt không tính là chữ gõ (P-E58).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hai hồ sơ cùng tên «Alex», đổi Alex #2 | Alex #1 giữ nguyên chữ |
| 3 | Chỗ xác nhận bằng tên khác («Sáu Đò») | không thay; hộp nói thay tên nào |
| 3b | Đổi hai lần liên tiếp: Sáu, Tám, Chín | lần nào cũng thay đủ 40 chỗ |
| 3c | Quên chọn thay chữ, hay bỏ chọn hai chỗ | đổi tên xong thông báo ghi «Còn 42 chỗ ghi «Ông Sáu»», kèm «Thay chữ…» mở đúng bản xem trước |
| 4 | «ông Sáu» giữa câu, «Ông Sáu» đầu câu | giữ kiểu hoa thường của tiếng đầu; cả cụm viết hoa («ÔNG SÁU») thì chữ mới cũng viết hoa cả |
| 5 | Một Chương đang mở, có chữ chưa lưu | lưu trước rồi thay; con trỏ ở lại đúng chữ đang đứng, chữ đó bị thay thì về cuối tên mới |
| 6 | Neo lỗi thời, mất chỗ | không thay, liệt kê riêng |
| 7 | Chương ở Lưu trữ, bản thảo đã gộp | không thay, có nêu |
| 7b | Chương 12 có v1 là bản chính, đang viết v2 | chỉ thay ở **bản đang viết**. Hộp nêu «3 Chương có bản chính khác bản đang viết: bản chính vẫn ghi «Ông Sáu»» kèm tên Chương; thông báo sau khi đổi nhắc lại |
| 7c | Sau 7b, chuyển về viết v1 rồi bấm «Thay chữ…» của ca 3c | thay được ở v1 |
| 8 | Bỏ chọn «Giữ tên cũ làm tên khác» (mặc định chọn sẵn) | tên cũ không nằm ở Tên khác, kể cả khi trước đó tác giả đã tự ghi nó ở đó (Hoàn tác trả lại), đúng 17 §6.9; lõi nay luôn giữ nên lượt này gỡ trong cùng giao dịch |
| 9 | Mất phản hồi, gửi lại cùng `op_id`; kho bận; kho chỉ đọc | một lượt; Thử lại; mờ kèm lý do |
| 10 | 3.000 Chương, 5.000 chỗ | không treo màn: hộp ghi «Đang thay ở 5.000 chỗ…», tự lưu đợi được; ghi số đo. Quá 5 giây trên máy CI thì nêu ở Bàn giao |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; `crates/lilikan-core/src/foundation/n3_editor/` (mở một hàm hẹp cho đường lưu sẵn có); `docs/phat-trien/sqlite/workspace/m02_wiki/` (một migration, số kế sau tệp của #1651), `docs/phat-trien/sqlite/so_chu_so_huu.toml`; `src-tauri/src/wiki.rs`, `main.rs`; `app/src/lib/editor/` (giữ con trỏ); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/` (hộp đổi tên), `app/src/app/` (khung đang mở đọc lại); `app/tests/`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Ba lệnh:** `wiki_profile_rename_preview` (chỉ đọc: từng chỗ sẽ thay, chỗ không thay kèm lý do); `wiki_profile_rename` nhận thêm danh sách chỗ cần thay và «giữ tên cũ», vắng thì như nay; `wiki_profile_rename_undo` { `op_id`, `target_op_id` }.
- **Lưu Chương:** N3 mở một hàm nhận giao dịch, Doc văn xuôi, revision mong đợi, nội dung và các điểm nối neo, đi qua đúng `write_doc`; không cần quyền sửa của khung vì khung đang mở đã lưu trước. Adapter truyền **mọi** điểm nối neo đã đăng ký, để neo của Timeline không lệch.
- Mỗi Doc trong lượt dùng một `op_id` con, sinh cố định từ `op_id` của lượt và ID của Doc: N3 lấy `op_id` làm ID mốc nên không dùng lại một mã cho hai Doc. Lượt hoàn tác cũng vậy.
- **Dữ liệu hoàn tác** ở bảng mới `wiki_rename_ops` của M2: tên trước, tên khác đã thêm hay gỡ, và từng chỗ (Doc, revision trước và sau, neo, chữ cũ). Chỉ dùng ở máy này, không vào gói (`dong_goi = "may"`): sau phục hồi thì không hoàn tác được nữa, chữ và tên vẫn đủ. Số migration kế sau tệp của #1651; #1651 chưa gộp thì chờ.
- **Hoàn tác là một lượt ở lõi**, không phải đổi tên ngược: trả tên, chữ, và gỡ tên khác do chính lượt đó thêm.
- Khung đang mở: Ctrl+Z **không** đi qua lượt thay; chỉ nút Hoàn tác của lượt đó trả lại.
- Khôi phục phiên bản trước lượt thay: [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) chỉ so chữ của lần gắn vừa mất, nên phiếu này tự làm phần thử chữ của lần gắn liền trước, kèm một ca.
- Theo đúng hàng «Đổi tên Wiki có tùy chọn thay văn bản» ở 17 §6.9. Mặc định ô thay chữ **không** chọn sẵn.
- Đổi tên trong cốt truyện (nhân vật lấy tên mới từ một Chương) là thêm tên khác, không dùng phiếu này; hộp có một câu nói vậy.
- **Chỗ của tên chính** xét theo chữ **đang có trong bài** so với tên chính cũ, bỏ qua hoa thường, giữ dấu; không xét theo `name_id`, vì đổi tên giữ dòng tên cũ làm tên khác. Chỗ vừa thay thì trỏ sang dòng tên chính mới trong cùng lượt; Hoàn tác trả lại dòng cũ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thay ở ghi chú, ý tưởng, bài viết của hồ sơ khác; thay theo khoảng Chương.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa; ca 1, 5, 9 qua lệnh thật.
- [ ] **Người kiểm:** đổi tên một nhân vật ở truyện thật trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự xác nhận tên.

## Bàn giao

- **Đã đọc** 10/10 mục phiếu, 12/12 bước bắt đầu, ma-rust, ma-ts, mô phỏng #1713, #1723. Đọc thêm: `anchor/scan.rs`, `scan/edit.rs`, `text_links.rs`, `citations/reader.rs`, `StudioPage.svelte`, `DocPane.svelte`, `edit-handover.ts` (khép phiên trước khi ghi), `sqlite/README.md` (tên bảng theo máy).
- **Đã xong** Mọi ca của Bảng ca. Bảng «ca → bộ thử» ở thân PR.
- **Cách làm** `n3_editor/prose.rs` đọc, thay và lưu văn xuôi qua đúng `write_doc`. `m02_wiki/rename.rs` chạy một giao dịch: tên, chữ, liên kết, nhật ký `local_wiki_rename_ops`. M2 biết chỗ nào đổi nên tự đặt lại neo của mình (cả nguồn trích chứa tên); neo của phần khác do N3 dò. Khôi phục bản trước lượt thay: lượt dò thử thêm chữ của các lần gắn trước, không chỉ lần liền trước.
- **Ca 5** Soạn thảo đóng khi sang trang hồ sơ, nên ca này xảy ra ở nút Hoàn tác của thông báo. `outside-write.ts`: lưu, khép phiên, ghi, rồi mở lại bản mới với con trỏ đúng chữ. Chưa lưu được thì chưa ghi gì.
- **Ca 10** 3.000 Chương, 5.000 chỗ, một giao dịch, bản gỡ lỗi trên Linux: xem trước 0,6 giây, đổi 4,5 giây, hoàn tác 4,5 giây. Chưa đo Windows.
- **Chỗ lệch bản sao** (A20 mục 2): bỏ «Cách đổi › Đổi tên từ mốc» và dòng đường dẫn (hộp P-E05 vốn không có); mỗi chỗ thêm ô chọn, mỗi Chương một đầu đề (Mục tiêu đòi bỏ chọn từng chỗ); thêm phần «Không thay» và câu bản chính (ca 3, 6, 7, 7b); «bí danh» ghi là «tên khác» như các hộp khác; «Xem trước lại» tự chạy khi bài đã đổi.
- **Kỳ vọng đổi** `wiki-write.spec.js`: bỏ ca «gỡ tên khác lỗi khi hoàn tác» vì nay là một lượt ở lõi; menu «Đổi tên…» kèm lý do khi kho chỉ đọc.
- **Ngoài phạm vi** Mục lục đọc của P-K40 đổi số dòng cuối của `body.rs` (phien-code.md §3).
- **Kiểm** __KIEM__
- **Còn mở** Người kiểm trên Windows. Phần hình: [nợ hình](../phat-trien/no-hinh/P-F21.md).
- **Tiêu hao** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp)

1. Phiếu ghi bảng `wiki_rename_ops`, đóng gói `may`. `sqlite/README.md` buộc bảng theo máy mang `local_`, nên tên là `local_wiki_rename_ops`. Giữ vậy được không?
2. Nhật ký đổi tên chưa có hạn giữ: mỗi lượt một hàng, 5.000 chỗ khoảng 1 MB. Có cần dọn theo ngày như lượt gộp không?
3. Ở Truyện mà bản chính tự theo bản vừa viết, lượt thay làm bản đang viết thành bản chính, như khi gõ. Có chấp nhận không?
