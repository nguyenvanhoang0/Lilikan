# P-B75 · Thanh định dạng và chèn ký hiệu

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** `StudioPage.svelte`, `app/src/lib/editor/`; [P-B74](P-B74-tim-va-thay-trong-chuong.md) (cùng đầu trang, đã gộp 22/12 #572).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 22/12 (TL) theo mô phỏng #574, chủ dự án đồng ý 20:03: menu «Kiểu đoạn», «Chèn» theo A0, cách thử ⋯, focus, Telex, vùng viết bị khóa giữa phiên, nút «Tìm».

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #574 đã duyệt 22/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — (trình soạn P-B04, P-B25 đã gộp); **Mở khóa** phiếu mở rộng lược đồ định dạng (issue #383)

## Mục lục đọc

**12 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B75`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 343–344 | 343–344 | 87 |
| 2 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 39–39 | 39–39 | 111 |
| 3 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 310–320 | 310–320 | 21 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 340–341 | 340–341 | 9 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1897–1906 | 1897–1906 | 163 |
| 6 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3850–3876 | 3850–3876 | 743 |
| 7 | `app/src/lib/editor/create-editor.ts` | dòng 45–63 | 45–63 | 105 |
| 8 | `app/src/lib/editor/create-editor.ts` | dòng 250–321 | 250–321 | 229 |
| 9 | `app/src/lib/editor/DocEditor.svelte` | toàn tệp | 1–149 | 468 |
| 10 | `app/src/app/StudioPage.svelte` | dòng 389–434 | 389–434 | 233 |
| 11 | `app/src/app/StudioPage.svelte` | dòng 762–870 | 762–870 | 254 |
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

- [x] Ca đỏ theo Nghiệm thu
- [x] Thanh và trạng thái nút
- [x] Kiểu đoạn, dấu phân cảnh, ký hiệu, nút Tìm
- [x] Cửa sổ hẹp, bàn phím, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; lưu, mở lại thì định dạng còn nguyên.
- [x] Mỗi nút cho cùng kết quả với phím tắt đã có (Ctrl+B, Ctrl+I, Ctrl+Z, Ctrl+Y). Ctrl+Y phải làm lại được; chưa gắn thì gắn.
- [x] Đổi đoạn thành Tiêu đề 1 rồi về Đoạn thường: ID đoạn không đổi. Bôi qua hai đoạn rồi đổi kiểu: cả hai ID không đổi.
- [x] Bôi ba đoạn rồi bấm Đậm: cả ba đậm, một lần Ctrl+Z trả lại.
- [x] Gõ rồi chèn ✦ ngay: một Ctrl+Z chỉ bỏ ✦, chữ vừa gõ còn nguyên.
- [x] Đang chọn dấu phân cảnh rồi chèn ✦: dấu phân cảnh còn, ✦ ở đoạn kế bên.
- [x] Dời con trỏ từ chữ đậm sang chữ thường: nút Đậm đổi trạng thái.
- [x] Khóa vùng viết giữa phiên: bấm Đậm không đổi gì; mở khóa thì dùng lại được.
- [x] Bấm nút Tìm: thanh tìm của P-B74 mở như Ctrl+F.
- [x] Chỗ chứa 360 px: thanh một hàng, nút cuối ở trong ⋯ và dùng được bằng bàn phím.
- [x] Đo hình học: nút ≥ 40 px, thanh một hàng ở 760, 1.100 và 1.440 px; thanh không che dòng đầu của Chương.
- [x] Nội dung lưu vẫn đạt `content-schema.json`.
- [x] Ảnh chụp Sáng và Tối (mã chủ đề `sys`, `dark`); năm chủ đề kiểm bằng màu tính ra, không cần ảnh; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #609, duyệt vòng 2 Đạt, CI xanh trừ job Tauri Windows đỏ `b17`, rồi `b33` khi chạy lại, theo quy tắc tạm `duyet-pr.md` §1, gộp `b206927` 24/12)
- [ ] **Người kiểm:** gõ Telex rồi bấm Đậm giữa chừng trên Windows.

## Không làm

Mở rộng lược đồ lưu; thanh nổi khi bôi chữ; bộ định dạng vai trò; sửa thanh tìm và thay ([P-B74](P-B74-tim-va-thay-trong-chuong.md)).

## Bàn giao

- **Đã đọc** 12/12 và #574. Đọc thêm `extensions.ts`, `FindBar.svelte`, `activity-marks.ts`, `Floating.svelte`, `MenuList.svelte`: giữ ID đoạn, xếp hai thanh dính, dấu thao tác, dùng lại lớp nổi.
- **Đã xong:** `format.ts` (lệnh, trạng thái, chờ IME), `FormatBar.svelte`, `FormatMenu.svelte`, `format-items.ts`; `StudioPage` đặt thanh trên thanh tìm, hai thanh dính chung dưới dải khung cửa sổ; con trỏ và chỗ khớp được cuộn ra dưới thanh. Lệnh kiểu đoạn trong `extensions.ts` nay giữ ID khi bôi nhiều đoạn, kể cả phím Ctrl+Alt+2 và Ctrl+Alt+3.
- **Kiểm:** 38 ca P-B75 ở `editor.spec.js`, gồm 12 ca của vòng 1 (dưới). Với 26 ca đầu, trên mã cũ, 20 trong 21 ca đầu đỏ; ca Doc chỉ đọc là hồi quy, năm ca màu theo chủ đề thêm sau. Chỉ trả `extensions.ts` về bản cũ thì ca giữ ID đỏ. Ctrl+Y đã gắn sẵn. Ảnh ở `app/screenshots/P-B75/`.
- **Chờ Người kiểm:** gõ Telex rồi bấm Đậm trên Windows. Ca tự động phát sự kiện chuột bằng mã để giữ lượt ghép, chưa thay được bộ gõ thật.

**Chỗ lệch bản sao** (A0, canvas `1797939879-0320`)

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Nút, ô ký hiệu | 32–34 px | 40 px | Hợp đồng |
| Ký hiệu | 8 ô, «gõ :sao:» | 10 ô, 5 cột, bỏ gợi ý gõ tắt | Hợp đồng; gõ tắt ngoài miền |
| Kiểu đoạn | 7 mục, gợi ý «vào mục lục» | 3 mục, không gợi ý | Lược đồ; ứng dụng chưa có Mục lục |
| Chèn | thêm Liên kết, Bảng, Ảnh | Dấu phân cảnh, Ký hiệu | Chưa lưu được |
| Mục «Dấu phân cảnh» | dòng phụ «Điều hướng được trong Mục lục», ✦ trên ô nền màu | chỉ tên mục và ✦, không dòng phụ, không ô nền | Ứng dụng chưa có Mục lục; ô nền chưa dựng, để ở nợ hình |
| «Thêm» | luôn hiện | ⋯ chỉ hiện khi thiếu chỗ | Hợp đồng |
| Hoàn tác, Làm lại khi hẹp | ẩn | dồn vào ⋯ sau các nút cuối | Hợp đồng |

**Câu hỏi cho TL:** không còn. Quyết định TL 23/12 đã trả lời hai câu; mã làm theo cả hai.

**Sửa vòng 1**

- Đang bôi chữ mà chèn Dấu phân cảnh: dấu nằm sau đoạn chứa cuối vùng chọn, chữ đã bôi còn nguyên, một Ctrl+Z bỏ đúng dấu. Sửa ở lệnh trong `extensions.ts`, nên mọi chỗ gọi lệnh đều đúng. Đoạn đó ở cuối Chương thì thêm một đoạn rỗng để gõ tiếp. Con trỏ không bôi chữ thì như cũ.
- Menu mở bằng chuột đóng khi bộ gõ bắt đầu ghép hoặc đang ghép; menu đang giữ focus thì không đóng.
- 12 ca mới, `playwright test -g "P-B75"`: 10 ca đỏ trên mã trước khi sửa (8 ca vùng chọn, 2 ca bộ gõ), 2 ca hồi quy (con trỏ không bôi chữ, phím bộ gõ trong menu mở bằng phím). Ca Doc chỉ đọc đổi chuỗi thay vì `main` đã đổi bộ lệnh mẫu.

- **Ca «partly bold» đỏ trên CI:** do ca thử. Home về đầu tài liệu trong 200 ms sau khi có focus thì ProseMirror trả con trỏ về chỗ cũ (`DOMObserver.flush`): đo 191 ms thì kẹt ở 9, từ 207 ms thì đúng; ép mốc focus thì đỏ 6/6. Ca giữ phím Home, chờ qua khoảng đó.
- **Bước kế:** duyệt vòng 2. Đã lấy `main` ngày 24/12 (có #607, #608); số dòng A0 ở Mục lục đọc theo #708, mã không đổi.
- **Tiêu hao:** 4 phiên; không đọc được % hạn mức.
