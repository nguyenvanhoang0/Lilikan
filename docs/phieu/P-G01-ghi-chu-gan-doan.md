# P-G01 · Ghi chú gắn đoạn: ghi, xem, đánh dấu xong ngay cạnh bản văn

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, sao lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 22:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2210-cot-cong-cu.md), HD-57. Bảng `doc_notes` và bảng Ghi chú trên dữ liệu mẫu đã có; chưa có ca dùng ghi, lệnh hay chỗ nối nào. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 1.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G01`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 34–60 | 34–60 | 151 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 60–205 | 60–205 | 443 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/check_dismissals.rs` | dòng 1–120 | 1–120 | 454 |
| 4 | `app/src/lib/features/tool-rail/NotesPanel.svelte` | dòng 1–120 | 1–120 | 449 |
| 5 | `app/src/lib/features/tool-rail/notes.ts` | dòng 1–36 | 1–36 | 186 |
| 6 | `app/src/lib/features/tool-rail/note-book.ts` | dòng 1–60 | 1–60 | 213 |
| 7 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 64–64 | 64–64 | 60 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 2171–2181 | 2171–2181 | 158 |
| 9 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 60–63 | 60–63 | 84 |

## Mục tiêu

Đang viết Chương 12, bôi «tiếng tre gõ vào nhau», bấm Ghi chú, gõ «xem lại mùi dầu đèn ở cảnh đầu cầu». Đoạn có dấu ở lề, bảng Ghi chú có dòng đó; bấm thì tới đúng đoạn. Sửa chữ quanh đó, ghi chú vẫn theo. Xong thì đánh dấu, dòng gạch đi. Đóng app mở lại, sao lưu rồi phục hồi vẫn đủ.

## Bất biến

1. Ghi chú không vào nội dung Doc: không đổi số tiếng, không ra khi chép hay xuất, không vào lịch sử Hoàn tác của bản văn.
2. Neo của ghi chú đi theo chữ như neo của Timeline: tìm lại được thì gắn lại, không thì «Cần gắn lại», **không bao giờ tự xóa ghi chú**.
3. Lưu Chương có 500 ghi chú không chậm hơn mức đã đạt của Timeline ở cùng số neo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Không bôi gì, bấm Ghi chú | gắn vào đoạn có con trỏ |
| 3 | Ghi chú cho cả Chương, không gắn đoạn | cho phép, xếp đầu bảng |
| 4 | Xóa cả đoạn có ghi chú; Ctrl+Z | «Cần gắn lại», còn chữ trích; hoàn tác thì về đúng chỗ |
| 5 | Sửa, xóa ghi chú; Hoàn tác từ thông báo | trả đúng hàng cũ |
| 6 | Dời bản thảo vào Truyện, thành Chương; Lưu trữ, khôi phục | ghi chú đi theo |
| 7 | Xem mốc cũ, khôi phục phiên bản cũ | ghi chú hiện theo bản đang viết; dòng nào không khớp thì «Cần gắn lại» |
| 8 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đủ, neo khớp |
| 9 | Hai khung cùng một Chương; kho chỉ đọc | cả hai thấy; chỉ xem, nút mờ kèm lý do |
| 10 | Mất phản hồi, gửi lại cùng `op_id` | một ghi chú |
| 11 | Lọc «Chưa xong», «Tất cả»; huy hiệu trên ray | đúng số chưa xong |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` và bộ thử; codec gói nếu thiếu cột; `src-tauri/src/` (lệnh và `AnchorSaveHook`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (`ed_note_add` đã có, thêm lệnh đọc, sửa, xóa, đánh dấu; phiếu cho phép); `app/src/lib/features/tool-rail/`, `app/src/lib/editor/` (dấu ở lề), `app/src/app/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Cần cột mới (trạng thái xong) thì một migration nền.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Tên lệnh nêu ở kế hoạch, theo tiền tố `ed_note_`.
- **Neo mất rồi trở lại** (ca 4): lưu nay bỏ qua neo đã mất ở `n3_editor/anchor/scan.rs`. [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) thêm phép thử lại theo vai neo; phiếu này đăng ký vai của mình, không viết phép thứ hai. P-G03 chưa gộp thì để ca này làm cuối, sau khi lấy `main`.
- Dùng ca dùng neo của N3 với `owner_part` của N3; nghe `AnchorSaveHook` như M4.
- Khác `chapter_notes` («gửi đọc thử», «góp ý», chủ N1): không gộp hai bảng.
- Dấu ở lề là lớp hiển thị; bấm dấu thì mở bảng ở đúng dòng. Bảng lệnh có «Ghi chú cho vùng chọn».
- Thanh nổi có nút Ghi chú, cắm vào chỗ chung của [P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) nếu đã gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. MHT-06; 500 ghi chú mỗi Chương.
- **Ngoài miền:** ghi chú của Quyển, của Truyện; góp ý của người khác; nhắc hẹn; bảng Tài liệu trên ray.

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
