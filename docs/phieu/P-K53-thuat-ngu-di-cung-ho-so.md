# P-K53 · Thuật ngữ đi cùng hồ sơ: sửa ghi chú không mất Đã duyệt, đổi tên thì nhắc, tra được bằng tên bản dịch

- **Tạo lúc** 2027-01-02 13:35 (UTC+07:00)
- **Ảnh hưởng đến** Bản dịch, Thuật ngữ, Wiki.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 13:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1312-ban-dich.md), MD-432, MD-433, MD-434. Câu 15, 44 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md): chủ dự án đã chốt không phải duyệt lại. TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md). TL sửa 2/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1630.md), mục 3.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K19](P-K19-tim-ho-so-theo-noi-dung.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K53`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 300–380 | 300–380 | 258 |
| 2 | `app/src/lib/bridge/story-terms.ts` | dòng 1–80 | 1–80 | 377 |
| 3 | `app/src/lib/features/wiki-browse/browse.ts` | dòng 1–70 | 1–70 | 305 |
| 4 | `app/src/lib/features/command-palette/palette.ts` | dòng 150–200 | 150–200 | 206 |
| 5 | `docs/phieu/P-F76-thuat-ngu-danh-sach-va-trang-doc.md` | dòng 34–60 | 34–60 | 556 |

## Mục tiêu

Dịch tới Chương 20, tác giả ghi thêm «chỉ dùng khi Hạnh giễu» vào mười thuật ngữ đã duyệt. Cả mười vẫn là Đã duyệt, gói gửi người dịch vẫn đủ mười tên. Nay cả mười rơi về Đề xuất và biến khỏi gói.

Đang rà bản tiếng Anh, gõ «Windward Wharf» vào Wiki thì ra đúng hồ sơ «Bến Gió». Nay app nói không có và mời tạo hồ sơ thứ hai.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Thuật ngữ Đã duyệt: chỉ sửa ghi chú; chỉ gắn hay gỡ hồ sơ | vẫn Đã duyệt, vẫn ở gói; thông báo không nói «về Đề xuất» |
| 2 | Đổi Gốc, Đích, hoặc một trong hai ngôn ngữ của mục Đã duyệt | hộp Sửa có nút chính «Lưu và duyệt», nút phụ «Lưu, để Đề xuất», như lúc thêm: tác giả tự sửa một chữ gõ nhầm thì không phải đi tìm lại để duyệt. Bước duyệt lỗi thì theo ca 6c của P-F76 |
| 3 | Thuật ngữ Từ chối, Đề xuất mà sửa ghi chú | giữ trạng thái đang có |
| 4 | Hồ sơ đổi tên «Kiếm Tâm» thành «Tâm Kiếm»; thuật ngữ gắn với nó còn ghi «Kiếm Tâm» | trang đọc và hàng có dòng «Hồ sơ nay tên «Tâm Kiếm»» kèm «Đổi Gốc theo hồ sơ». Bấm thì đổi chữ Gốc và **giữ Đã duyệt**, vì cách dịch không đổi; có Hoàn tác |
| 4b | Gốc cố ý là bí danh («Sáu Đò») | chữ Gốc là **tên khác** của hồ sơ nên cũng có dòng nhắc; «Bỏ qua» nhớ theo bộ ba thuật ngữ, chữ Gốc, tên hồ sơ lúc đó: đổi tên lần nữa thì nhắc lại |
| 4c | Chữ Gốc **chưa từng** là tên của hồ sơ | không nhắc |
| 4d | Đổi theo hồ sơ mà đã có thuật ngữ trùng Gốc và ngôn ngữ | báo trùng, mở thuật ngữ đó; không ghi |
| 4e | Hồ sơ «Kiếm Tâm» có tên khác «Heart Sword»; thuật ngữ cặp EN → JA có Gốc «Heart Sword» | không nhắc: ngôn ngữ nguồn của thuật ngữ khác **ngôn ngữ của Truyện**. Không so nhãn ngôn ngữ của tên: nhãn giữ từ lúc tạo, Truyện đổi sang tiếng Anh thì nhãn vẫn là tiếng Việt |
| 4f | Đổi «Ông Sáu» thành «Ông Tám», bỏ chọn «Giữ tên cũ làm tên khác»; mở lại sau nhiều tháng | vẫn nhắc: «Ông Sáu» từng là tên của hồ sơ. Lượt đổi tên đã Hoàn tác thì không tính. Sang máy khác hay phục hồi từ sao lưu thì không nhắc theo tên đã bỏ |
| 5 | Vừa đổi tên hồ sơ kèm thay chữ ([P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md)) | thông báo nêu thêm «2 thuật ngữ còn ghi «Ông Sáu»», mở đúng bảng, lọc đúng hai hàng |
| 6 | Danh sách Wiki và «@» ở Bảng lệnh: gõ «Heart Sword», tên đích **đã duyệt** | ra hồ sơ «Kiếm Tâm», hàng ghi «EN · Heart Sword»; nhóm riêng «Khớp tên bản dịch», đứng giữa «Khớp tên» và «Khớp nội dung» của P-K19; ô Sắp xếp áp trong từng nhóm |
| 7 | Như ca 6, thuật ngữ còn Đề xuất, hay không gắn hồ sơ; công cụ Thuật ngữ tắt | không ra theo tên đó |
| 8 | Gửi lại cùng `op_id`; kho chỉ đọc | một kết quả; mờ kèm lý do |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/`, `crates/lilikan-core/src/modules/m02_wiki/` và `crates/lilikan-core/src/contracts/` (chỉ phần trả tên) và bộ thử; `src-tauri/src/` (tệp lệnh Thuật ngữ); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/features/translation-terms/`, `wiki-browse/`, `command-palette/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- Lõi so bốn trường (Gốc, Đích, hai ngôn ngữ) sau khi chuẩn hóa như lúc ghi. Ca thử `every_edit_returns_to_pending_and_status_can_be_put_back` đổi kỳ vọng.
- Ca 4 là một lối riêng của lệnh sửa, chỉ nhận khi Gốc mới đúng bằng tên chính của hồ sơ đang gắn; không mở đường cho lượt sửa khác giữ Đã duyệt.
- **Lõi tự xét có nhắc hay không**, trả một cờ ở từng hàng; màn không tự so. Lối giữ Đã duyệt ở ca 4 kiểm cùng điều kiện. Tên khác và tên đã bỏ do M2 trả qua `contracts/`; tên đã bỏ lấy từ nhật ký đổi tên của [P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md) (`local_wiki_rename_ops`), phiếu đó chưa gộp thì để ca 4f lại.
- Ca 4b: «Bỏ qua» nhớ trên máy, như các lựa chọn hiển thị khác; không thêm cột.
- Ca 5: [P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md) chưa gộp thì để lại, bên gộp sau nối.
- Ca 6 dùng bảng nhớ thuật ngữ theo Truyện đã có (`bridge/story-terms.ts`), không thêm lệnh, không chép tên về Wiki.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** gạch tên ở bản dịch ([P-E47](P-E47-ten-wiki-trong-vung-viet.md)); tự thay chữ ở bản dịch; lõi dò tên theo thuật ngữ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 thử cả ở gói gửi người dịch.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử ca 1, 4, 6 trên Windows.

## Không làm

Cột bản dịch ở trang Truyện ([P-F60](P-F60-dich-ca-truyen.md)).

## Bàn giao

Điền trước khi mở PR.
