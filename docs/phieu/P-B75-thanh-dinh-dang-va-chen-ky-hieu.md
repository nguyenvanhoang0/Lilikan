# P-B75 · Thanh định dạng và chèn ký hiệu

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** `StudioPage.svelte`, `app/src/lib/editor/`; [P-B74](P-B74-tim-va-thay-trong-chuong.md) (cùng đầu trang).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — (trình soạn P-B04, P-B25 đã gộp); **Mở khóa** phiếu mở rộng lược đồ định dạng (issue #383)

## Mục lục đọc

**7 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B75`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 343–344 | 343–344 | 87 |
| 2 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 39–39 | 39–39 | 111 |
| 3 | `docs/thiet-ke/van-ban/A0-Trang-tong.md` | dòng 143–149 | 143–149 | 42 |
| 4 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | Danh mục lệnh | 158–175 | 379 |
| 5 | `app/src/lib/editor/create-editor.ts` | dòng 45–112 | 45–112 | 307 |
| 6 | `app/src/lib/editor/DocEditor.svelte` | toàn tệp | 1–112 | 321 |
| 7 | `app/src/app/StudioPage.svelte` | dòng 742–831 | 742–831 | 184 |

## Mục tiêu

Tác giả chưa nhớ phím tắt vẫn định dạng được: bôi «tiếng tre», bấm Nghiêng; đặt con trỏ ở dòng tên cảnh, chọn Tiêu đề 1; mở Ký hiệu, bấm ✦ là chèn đúng chỗ con trỏ. Bấm nút nào thì vùng chọn và chỗ gõ vẫn giữ nguyên.

## Phạm vi sửa

`app/src/lib/editor/` (thanh định dạng, bảng ký hiệu, trạng thái nút), `app/src/app/StudioPage.svelte` (chỗ đặt thanh), `vi.json` (khối `studio.format.*`), `app/tests/editor.spec.js`, một dòng nợ hình. Chạy thẳng trên Chương thật vì chỉ dùng trình soạn (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- Hình theo `docs/thiet-ke/bang/A0-Trang-tong.dc.html`, thanh định dạng của Soạn thảo.
- **Chỉ có nút mà lược đồ hiện nay lưu được:** Hoàn tác, Làm lại, Đậm, Nghiêng, kiểu đoạn (Đoạn thường, Tiêu đề 1, Tiêu đề 2, ứng với mức 2 và 3 của lược đồ), Dấu phân cảnh, Ký hiệu. Gạch chân, danh sách, trích dẫn, liên kết, bảng, ảnh chưa lưu được thì không hiện, không vẽ nút mờ.
- Nút Đậm, Nghiêng có `aria-pressed` theo vùng chọn; vùng chọn nửa đậm nửa thường thì coi là chưa đậm. Hoàn tác, Làm lại mờ khi không còn gì.
- Thanh là `toolbar`: Tab vào một lần, mũi tên đi giữa các nút, Esc về vùng viết. Bấm nút không lấy focus khỏi vùng viết.
- **Ký hiệu:** bảng chọn gồm ✦ … → — « » “ ” ‘ ’. Chèn bằng chuột hoặc Enter; chèn xong đóng bảng, con trỏ đứng sau ký hiệu; một lần hoàn tác.
- Doc chỉ đọc thì không có thanh. Đang ghép Telex thì nút chờ chốt chữ rồi mới áp.
- Cửa sổ hẹp: nút cuối dồn vào ⋯, thanh không xuống hàng.

## Miền hỗ trợ

- Trong miền: MHT-12; vùng chọn qua nhiều đoạn, qua dấu phân cảnh; cửa sổ từ 760 px; năm chủ đề.
- Ngoài miền: gõ tắt `:sao:`; ghim lệnh; ký hiệu tác giả tự thêm; định dạng ngoài lược đồ hiện nay.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Thanh và trạng thái nút
- [ ] Kiểu đoạn, dấu phân cảnh, ký hiệu
- [ ] Cửa sổ hẹp, bàn phím, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; lưu, mở lại thì định dạng còn nguyên.
- [ ] Mỗi nút cho cùng kết quả với phím tắt đã có (Ctrl+B, Ctrl+I, Ctrl+Z, Ctrl+Y).
- [ ] Đổi đoạn thành Tiêu đề 1 rồi về Đoạn thường: ID đoạn không đổi.
- [ ] Bôi ba đoạn rồi bấm Đậm: cả ba đậm, một lần Ctrl+Z trả lại.
- [ ] Đo hình học: nút ≥ 40 px, thanh một hàng ở 760, 1.100 và 1.440 px; thanh không che dòng đầu của Chương.
- [ ] Nội dung lưu vẫn đạt `content-schema.json`.
- [ ] Ảnh chụp Sáng và Tối; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** gõ Telex rồi bấm Đậm giữa chừng trên Windows.

## Không làm

Mở rộng lược đồ lưu; thanh nổi khi bôi chữ; bộ định dạng vai trò; tìm và thay ([P-B74](P-B74-tim-va-thay-trong-chuong.md)).

## Bàn giao
