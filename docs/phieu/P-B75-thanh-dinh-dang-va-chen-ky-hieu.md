# P-B75 · Thanh định dạng và chèn ký hiệu

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** `StudioPage.svelte`, `app/src/lib/editor/`; [P-B74](P-B74-tim-va-thay-trong-chuong.md) (cùng đầu trang, đã gộp 22/12 #572).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 22/12 (TL) theo mô phỏng #574, chủ dự án đồng ý 20:03: menu «Kiểu đoạn», «Chèn» theo A0, cách thử ⋯, focus, Telex, vùng viết bị khóa giữa phiên, nút «Tìm».

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #574 đã duyệt 22/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — (trình soạn P-B04, P-B25 đã gộp); **Mở khóa** phiếu mở rộng lược đồ định dạng (issue #383)

## Mục lục đọc

**12 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B75`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 343–344 | 343–344 | 87 |
| 2 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 39–39 | 39–39 | 111 |
| 3 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 312–322 | 312–322 | 21 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 342–343 | 342–343 | 9 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1902–1911 | 1902–1911 | 163 |
| 6 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3855–3881 | 3855–3881 | 743 |
| 7 | `app/src/lib/editor/create-editor.ts` | dòng 45–63 | 45–63 | 75 |
| 8 | `app/src/lib/editor/create-editor.ts` | dòng 250–321 | 250–321 | 249 |
| 9 | `app/src/lib/editor/DocEditor.svelte` | toàn tệp | 1–141 | 434 |
| 10 | `app/src/app/StudioPage.svelte` | dòng 389–434 | 389–434 | 234 |
| 11 | `app/src/app/StudioPage.svelte` | dòng 762–870 | 762–870 | 231 |
| 12 | `app/src/lib/ui/overlay/MenuButton.svelte` | dòng 64–111 | 64–111 | 78 |

## Mục tiêu

Tác giả chưa nhớ phím tắt vẫn định dạng được: bôi «tiếng tre», bấm Nghiêng; đặt con trỏ ở dòng tên cảnh, chọn Tiêu đề 1; mở «Chèn», bấm ✦ là chèn đúng chỗ con trỏ. Bấm nút nào thì vùng chọn và chỗ gõ vẫn giữ nguyên.

## Phạm vi sửa

`app/src/lib/editor/` (thanh định dạng, bảng ký hiệu, trạng thái nút), `app/src/app/StudioPage.svelte` (chỗ đặt thanh), `vi.json` (khối `studio.format.*`), `app/tests/editor.spec.js`, một dòng nợ hình. Chạy thẳng trên Chương thật vì chỉ dùng trình soạn (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- Hình theo `docs/thiet-ke/bang/A0-Trang-tong.dc.html`, thanh định dạng của Soạn thảo: «Kiểu đoạn» là một menu; «Chèn» là một menu chứa Dấu phân cảnh và lưới Ký hiệu; «Tìm» ở cuối thanh, mở thanh tìm của P-B74 (như Ctrl+F).
- **Chỉ có nút mà lược đồ hiện nay lưu được:** Hoàn tác, Làm lại, Đậm, Nghiêng, kiểu đoạn (Đoạn thường, Tiêu đề 1, Tiêu đề 2, ứng với mức 2 và 3 của lược đồ), Dấu phân cảnh, Ký hiệu, cùng nút Tìm. Gạch chân, danh sách, trích dẫn, liên kết, bảng, ảnh chưa lưu được thì không hiện, không vẽ nút mờ.
- Nút Đậm, Nghiêng có `aria-pressed` theo vùng chọn; vùng chọn nửa đậm nửa thường thì coi là chưa đậm. Hoàn tác, Làm lại mờ khi không còn gì. Trạng thái nút đổi cả khi chỉ dời con trỏ.
- Nút trên thanh và ô ký hiệu cao từ 40 px, dựng bằng token khoảng cách có sẵn (bản sao 32–34 px: ghi vào «Chỗ lệch bản sao»).
- Thanh là `toolbar`: Tab vào một lần, mũi tên đi giữa các nút, Esc về vùng viết. Bấm bằng **chuột** thì focus và vùng chọn ở lại vùng viết. Bấm bằng **bàn phím** thì Đậm, Nghiêng, Hoàn tác, Làm lại và Kiểu đoạn giữ focus ở nút vừa bấm; chèn ký hiệu hoặc dấu phân cảnh thì về vùng viết.
- **Ký hiệu:** lưới gồm ✦ … → — « » “ ” ‘ ’ theo thứ tự này, mỗi ô có tên đọc. Đang bôi chữ thì ký hiệu thay chữ đã bôi, như gõ. Đang chọn dấu phân cảnh thì giữ dấu, chèn vào đoạn kế bên. Chèn bằng chuột hoặc Enter; chèn xong đóng bảng, con trỏ đứng sau ký hiệu; một lần hoàn tác.
- Doc mở chỉ đọc thì không có thanh. Vùng viết bị khóa tạm giữa phiên thì thanh ở nguyên chỗ, mọi nút sửa mờ và lệnh bị chặn; mở khóa thì trở lại đúng trạng thái.
- **Đang ghép Telex** thì nút chờ chốt chữ rồi mới áp, và chỉ áp khi vẫn là trình soạn đó và còn sửa được. Con trỏ không bôi chữ: Đậm áp cho chữ gõ tiếp, từ vừa chốt giữ nguyên, như Ctrl+B.
- Chỗ chứa hẹp: nút cuối dồn vào ⋯, thanh không xuống hàng. Đo theo bề rộng **chỗ chứa thanh**, không theo cửa sổ: ở cửa sổ từ 760 px thanh vẫn đủ chỗ nên ⋯ không hiện; ca thử dựng thanh trong chỗ chứa 360 px.

## Miền hỗ trợ

- Trong miền: MHT-12; vùng chọn qua nhiều đoạn, qua dấu phân cảnh; cửa sổ từ 760 px; năm chủ đề.
- Ngoài miền: gõ tắt `:sao:`; ghim lệnh; ký hiệu tác giả tự thêm; định dạng ngoài lược đồ hiện nay.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Thanh và trạng thái nút
- [ ] Kiểu đoạn, dấu phân cảnh, ký hiệu, nút Tìm
- [ ] Cửa sổ hẹp, bàn phím, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; lưu, mở lại thì định dạng còn nguyên.
- [ ] Mỗi nút cho cùng kết quả với phím tắt đã có (Ctrl+B, Ctrl+I, Ctrl+Z, Ctrl+Y). Ctrl+Y phải làm lại được; chưa gắn thì gắn.
- [ ] Đổi đoạn thành Tiêu đề 1 rồi về Đoạn thường: ID đoạn không đổi. Bôi qua hai đoạn rồi đổi kiểu: cả hai ID không đổi.
- [ ] Bôi ba đoạn rồi bấm Đậm: cả ba đậm, một lần Ctrl+Z trả lại.
- [ ] Gõ rồi chèn ✦ ngay: một Ctrl+Z chỉ bỏ ✦, chữ vừa gõ còn nguyên.
- [ ] Đang chọn dấu phân cảnh rồi chèn ✦: dấu phân cảnh còn, ✦ ở đoạn kế bên.
- [ ] Dời con trỏ từ chữ đậm sang chữ thường: nút Đậm đổi trạng thái.
- [ ] Khóa vùng viết giữa phiên: bấm Đậm không đổi gì; mở khóa thì dùng lại được.
- [ ] Bấm nút Tìm: thanh tìm của P-B74 mở như Ctrl+F.
- [ ] Chỗ chứa 360 px: thanh một hàng, nút cuối ở trong ⋯ và dùng được bằng bàn phím.
- [ ] Đo hình học: nút ≥ 40 px, thanh một hàng ở 760, 1.100 và 1.440 px; thanh không che dòng đầu của Chương.
- [ ] Nội dung lưu vẫn đạt `content-schema.json`.
- [ ] Ảnh chụp Sáng và Tối (mã chủ đề `sys`, `dark`); năm chủ đề kiểm bằng màu tính ra, không cần ảnh; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** gõ Telex rồi bấm Đậm giữa chừng trên Windows.

## Không làm

Mở rộng lược đồ lưu; thanh nổi khi bôi chữ; bộ định dạng vai trò; sửa thanh tìm và thay ([P-B74](P-B74-tim-va-thay-trong-chuong.md)).

## Bàn giao
