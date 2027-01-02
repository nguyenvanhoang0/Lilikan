# P-G01 · Ghi chú gắn đoạn: ghi, xem, đánh dấu xong ngay cạnh bản văn

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, sao lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 22:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2210-cot-cong-cu.md), HD-57. Bảng `doc_notes` và bảng Ghi chú trên dữ liệu mẫu đã có; chưa có ca dùng ghi, lệnh hay chỗ nối nào. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 1. TL sửa 30/12 theo mô phỏng [#1359](https://github.com/nguyenvanhoang0/Lilikan/pull/1359). TL chốt 30/12 theo mô phỏng vòng 2 [#1393](https://github.com/nguyenvanhoang0/Lilikan/pull/1393). TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md). TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1530.md). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md). TL sửa 2/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0430.md).

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX, Hợp đồng · **Mô phỏng** #1393 đã duyệt 30/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) đã gộp) ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) đã gộp #1462); **Mở khóa** —

## Mục lục đọc

**13 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G01`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 63–209 | 63–209 | 446 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/check_dismissals.rs` | dòng 1–120 | 1–120 | 454 |
| 3 | `app/src/lib/features/tool-rail/NotesPanel.svelte` | dòng 1–120 | 1–120 | 449 |
| 4 | `app/src/lib/features/tool-rail/notes.ts` | dòng 1–36 | 1–36 | 186 |
| 5 | `app/src/lib/features/tool-rail/note-book.ts` | dòng 1–60 | 1–60 | 213 |
| 6 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 2171–2181 | 2171–2181 | 158 |
| 7 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 61–64 | 61–64 | 197 |
| 8 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 34–91 | 34–91 | 317 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 67–110 | 67–110 | 344 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 440–486 | 440–486 | 152 |
| 11 | `src-tauri/src/editor.rs` | dòng 236–247 | 236–247 | 51 |
| 12 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4048–4052 | 4048–4052 | 121 |
| 13 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 488–549 | 488–549 | 253 |

## Mục tiêu

Đang viết Chương 12, bôi «tiếng tre gõ vào nhau», bấm Ghi chú, gõ «xem lại mùi dầu đèn ở cảnh đầu cầu». Đoạn có dấu ở lề, bảng Ghi chú có dòng đó; bấm thì tới đúng đoạn. Sửa chữ quanh đó, ghi chú vẫn theo. Xong thì đánh dấu, dòng gạch đi. Đóng app mở lại, sao lưu rồi phục hồi vẫn đủ.

## Bất biến

1. Ghi chú không vào nội dung Doc: không đổi số tiếng, không ra khi chép hay xuất, không vào lịch sử Hoàn tác của bản văn.
2. **Hai loại neo, hai luật; không bao giờ tự xóa ghi chú.**
   - **Vùng chọn** (vai `note_range`): neo ôm vùng chữ. Chữ trong vùng đổi mà đoạn còn thì ghi chú vẫn hiện ở đoạn đó, ghi «chữ đã đổi». Mất cả đoạn thì «Cần gắn lại». Chữ trở về thì neo trở về, theo phép của P-G03.
   - **Cả đoạn** (vai `note_paragraph`): neo **rỗng** ở đầu đoạn, sống qua mọi lần sửa trong đoạn. Mất đoạn thì «Cần gắn lại»; đoạn cùng ID có lại trong bản vừa lưu mà bản ngay trước không có thì neo trở về.
3. Lưu Chương có 500 ghi chú không chậm hơn mức đã đạt của Timeline ở cùng số neo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Không bôi gì, bấm Ghi chú; sau đó sửa bất kỳ chữ nào trong đoạn | gắn vào đoạn có con trỏ; ghi chú vẫn ở đoạn đó (mô phỏng: neo ôm cả đoạn thì mất ngay) |
| 2b | Vùng chọn qua nhiều đoạn | ghi được; mất đoạn đầu **hoặc** đoạn cuối thì «Cần gắn lại» |
| 3 | Ghi chú cho cả Chương, không gắn đoạn | cho phép, xếp đầu bảng |
| 4a | Vùng chọn: xóa chữ, lưu, Ctrl+Z, lưu | «chữ đã đổi» hoặc «Cần gắn lại», còn chữ trích; hoàn tác thì về đúng chỗ |
| 4b | Cả đoạn: xóa đoạn, lưu, Ctrl+Z, lưu | «Cần gắn lại», không có chữ trích; hoàn tác, đoạn cùng ID có lại thì ghi chú về đầu đoạn |
| 4c | Ghi chú «Cần gắn lại» **hoặc «chữ đã đổi»**, bôi chỗ mới, bấm «Gắn lại» | gắn vào vùng đang chọn |
| 5 | Sửa, xóa ghi chú; Hoàn tác từ thông báo | trả đúng hàng cũ |
| 6 | Dời bản thảo vào Truyện, thành Chương; Lưu trữ, khôi phục | ghi chú đi theo |
| 6b | Chia Chương ([P-A99](P-A99-chia-chuong-loi.md)) | ghi chú đi theo đoạn, kể cả ghi chú «chữ đã đổi» mà đoạn còn (nay `Fate::Lost` để nó ở lại Chương đầu); ghi chú cả Chương ở Chương đầu; Hoàn tác trả đủ |
| 7 | Xem mốc cũ, khôi phục phiên bản cũ | ghi chú hiện theo bản đang viết; dòng nào không khớp thì «Cần gắn lại» |
| 8 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đủ, neo khớp |
| 9 | Khung viết và khung xem mốc cũ của cùng Chương ([P-E25](P-E25-noi-cot-phien-ban.md)); kho chỉ đọc | cả hai thấy; chỉ xem, nút mờ kèm lý do |
| 10 | Mất phản hồi, gửi lại cùng `op_id` | một ghi chú **và một neo** |
| 11 | Lọc «Chưa xong», «Tất cả»; huy hiệu trên ray | đúng số chưa xong |
| 12 | Enter ngay trước chỗ có ghi chú, chữ sang đoạn mới | ghi chú theo chữ sang đoạn đó, không ghi «chữ đã đổi» |
| 13 | Đang gõ hay sửa dở một ghi chú mà đóng cửa sổ (Alt+F4), đổi màn, đổi Chương | hỏi một lần; ở lại thì chữ và con trỏ còn nguyên. Đăng ký qua `registerPendingSave`; nối cả đóng cửa sổ, đổi màn, đổi kho, theo cách [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md) đã làm |
| 13b | Backspace nối đoạn có ghi chú vào đoạn trên; ghi chú cho cả đoạn bị nối | theo sang đoạn nhận chữ |
| 14 | Chữ trích có hai chỗ ở các đoạn liền kề | không đoán: giữ «chữ đã đổi» hoặc «Cần gắn lại» |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` và bộ thử, gồm `anchor/scan.rs` (chỉ luật trở về của neo rỗng); `src-tauri/src/` (lệnh, `state.rs`: thêm vào danh sách điểm nối đã đăng ký, lệnh lưu đọc từ đó); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (độ dài một ghi chú, 4.000 ký tự, phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (`ed_note_add` đã có, thêm lệnh đọc, sửa, xóa, đánh dấu; phiếu cho phép); `app/src/lib/features/tool-rail/`, `app/src/lib/editor/` (dấu ở lề), `app/src/app/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration, không codec: `doc_notes` đã có cột `done`; sao lưu, nhập gói, Sao chép, dời bản thảo đã mang ghi chú và neo.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt (`lam-tu-dong.md` §4).** Lệnh: `ed_note_list`, `ed_note_add`, `ed_note_update` (chữ và đã xong), `ed_note_remove`, `ed_note_restore`, `ed_note_relink`.
- Lệnh lưu dùng danh sách điểm nối **đã đăng ký**, không ghi cứng, để phiếu sau khỏi quên.
- Xóa trả nguyên dòng cùng `anchor_id`; Hoàn tác đưa dòng về đúng neo đó, không tạo neo mới. Neo không còn ghi chú thì không được chặn phép kiểm «bản thảo trống» (`empty_drafts.rs`).
- Thêm ghi chú thì lưu chữ đang gõ trước, rồi gắn vào đúng revision vừa lưu.
- Xếp theo thứ tự đoạn (A0 xếp mới trước: ghi Chỗ lệch).
- **Neo mất rồi trở lại** (ca 4): lưu nay bỏ qua neo đã mất ở `n3_editor/anchor/scan.rs`. [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) thêm phép thử lại theo vai neo; phiếu này đăng ký vai của mình, không viết phép thứ hai. P-G03 chưa gộp thì để ca này làm cuối, sau khi lấy `main`.
- Dùng ca dùng neo của N3 với `owner_part` của N3; nghe `AnchorSaveHook` như M4.
- Khác `chapter_notes` («gửi đọc thử», «góp ý», chủ N1): không gộp hai bảng.
- Dấu ở lề là lớp hiển thị; bấm dấu thì mở bảng ở đúng dòng. Bảng lệnh có «Ghi chú cho vùng chọn».
- Thanh nổi có nút Ghi chú, cắm vào chỗ chung của [P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) nếu đã gộp.
- Nhận ra đoạn quay lại của neo rỗng ở `brings_back`: hai đầu cùng đoạn, cùng vị trí 0, và đoạn đó không có ở bản trước mà có ở bản sau. Không dùng `self.edit()` cho việc này: hàm đó coi đoạn thiếu như chữ trống. Không đổi `AnchorSaveHook`.
- Tách, nối đoạn dùng lại phép của P-G36; ca Enter ở đầu đoạn có ghi chú thử cùng [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md).
- Ca 13: Phạm vi thêm `app/src/lib/workspace/` (chỉ phần đăng ký).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. MHT-06; 500 ghi chú mỗi Chương.
- **Ngoài miền:** tự trở về của vùng chọn qua nhiều đoạn; đưa ghi chú chưa xong vào Cần xử lý (`note_open`); ghi chú của Quyển, của Truyện; góp ý của người khác; nhắc hẹn; bảng Tài liệu trên ray.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 8 chạy qua lưu thật và gói thật.
- [ ] Có số đo lưu Chương với 0, 100, 500 ghi chú.
- [ ] **Người kiểm:** Telex trong ô ghi chú, xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bảng Tài liệu.

## Bàn giao

Điền trước khi mở PR.
