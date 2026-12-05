# P-B04 · Editor Tiptap gõ tiếng Việt ổn định, xuất nội dung có cấu trúc

- **Làn** B · **Bước** 3 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B01](P-B01-dung-vo-tauri-svelte.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

`app/src/lib/editor/`: Tiptap 3, đoạn, tiêu đề, đậm, nghiêng, dấu phân cảnh; nội dung theo `noi_dung.schema.json`; undo/redo.

## Đọc

- [03 · Yêu cầu soạn thảo](../hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md) §2 dòng ED-01, ED-02, ED-03; §4 ca KT-ED-01 và KT-ED-07
- [04 · Đa ngôn ngữ](../hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) §2 dòng Việt · vi-VN, §3 dòng NN-03, §5 ca KT-NN-04
- `docs/phat-trien/sqlite/json/noi_dung.schema.json`
- [A14 · Bộ định dạng vai trò](../thiet-ke/van-ban/A14-Bo-dinh-dang-vai-tro.md), [T1 · Bộ công cụ](../thiet-ke/van-ban/T1-Bo-cong-cu.md)

## Phạm vi sửa

`app/src/lib/editor/`

## Hợp đồng

Không đổi.

## Dữ liệu

Chương mẫu 20.000 từ để thử.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Tiptap 3 với các nút theo `noi_dung.schema.json`
- [x] Đậm, nghiêng, tiêu đề, dấu phân cảnh, undo/redo
- [x] Xuất và nạp lại nội dung qua schema
- [x] Thử chương dài

## Nghiệm thu

- [x] Bộ thử tự động: chuỗi sự kiện composition (bắt đầu, cập nhật, chốt) không mất, không nhân đôi ký tự
- [ ] **Người kiểm:** gõ Telex, VNI qua Unikey và IME Windows không mất, không nhân đôi ký tự (chờ người kiểm)
- [x] Bộ thử nạp chương 20.000 từ và đo thời gian một giao dịch gõ, ghi số vào Bàn giao
- [ ] **Người kiểm:** chương 20.000 từ gõ không giật (chờ người kiểm)
- [x] Nội dung xuất qua schema JSON đạt
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không lưu thật (P-B05).

## Bàn giao

- **Người làm** claude (nguyenvanhoang0), nhánh `lam/P-B04-editor-tiptap`.
- **Commit** (sau rebase lên `main` f676342) `3f90969` nhận phiếu; `92299ee` editor, schema nút, bộ thử, thư viện; `0c4e015`, `5c6abfd` Bàn giao và CI vòng đầu; `ce30c4c` sửa sau duyệt vòng 1, `fe6d94a`, `4cee180` Bàn giao vòng 1; `3382566` sửa sau duyệt vòng 2; commit cuối nhánh điền mục này.
- **Đã làm**
  - `app/src/lib/editor/extensions.ts`: Tiptap 3.35.1 dựng từ extension riêng lẻ (Document, Paragraph, Text, Heading cấp 2–3, Bold, Italic, xuống dòng chủ ý `hardBreak`, dấu phân cảnh `sceneBreak`, ID khối, UndoRedo), không dùng StarterKit để cây chỉ có nút đã khai.
  - `app/src/lib/editor/create-editor.ts`: `createDocEditor()` trả lệnh đậm, nghiêng, tiêu đề, đoạn, dấu phân cảnh, hoàn tác, làm lại, `getContent()`, `setContent()` (nạp lại không vào lịch sử hoàn tác). Tắt input rule và paste rule để `*…*`, `**…**`, `---`, `## ` tác giả gõ giữ nguyên chữ (A14, “Không đổi bản văn”). Vùng viết có `role="textbox"`, `aria-label` và `lang` do nơi gọi truyền.
  - `app/src/lib/editor/DocEditor.svelte`: vỏ Svelte, dấu phân cảnh hiện “✦ ✦ ✦” bằng CSS như T1; chỉ dùng biến token (P-B02).
  - `app/src/lib/editor/content-schema.json`: schema nút chi tiết của editor, hẹp hơn khung `noi_dung.schema.json`.
  - Không lưu thật, không dựng thanh công cụ (xem câu hỏi 6).
- **Kiểm đã chạy** (cục bộ, Linux)
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` đạt; `kiem_tra.py` Đạt 1858 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 97 · Lỗi 0; `check_generated_ts.py` khớp.
  - `pnpm run check`, `lint`, `format:check`, `build` đạt.
  - `pnpm test` (Playwright, Chromium) 12/12 đạt, gồm 6 bộ thử mới ở `app/tests/editor.spec.js`:
    - composition qua CDP `Input.imeSetComposition` rồi chốt bằng `Input.insertText`: Telex qua IME Việt (`tiếng Việt`), Nhật (`漢字`), Hàn (`한글`), Trung (`风`); kết quả đúng một lần, hoàn tác về rỗng, làm lại trả đúng chữ;
    - composition bị hủy giữa chừng không để lại chữ;
    - kiểu Unikey (xóa lùi rồi gửi chữ có dấu) cho `tiếng đường`;
    - đậm, nghiêng, tiêu đề, dấu phân cảnh, ký hiệu tác giả giữ nguyên, Ctrl+Z và Ctrl+Shift+Z;
    - xuất đạt cả `content-schema.json` và `noi_dung.schema.json`, nạp lại cho cùng cây, giữ dấu tổ hợp, khoảng trắng không ngắt, ZWJ;
    - chương mẫu sinh trong bộ thử (số của vòng đầu sai, xem B04-4 bên dưới).
  - Số đo chương dài của vòng đầu bị thay bằng số đo ở mục Sửa sau duyệt vòng 1.
- **CI** PR nguyenvanhoang0/Lilikan#28, commit `418cb04`: 5/5 check đạt (Lõi Rust và Giao diện trên ubuntu-latest, windows-latest; Hợp đồng dữ liệu và giao tiếp). CI không chạy `pnpm test`.
- **Câu hỏi cho chủ dự án**
  1. `noi_dung.schema.json` ghi schema nút chi tiết “công bố cùng editor”. Phạm vi phiếu chỉ có `app/src/lib/editor/`, nên schema đặt ở `app/src/lib/editor/content-schema.json`. Có chuyển sang `docs/phat-trien/sqlite/json/` bằng phiếu TL không?
  2. Tên nút: dấu phân cảnh lưu là `sceneBreak` (đặt theo cách Tiptap đặt tên `horizontalRule`, `hardBreak`); tiêu đề chỉ cấp 2 và 3 vì tên chương nằm ở dữ liệu Chương. Cần chốt hai tên và cấp này trước khi dữ liệu thật được ghi (P-B05).
  3. Ví dụ trong `noi_dung.schema.json` có `attrs.id` ở đoạn. Editor chưa sinh id đoạn vì phiếu không nêu. Neo theo đoạn (A14 “neo theo đoạn”, NN-07, ghi chú chương) có cần id ngay từ bản đầu không?
  4. Danh mục không có tham số độ sâu hoàn tác; đang dùng mặc định Tiptap (100 bước, gom thao tác trong 500 ms).
  5. ED-01 yêu cầu chốt hành vi Backspace cạnh dấu phân cảnh. (Đính chính: vòng đầu ghi sai; mã vòng đầu xóa dấu ngay ở lần Backspace đầu.) Xuống dòng chủ ý trong đoạn (ED-02, `hardBreak`) chưa có vì phiếu không nêu.
  6. Editor không giữ chữ giao diện: không có thanh công cụ, `aria-label` do nơi gọi truyền đã dịch. Thanh công cụ dựng ở P-B05 hoặc P-B06 bằng `t()` (P-B02, chưa gộp). Phím tắt là mặc định Tiptap: Ctrl+B, Ctrl+I, Ctrl+Z, Ctrl+Shift+Z/Ctrl+Y, Ctrl+Alt+2/3 cho tiêu đề; chưa có bộ phím theo NN-03.
  7. Sửa ngoài `app/src/lib/editor/`: `app/package.json`, `app/pnpm-lock.yaml` (thư viện Tiptap; `ajv` chỉ cho bộ thử) và `app/tests/editor.spec.js` (Playwright chỉ chạy trong `app/tests/`).
  8. CI chưa chạy `pnpm test`; bộ thử editor chỉ chạy cục bộ. Composition qua CDP đi đúng đường IME của Chromium nhưng không thay được Unikey và IME thật trên WebView2 (hai ca Người kiểm).
- **Sửa sau duyệt vòng 1** (duyệt commit `aec6f21`; quyết định 05/12 ở 17 §5.2). Commit `a5a9a00`.
  - **Bất biến** (phien-code.md §6)
    - B04-1: I1 nạp, `setContent` và xuất giữ nguyên `attrs.id` có sẵn; I2 mọi đoạn và tiêu đề khi xuất có ID, không trùng trong Doc (cả khi dán lại phần chép từ chính Doc); I3 sửa chữ hoặc tách đoạn không đổi ID của đoạn đang có.
    - B04-2: I1 Shift+Enter tạo `hardBreak` trong cùng đoạn; I2 dán HTML có `<br>` giữ xuống dòng và nghiêng; I3 xuất đạt cả hai schema, nạp lại cho cùng cây.
    - B04-3: I1 dán thuần bản chép của chính editor giữ đoạn trống; I2 dán thuần bỏ định dạng.
    - B04-4: đếm trên văn bản đã ghép của Doc đã nạp, theo khoảng trắng và theo `Intl.Segmenter("vi")`, cả hai ≥ 20.000.
  - **Đỏ trước khi sửa**: bộ thử mới chạy trên mã vòng đầu: `npx playwright test tests/editor.spec.js` 15 hỏng, 5 đạt. B04-1 thiếu `attrs`, ID `[undefined, undefined]`; B04-2 thiếu `hardBreak`, schema báo `additionalProperties attrs`; B04-3 thiếu đoạn trống; B04-4 `Received: 19780` (cần ≥ 20000).
  - **Sửa**
    - B04-1: thuộc tính `id` (đọc/ghi `data-id`) cho `paragraph` và `heading`, `keepOnSplit: false`; plugin `appendTransaction` giữ ID của khối sở hữu nó (theo bản đồ vị trí), cấp UUID cho khối thiếu hoặc trùng, không vào lịch sử hoàn tác. `content-schema.json` bắt buộc `attrs.id`.
    - B04-2: nút `hardBreak` (Shift+Enter, Ctrl+Enter, `<br>`), thêm vào `content-schema.json`.
    - B04-3: chép chữ thuần nối khối bằng `"\n"`; dán chữ thuần tách mỗi dòng thành một đoạn, dòng rỗng thành đoạn rỗng.
    - B04-4: chương thử sinh thêm chữ tới khi cả hai cách đếm ≥ 20.000 + 300.
    - Q3: tham số `sceneBreakBackspace` (`select` mặc định, `delete`) cho Backspace đầu đoạn sau và Delete cuối đoạn trước; đổi được trên editor đang mở. Khi dấu đang được chọn, gõ chữ (cả IME) bỏ vùng chọn và chèn vào đầu đoạn sau, không có thì cuối đoạn trước; dấu giữ nguyên.
    - Q4: `onChange` chỉ gọi khi IME đã chốt (bỏ qua khi `view.composing`, báo lại sau `compositionend`); `setLabel`, `setLang`, `setSceneBreakBackspace` đổi trên editor đang mở; `spellcheck` theo `lang` của Doc.
  - **Xanh sau khi sửa**: `npx playwright test` 26/26 đạt, chạy `--repeat-each 3` 78/78 đạt; hai bộ thử từng chập chờn (ID duy nhất, chương dài) chạy `--repeat-each 10` 20/20 đạt. Nguyên nhân chập chờn là ở bộ thử: Tiptap dời `focus()` sang khung hình sau nên mất phím đầu; phím End chỉ đổi vùng chọn DOM nên lệnh dán đến trước khi PM đọc lại vùng chọn.
  - **Số đo chương dài** (Chromium headless trên container Linux, không phải WebView2 trên Windows): 20.309 từ theo khoảng trắng, 20.526 từ theo `Intl.Segmenter`, 323 khối; dựng editor 39–68 ms; một giao dịch gõ giữa chương, từ keydown tới khi giao dịch áp vào DOM, trung vị 2,0–3,1 ms, lớn nhất 7,3–14,0 ms (36 mẫu mỗi lần, 10 lần chạy).
  - **CI** commit `b68aaa2`: 5/5 check đạt (Lõi Rust và Giao diện trên ubuntu-latest, windows-latest; Hợp đồng dữ liệu và giao tiếp). CI vẫn chưa chạy Playwright (P-C06).
  - **Câu hỏi 1–5 đã có trả lời** (17 §5.2): schema nút là hợp đồng, giữ `sceneBreak` và cấp 2–3; giữ và cấp ID đoạn; `ed.scene_break_backspace`; độ sâu hoàn tác và phím tắt giữ mặc định đến phiếu thanh công cụ. Đọc thiết lập qua `cfg_local_get` thuộc P-B05.
  - **Mục Nên sửa** (mô tả Backspace sai, ghi chú vòng đời cho P-B05, `outline: none` không dùng token) chuyển sang phiếu TL dọn chung theo quyết định chủ dự án; mô tả Backspace đã đính chính ở câu hỏi 5. Playwright trong CI thuộc P-C06.
  - **Câu hỏi mới cho chủ dự án**
    9. ID cấp cho cả tiêu đề, không chỉ đoạn, để neo theo khối đồng nhất. Có đúng ý không?
    10. ID mới dạng UUID chữ thường (`crypto.randomUUID()`), như ID trong hợp đồng giao tiếp. Có cần dạng khác không?
    11. Chép chữ thuần ghi `hardBreak` thành `"\n"`, nên dán thuần biến xuống dòng chủ ý thành đoạn mới. Dán thường (HTML) giữ `hardBreak`.
    12. Gõ khi dấu phân cảnh đang được chọn: chữ vào đầu đoạn sau, không có đoạn sau thì cuối đoạn trước.
    13. Chữ dán có `"\n"` ở cuối tạo thêm một đoạn rỗng cuối. Đang giữ theo nguyên văn.
- **Sửa sau duyệt vòng 2** (duyệt commit `507a4b8`; trả lời vòng 2 của chủ dự án 05/12; quy-uoc-ma.md “Kiểm đầu ra bằng schema”). Commit `3382566`.
  - **Bất biến** (phien-code.md §6), mỗi bất biến một bộ thử ở cuối `app/tests/editor.spec.js`; mọi ca kiểm `getContent()` bằng `content-schema.json` và `noi_dung.schema.json`.
    - `hardBreak`: HB1 định dạng đậm, nghiêng qua chỗ xuống dòng: chữ mang dấu, `hardBreak` không mang, hoàn tác về đúng cây cũ; HB2 dán HTML có đậm, nghiêng bao cả `<br>`: như HB1; HB3 định dạng đang bật giữ qua Shift+Enter; HB4 xuất rồi nạp lại cây có `hardBreak` cạnh chữ định dạng cho cùng cây.
    - Chọn dấu phân cảnh: SB1 gõ khi dấu giữa ba dấu liền nhau đang chọn (chọn bằng chuột) giữ đủ ba dấu, chữ vào đoạn chữ kế tiếp; SB2 như SB1 qua IME, chữ đúng một lần; SB3 dấu ở đầu Doc, cuối Doc, dấu cuối Doc nằm sau dấu khác, Doc chỉ có dấu; SB4 Delete hoặc Backspace khi dấu đang chọn chỉ xóa dấu đó; SB5 một lần hoàn tác trả lại cây trước khi gõ, kể cả khi đã tạo đoạn mới.
  - **Đỏ trước khi sửa**: 11 bộ thử mới trên mã vòng 1: 9 hỏng, 2 đạt (SB4 và SB5 với dấu kề đoạn chữ, đã đúng sẵn). HB1, HB2, HB4 báo `additionalProperties: marks` tại `/content/0/content/1`; HB3 chữ sau xuống dòng mất nghiêng; SB1–SB3 dấu bị thay, `getTextOf` nhận `"Sau"`; ca thành phần Svelte vẫn xóa ngay sau khi bỏ prop.
  - **Sửa**
    - `hardBreak`: plugin `appendTransaction` gỡ dấu khỏi `hardBreak` trong cùng bước hoàn tác, nên mọi đường (lệnh định dạng, dán, hoàn tác) cho cây đạt schema. Shift+Enter, Ctrl+Enter chèn `hardBreak` không thừa hưởng dấu rồi giữ định dạng đang bật cho chữ gõ sau.
    - Dấu phân cảnh đang chọn: chữ vào đầu đoạn chữ ngay sau, không có thì cuối đoạn chữ ngay trước; hai bên không có đoạn chữ thì đầu đoạn chữ kế tiếp, không có nữa thì một đoạn mới ngay sau dấu đang chọn. Áp cho cả gõ trực tiếp và IME.
    - Nên sửa (làm luôn vì rẻ): `DocEditor.svelte` bỏ prop `sceneBreakBackspace` thì về `select`, có ca qua thành phần Svelte; giữ nghiêng sau xuống dòng (HB3).
  - **Xanh sau khi sửa**: Playwright 46/46 đạt, `--repeat-each 3` 138/138, `--repeat-each 2` 92/92. Chương dài: trung vị gõ 1,7–2,7 ms, lớn nhất 8,3–12,7 ms.
  - **CI** commit `3530568`: 5/5 check đạt. CI chưa chạy Playwright (P-C06).
  - **Câu hỏi 11 đã có trả lời**: chấp nhận dán thuần biến cả ranh giới đoạn và `hardBreak` thành đoạn mới (ED-03); Ctrl+V giữ `hardBreak`.
  - **Câu hỏi mới cho chủ dự án**
    14. Câu 12 mở rộng theo vòng 2: khi không có đoạn chữ kề, chữ đi tới đoạn chữ kế tiếp (có thể cách nhiều dấu), chỉ tạo đoạn mới khi phía sau không còn đoạn chữ. Có muốn luôn tạo đoạn mới ngay sau dấu đang chọn thay vì nhảy tới đoạn chữ kế tiếp không?
    15. `hardBreak` trong nội dung nạp vào (`setContent`) có mang dấu là dữ liệu ngoài hợp đồng; `setContent` gỡ ngay (đi qua giao dịch); nội dung truyền lúc dựng editor chỉ được gỡ ở giao dịch đổi Doc đầu tiên.
- **Miền hỗ trợ** Không mã MHT nào áp dụng trực tiếp: phiếu không có IPC và SQLite. Số duy nhất trong cây là cấp tiêu đề 2 hoặc 3, nằm trong MHT-01.
- **Còn mở** Câu hỏi 6–10, 12–15; ảnh chụp vùng viết chưa có vì editor chưa gắn vào màn hình nào và token P-B02 chưa gộp; hai ca Người kiểm.
- **Phiếu kế** P-B05 (đấu luồng viết, lưu thật), khi các phiếu cần có trước xong.
- **Hạn mức đã dùng** Không đo được trong phiên.
