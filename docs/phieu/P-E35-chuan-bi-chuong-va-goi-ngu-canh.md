# P-E35 · Chuẩn bị chương: gói bản gốc kèm ngữ cảnh cho người dịch, biên tập

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Đối chiếu bản dịch, trang Truyện.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 6, 7. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 30/12 theo [đối chiếu mục đích 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0914-ban-dich.md), MD-131. TL sửa 31/12 theo [đối chiếu mục đích 31/12 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1021-ban-dich.md), MD-257. TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2230.md). TL sửa 1/1 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0030.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md) ([P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md), [P-M74](P-M74-luot-ra-ban-dich.md) đã gộp) ([P-E12](P-E12-thuat-ngu-ban-dich.md) đã gộp #1156) ([P-B50](P-B50-noi-doi-chieu-ban-dich.md) đã gộp #1175); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E35`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1277–1291 | 1277–1291 | 414 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/context.rs` | dòng 95–343 | 95–343 | 756 |
| 3 | `docs/thiet-ke/van-ban/M07-Ngon-ngu-doi-chieu.md` | dòng 1–33 | 1–33 | 255 |
| 4 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 1–58 | 1–58 | 642 |

## Mục tiêu

Tác giả chọn Chuẩn bị chương cho Chương 12, ngôn ngữ đích Anh, người nhận «Biên tập viên». Xem trước có bản gốc, 6 thuật ngữ đã duyệt, 3 hồ sơ. Bỏ một hồ sơ còn ẩn bí mật, chọn «Kèm bản dịch EN» vì biên tập viên cần cả hai, viết lời nhắn rồi xuất một tệp `.md`. Mở lại từ lịch sử thấy đúng nội dung đã xuất.

## Phạm vi sửa

`app/src/lib/features/translation/`, `app/src/lib/bridge/`, `app/tests/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`; `src-tauri/src/translation.rs`. Lõi `m10_tr/` có sẵn `suggestions`, `preview`, `export`, `open_export`; phiếu cho phép dùng chung hàm đổi Markdown của `n1_vault/export/` (mở ra cho mô-đun qua điểm nối), thêm hàm liệt kê gói đã xuất, `op_id` cho `export`, dòng đầu tệp, phép so ngôn ngữ, và đổi mã lỗi của `export` từ `input.invalid` thành `conflict.stale` khi thuật ngữ hay hồ sơ đã chọn đổi.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Lệnh mới: `tr_context_suggest`, `tr_context_preview`, `tr_context_export`, `tr_context_open`, `tr_context_list` (lịch sử theo Chương). `export` nhận `op_id` làm ID gói.
- Ghi tệp theo đường của `vault_export` (adapter mở hộp chọn chỗ). Ghi lỗi thì gói vẫn ở lịch sử và xuất lại được.
- Dòng đầu tệp cho người đọc: «Mùa gió chướng · Chương 12 · v2 · ngày xuất»; ID để cuối tệp.
- Tác giả tự chọn hồ sơ bằng `wiki_profile_find`: gợi ý đọc `wiki_text_links`, tới đợt 5 mới có dữ liệu, nên danh sách gợi ý trống thì ẩn.
- So ngôn ngữ theo mã gốc: «en-US» khớp «en».
- **Dòng thuật ngữ kèm ghi chú** («Kiếm Tâm → Heart Sword · chỉ dùng khi Hạnh giễu»): thiếu nó thì hai cách dịch của một từ không ai hiểu chọn cái nào. Ghi chú có thể có điều riêng nên thấy ở xem trước và bỏ được từng dòng.
- **«Lời nhắn cho người nhận»**: một ô, dùng mục `free` lõi đã có.
- **«Kèm bản dịch <ngôn ngữ>»**: chỉ hiện khi Chương đã có bản dịch; vào tệp thành phần riêng sau bản gốc, ghi rõ phiên bản. Lõi nay nhận một Doc: phiếu cho phép nhận thêm một Doc dịch của chính Doc đó.
- **Bản văn trong tệp giữ định dạng** như Xuất Markdown của Chương: đậm, nghiêng, dấu phân cảnh, đoạn cách nhau một dòng trống; áp cả cho bản dịch kèm theo và đoạn trích. Nay `plain` ở `m10_tr/context.rs` lấy chữ trần, các đoạn dính vào nhau. Dùng chung hàm đổi ở `n1_vault/export/markdown.rs`. Một ca: Chương có chữ nghiêng, hai cảnh, lời thoại thì phần bản văn giống tệp Xuất Markdown, trừ dòng tên.
- Bản gốc là bản đang hiện ở khung, cùng luật với [P-G52](P-G52-xuat-dung-ban-dang-hien.md); một ca khi đang viết v2.
- **Khác phiên bản:** bản dịch làm từ v1 mà bản gốc trong tệp là v2 thì xem trước và đầu phần bản dịch ghi «Bản dịch này theo v1, bản gốc trong tệp là v2», không chặn; «Cần rà» không bắt được ca này. Mở từ trang Truyện, nơi không có khung, thì lấy bản chính. Hai ca.
- **Đoạn trích** nới ra cho trọn đoạn, cắt trên cây tài liệu rồi mới đổi sang Markdown; phần thân tách khỏi dòng tên Chương. Một ca trích giữa câu in đậm.
- Bản dịch đang «Cần rà» thì xem trước và đầu phần bản dịch ghi «Cần rà · bản gốc đã đổi», không chặn; một ca.
- Thứ gì đi vào tệp phải thấy ở xem trước; giao diện không tự thêm. Dữ kiện theo mốc tắt thì chỉ xuất phần tác giả chọn đích danh.
- Xem trước trả danh sách mục đã chọn mà không còn dùng được (hồ sơ vào Lưu trữ), để màn nêu tên, không bỏ lặng lẽ.
- Wiki tắt vẫn xuất được bản văn và thuật ngữ.
- Bản xuất cố định theo mốc đã xem trước; Chương đổi giữa xem trước và xuất thì vẫn xuất đúng mốc đã xem, màn báo đã có bản mới hơn. Thuật ngữ hoặc hồ sơ đã chọn đổi thì `conflict.stale`, xem trước lại.
- **Cần thiết kế:** bản sao chưa có hộp riêng cho bước chọn; dùng khuôn hộp A11, ghi vào nợ hình.
- **Dòng hồ sơ cũng kèm tên gốc:** «Kiếm Tâm → Heart Sword», chưa có tên đích thì «Lão Lục (chưa có tên đích)». Chọn cả hồ sơ lẫn thuật ngữ của nó thì gộp một dòng. Gói đã xuất trước đó giữ nguyên. Thêm một ca thử.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 20.000 tiếng, 200 thuật ngữ.
- **Ngoài miền:** gửi thẳng cho người nhận; định dạng khác Markdown; nhập bản dịch trả về.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu; nội dung tệp khớp từng dòng với xem trước.
- [ ] Chương đổi giữa xem trước và xuất: tệp đúng mốc đã xem. Đổi tên một hồ sơ đã chọn: `conflict.stale`.
- [ ] Hồ sơ đã bỏ không có trong **phần ngữ cảnh** của tệp; tên còn nằm trong chữ của Chương thì màn báo.
- [ ] Gửi lại lượt xuất: một gói. Ghi tệp lỗi rồi xuất lại từ lịch sử.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Dịch tự động; giới hạn tiết lộ của M7 bước 2.

## Bàn giao

Điền trước khi mở PR.
