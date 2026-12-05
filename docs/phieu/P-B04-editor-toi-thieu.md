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
- **Commit** `4397f39` nhận phiếu; `497aa14` editor, schema nút, bộ thử, thư viện; commit cuối nhánh điền mục này.
- **Đã làm**
  - `app/src/lib/editor/extensions.ts`: Tiptap 3.35.1 dựng từ extension riêng lẻ (Document, Paragraph, Text, Heading cấp 2–3, Bold, Italic, dấu phân cảnh `sceneBreak`, UndoRedo), không dùng StarterKit để cây chỉ có nút đã khai.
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
    - chương mẫu sinh trong bộ thử: 20.063 từ, 314 khối (tiêu đề, dấu phân cảnh, đậm, nghiêng, đoạn tiếng Nhật).
  - **Số đo chương dài** (Chromium headless trên container Linux, không phải WebView2 trên Windows): dựng editor với chương 20.063 từ 32–35 ms; một giao dịch gõ giữa chương, từ keydown tới khi giao dịch áp vào DOM, trung vị 1,5–1,9 ms, lớn nhất 6,7–8,7 ms (36 mẫu, hai lần chạy).
- **CI** PR nguyenvanhoang0/Lilikan#28, commit `418cb04`: 5/5 check đạt (Lõi Rust và Giao diện trên ubuntu-latest, windows-latest; Hợp đồng dữ liệu và giao tiếp). CI không chạy `pnpm test`.
- **Câu hỏi cho chủ dự án**
  1. `noi_dung.schema.json` ghi schema nút chi tiết “công bố cùng editor”. Phạm vi phiếu chỉ có `app/src/lib/editor/`, nên schema đặt ở `app/src/lib/editor/content-schema.json`. Có chuyển sang `docs/phat-trien/sqlite/json/` bằng phiếu TL không?
  2. Tên nút: dấu phân cảnh lưu là `sceneBreak` (đặt theo cách Tiptap đặt tên `horizontalRule`, `hardBreak`); tiêu đề chỉ cấp 2 và 3 vì tên chương nằm ở dữ liệu Chương. Cần chốt hai tên và cấp này trước khi dữ liệu thật được ghi (P-B05).
  3. Ví dụ trong `noi_dung.schema.json` có `attrs.id` ở đoạn. Editor chưa sinh id đoạn vì phiếu không nêu. Neo theo đoạn (A14 “neo theo đoạn”, NN-07, ghi chú chương) có cần id ngay từ bản đầu không?
  4. Danh mục không có tham số độ sâu hoàn tác; đang dùng mặc định Tiptap (100 bước, gom thao tác trong 500 ms).
  5. ED-01 yêu cầu chốt hành vi Backspace cạnh dấu phân cảnh. Đang giữ mặc định ProseMirror: Backspace đầu đoạn ngay sau dấu chọn dấu phân cảnh, lần nữa thì xóa. Xuống dòng chủ ý trong đoạn (ED-02, `hardBreak`) chưa có vì phiếu không nêu.
  6. Editor không giữ chữ giao diện: không có thanh công cụ, `aria-label` do nơi gọi truyền đã dịch. Thanh công cụ dựng ở P-B05 hoặc P-B06 bằng `t()` (P-B02, chưa gộp). Phím tắt là mặc định Tiptap: Ctrl+B, Ctrl+I, Ctrl+Z, Ctrl+Shift+Z/Ctrl+Y, Ctrl+Alt+2/3 cho tiêu đề; chưa có bộ phím theo NN-03.
  7. Sửa ngoài `app/src/lib/editor/`: `app/package.json`, `app/pnpm-lock.yaml` (thư viện Tiptap; `ajv` chỉ cho bộ thử) và `app/tests/editor.spec.js` (Playwright chỉ chạy trong `app/tests/`).
  8. CI chưa chạy `pnpm test`; bộ thử editor chỉ chạy cục bộ. Composition qua CDP đi đúng đường IME của Chromium nhưng không thay được Unikey và IME thật trên WebView2 (hai ca Người kiểm).
- **Miền hỗ trợ** Không mã MHT nào áp dụng trực tiếp: phiếu không có IPC và SQLite. Số duy nhất trong cây là cấp tiêu đề 2 hoặc 3, nằm trong MHT-01.
- **Còn mở** Câu hỏi 1–6; ảnh chụp vùng viết chưa có vì editor chưa gắn vào màn hình nào và token P-B02 chưa gộp; hai ca Người kiểm.
- **Phiếu kế** P-B05 (đấu luồng viết, lưu thật), khi các phiếu cần có trước xong.
- **Hạn mức đã dùng** Không đo được trong phiên.
