# P-G03 · Tên nhân vật đã xác nhận: chữ trở về thì liên kết trở về

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-40, MD-41 (phần 1). [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) để việc tự gắn lại ngoài phạm vi; đo trên lõi thật: thay hết «Ông Sáu» rồi Hoàn tác thì 4 trên 4 liên kết vẫn mất. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 1. TL sửa và tách 30/12 theo mô phỏng [#1303](https://github.com/nguyenvanhoang0/Lilikan/pull/1303). Vòng 2 [#1312](https://github.com/nguyenvanhoang0/Lilikan/pull/1312): TL chốt nốt.

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Hợp đồng · **Mô phỏng** #1312 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) đã gộp #1238); **Mở khóa** [P-E47](P-E47-ten-wiki-trong-vung-viet.md), [P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md)

## Mục lục đọc

**8 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G03`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 79–166 | 79–166 | 396 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 203–350 | 203–350 | 514 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/anchor_save.rs` | dòng 1–42 | 1–42 | 153 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 72–290 | 72–290 | 659 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 55–321 | 55–321 | 857 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/edit.rs` | dòng 19–95 | 19–95 | 366 |
| 7 | `src-tauri/src/state.rs` | dòng 210–230 | 210–230 | 52 |
| 8 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–60 | 32–60 | 800 |

## Mục tiêu

Chương 12 có bốn chỗ «Ông Sáu» đã xác nhận. Thay hết thành «Ông Tám», lưu, bấm Hoàn tác, lưu: bốn liên kết trở lại như cũ.

## Bất biến

1. Chỉ gắn lại khi **cùng đoạn, cùng vị trí, đúng nguyên chữ** đã xác nhận. **Và** bản ngay trước lượt lưu không có chữ đó ở vị trí đó, tức chính lượt lưu này đưa chữ về (mô phỏng: không có điều kiện này thì 14 trên 548 neo gắn nhầm vào chỗ N3 vừa từ chối; có thì 0), **và** chữ đó không nằm trọn trong phần cuối giữ nguyên của đoạn: chữ cũ bị dời tới thì không tính là trở về (vòng 2 đo: 32 trên 591 gắn nhầm, thêm điều kiện thì 0, Hoàn tác vẫn đủ 591). Khác một trong các điều kiện thì để ở phần mất chỗ như nay; không đi tìm chữ ở chỗ khác.
2. Gắn lại giữ nguyên quyết định và hồ sơ; không tạo quyết định mới. Chỗ đã **từ chối** cũng trở lại, vẫn là từ chối.
3. Hai neo mất trùng khít một chỗ, chỗ đó chồng một liên kết **đã xác nhận** còn chỗ, hoặc trùng khít một chỗ đã quyết định: không gắn, giữ mất chỗ. Vị trí của neo còn chỗ tính theo bản vừa lưu. Neo của Timeline, của ý không tính.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua đường lưu thật; sáu lượt gõ và lưu xen giữa | như Mục tiêu |
| 2 | Xóa cả đoạn rồi Hoàn tác | đoạn cùng ID trở lại thì liên kết trở lại |
| 3 | Thay thành «Ông Tám», gõ thêm trước tên, rồi tự gõ lại «Ông Sáu» | không gắn: vị trí đã khác |
| 4 | Khôi phục phiên bản cũ (đường `with_restore`) | theo cùng luật |
| 4b | «ra Sáu Sáu», liên kết ở chữ đầu, sửa thành «đi Sáu Sáu Sáu», lưu; rồi lưu một lượt chỉ gõ ở đoạn khác | không gắn |
| 4c | «Ông Sáu gọi Ông Sáu.», chỉ chỗ đầu đã xác nhận; sửa thành «Bác Hai gọi Ông Sáu.», rồi «Ông Sáu.» | không gắn |
| 4d | Từ chối «Sáu», xác nhận «Ông Sáu»; đổi thành «Bác Sáu», rồi Hoàn tác | «Ông Sáu» trở lại, «Sáu» vẫn là từ chối |
| 4e | Chỗ mất nay chồng một liên kết đã xác nhận vừa dời tới | giữ mất |
| 5 | Neo của Timeline, ghi chú ở cùng đoạn | không đổi hành vi |
| 10 | Chương 20.000 tiếng, 500 liên kết mất chỗ | lưu thêm dưới 20 ms ở bản phát hành, cả khi 500 neo ở một đoạn; bản trước lượt lưu chỉ đọc một lần |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (`text_links`, `anchor_save`) và bộ thử; `crates/lilikan-core/src/foundation/n3_editor/anchor.rs`, `anchor/scan.rs`, `anchor/scan/edit.rs` và bộ thử (phiếu cho phép); một câu ở phiếu P-M93. Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch**, lần gắn `lost` giữ sẵn đoạn, vị trí và chữ trích (mô phỏng đã thử).
- App chưa đăng ký `WikiAnchorSave` ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) làm): trước đó Mục tiêu chỉ kiểm ở bộ thử lõi qua `ed_doc_save` thật. Thêm một câu ở Bất biến 5 của P-M93 dẫn sang phiếu này.
- **`scan.rs` nay bỏ qua neo đã mất**, nên điểm nối lúc lưu không bao giờ được gọi cho chúng. Phép thử lại chỉ bật cho chủ **và vai neo** đăng ký; vai khác giữ như nay. [P-G01](P-G01-ghi-chu-gan-doan.md), [P-K20](P-K20-nguon-cua-ho-so.md) dùng lại cơ chế này cho vai của mình, theo cùng luật.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12.
- **Ngoài miền:** «nhắc tới ở Chương nào» ([P-F29](P-F29-ho-so-nhac-toi-o-chuong-nao.md)); phần đi theo gói (P-K04, P-A86); Có mặt, Được nhắc, Góc nhìn theo cảnh (chờ chủ dự án); thay chữ khi đổi tên hồ sơ ([P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md)).

## Tiến độ

- [x] Kế hoạch: bỏ qua theo [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4 (mô phỏng đã duyệt); bảng ca và bộ thử ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa; ca 1, 2, 4 đi qua đường lưu thật của N3.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1323 đã duyệt Đạt).
- [ ] Các ca của P-M93 đạt; chỉ đổi kỳ vọng ở ca đưa chữ về như cũ, nếu có.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1323 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1323 đã duyệt Đạt.

## Không làm

Vẽ gạch trong vùng viết ([P-E47](P-E47-ten-wiki-trong-vung-viet.md)).

## Bàn giao

- **Đã đọc** 8/8 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, báo cáo mô phỏng #1312. Đọc thêm: phần còn lại của `text_links.rs`, `text_links/reader.rs` (luật chồng chỗ, chỗ đọc quyết định); `n3_editor/mod.rs` và `restore.rs` (đường khôi phục); `m04_tl/parts/anchor_save.rs` (điểm nối không được đổi).
- **Đã xong** Chữ trở về đúng chỗ cũ thì liên kết tên trở về, cùng quyết định, không thêm hàng `wiki_text_links`. Không migration, không đổi lệnh.
- **Ca đỏ** 7 ca đỏ trên mã cũ. Ca 3, 4b, 4c, 4e và hai ca của bất biến 3 đòi «không gắn» nên xanh sẵn (hồi quy). Gỡ từng điều kiện: 10/10 lần gỡ làm đỏ đúng ca của nó.
- **P-M93** đổi một ca: `relinking_a_lost_place_keeps_its_decision` nay đưa chữ về lệch chỗ một dấu cách, để neo vẫn mất.
- **Số đo ca 10** (bản phát hành tắt LTO, Linux, 20.000 tiếng, 500 liên kết đã mất; trung vị 7 lượt, trừ lượt lưu cùng bản văn không có liên kết): gõ thêm 2,5 ms, Hoàn tác thêm 10,5 ms, dù rải 50 đoạn hay dồn một đoạn. Chưa đo trên Windows, và khi vừa có 500 neo mất vừa có nhiều neo còn chỗ.
- **Điểm nối** [P-G01](P-G01-ghi-chu-gan-doan.md), [P-K20](P-K20-nguon-cua-ho-so.md): khai vai ở `AnchorSaveHook::returning_roles`, chọn neo được về ở `choose_returning`. Mặc định cả hai đều trống. N3 giữ bất biến 1, phần sở hữu giữ bất biến 3.
- **Kiểm** bộ kiểm ở `AGENTS.md` đạt trên Linux; ba ca N5 về tệp chỉ đọc đỏ khi chạy bằng root, đạt khi chạy bằng người dùng thường. CI chưa chạy.
- **Còn mở** App chưa đăng ký `WikiAnchorSave` ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md)), nên tác giả chưa thấy gì đổi.
- **Tiêu hao** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp)

1. Hai liên kết **đã xác nhận** cùng trở lại mà chồng nhau một phần: phiếu chỉ nói trùng khít. Đã chọn giữ mất cả hai, vì bất biến 6 của P-M93 không cho chồng nhau.
2. Đoạn có tên lặp: gõ «S» sát trước «Sáu» cuối trong «Sáu, Sáu» thì N3 báo mơ hồ và neo mất, dù tên còn nguyên. Hoàn tác không đưa nó về, vì theo bất biến 1 chữ đó đã có sẵn. Trong mẫu ngẫu nhiên dày tên lặp, khoảng 2% neo mất không về vì lý do này hoặc vì một tên lặp đã nằm sẵn ở chỗ đó. Giữ vậy không?
3. Neo mất đã «Bỏ» quyết định vẫn được tính khi xét hai neo trùng khít, đúng chữ của bất biến 3.

**Đóng phiếu (TL, 30/12):** PR #1323 đã gộp vào `main` qua PR ghép #1355. TL trả lời: giữ cả ba cách đã chọn. Ca thử hai neo trở lại giao [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md).
