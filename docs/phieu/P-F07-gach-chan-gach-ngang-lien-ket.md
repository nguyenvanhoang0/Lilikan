# P-F07 · Soạn thảo có gạch chân, gạch ngang, liên kết và xóa định dạng

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, dán, xuất Markdown.
- **Bản sửa của** Không có. TL viết 29/12 từ issue [#383](https://github.com/nguyenvanhoang0/Lilikan/issues/383) và HD-39 của [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md). ED-02, ED-03 xếp P0. Phần danh sách, trích dẫn ở phiếu sau vì đổi luật ID đoạn. TL sửa 30/12 theo mô phỏng [#1396](https://github.com/nguyenvanhoang0/Lilikan/pull/1396). TL chốt 30/12 theo mô phỏng vòng 2 [#1406](https://github.com/nguyenvanhoang0/Lilikan/pull/1406). TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md). TL sửa 31/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0530.md).

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Mô phỏng** #1406 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) đã gộp #1294); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 4.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F07`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/extensions.ts` | dòng 1–130 | 1–130 | 597 |
| 2 | `app/src/lib/editor/FormatBar.svelte` | dòng 1–107 | 1–107 | 549 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 25–190 | 25–190 | 657 |
| 4 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 24–45 | 24–45 | 699 |
| 5 | `docs/phieu/P-B25-editor-go-dinh-dang-dan-hoan-tac.md` | dòng 25–70 | 25–70 | 712 |
| 6 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 27–28 | 27–28 | 215 |
| 7 | `app/src/lib/editor/format-items.ts` | dòng 1–60 | 1–60 | 281 |
| 8 | `app/tests/editor.spec.js` | dòng 1215–1258 | 1215–1258 | 155 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 212–246 | 212–246 | 141 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/word/body.rs` | dòng 1–120 | 1–120 | 406 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/markdown.rs` | dòng 1–120 | 1–120 | 427 |

## Mục tiêu

Bôi «gió chướng», Ctrl+U: gạch chân, lưu, mở lại còn nguyên. Dán một đoạn Word có gạch ngang và liên kết: giữ cả hai. Xuất Markdown rồi mở ở chỗ khác vẫn đọc được.

## Bất biến

1. Doc cũ mở ra không đổi byte nội dung; không tạo revision chỉ vì bản app mới.
2. Chữ, ID đoạn, neo, số đếm không đổi khi chỉ thêm hay bỏ dấu.
3. Liên kết chỉ nhận `http`, `https`, `mailto`; không tự mở khi đang sửa, không tải gì.
4. **Nội dung có dấu hay khối mà bản app này không biết:** mở **chỉ đọc**, kèm câu «Chương này được viết bằng bản Lilikan mới hơn», không dựng trang trống, không lưu. Nay trình soạn bỏ cả bài rồi mở trang trống, gõ vài chữ là lượt tự lưu ghi đè. Bản app trước phiếu này không được hỗ trợ: app chưa phát hành.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | «Xóa định dạng» | bỏ mọi dấu ở vùng chọn, giữ kiểu đoạn |
| 3 | Dấu lồng nhau, qua chỗ xuống dòng, sát dấu câu | lưu, đọc lại, xuất đúng |
| 4 | Liên kết: thêm, sửa, gỡ, mở bằng Ctrl+bấm | mở ở trình duyệt mặc định |
| 5 | Dán `javascript:`, `file:` | giữ chữ, bỏ liên kết |
| 6 | Tìm, thay qua chữ có dấu; so hai phiên bản | như chữ có Đậm hôm nay |
| 7 | Xuất Markdown | gạch ngang `~~`, liên kết `[chữ](đích)`; gạch chân dùng `<u>`, ghi ở phiếu |
| 8 | Ctrl+K | mở hộp Liên kết; Wiki dùng Ctrl+Shift+K, đúng như `shortcuts.ts` |
| 9 | Mở Doc có một dấu lạ và một khối lạ | theo Bất biến 4; xuất, sao chép vẫn ra đủ chữ |
| 10 | Gõ `lilikan.vn` rồi cách; dán một địa chỉ | vẫn là chữ thường |
| 11 | Bấm thường vào liên kết; Ctrl+Shift+S | đặt con trỏ, không mở; không ra Gạch ngang |

## Phạm vi sửa

`app/src/lib/editor/` (gồm `content-schema.json`), `app/src/lib/i18n/vi.json`, `app/tests/`; `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs`, `n3_editor/` nếu có chỗ kiểm dấu, và bộ thử; `docs/phat-trien/sqlite/json/noi_dung.schema.json` (chỉ mô tả, phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Thêm `app/package.json`, `app/pnpm-lock.yaml`, `Cargo.toml`, `Cargo.lock`, `src-tauri/` (chỉ plugin mở liên kết và quyền của nó).

## Hợp đồng

- Ba gói `@tiptap/extension-underline`, `-strike`, `-link` cùng phiên bản với các gói Tiptap đang dùng.
- **Mở liên kết:** `tauri-plugin-opener` và gói `@tauri-apps/plugin-opener` cùng bản, quyền chỉ cho `http`, `https`, `mailto`; kiểm cả ở giao diện lẫn quyền của Tauri.
- **Dấu liên kết chỉ lưu `href`.** `target`, `rel` chỉ thêm lúc vẽ; `content-schema.json` từ chối trường khác (gói liên kết mặc định ghi cả `target`, `rel`, `class` vào bản văn). Ca đọc lại JSON sau khi lưu và sau khi dán.
- **Markdown:** thứ tự bọc từ ngoài vào: liên kết, gạch chân, gạch ngang, đậm, nghiêng; thoát ký tự trong nhãn và địa chỉ; địa chỉ lạ thì bỏ liên kết, giữ chữ.
- **Menu «Thêm»** là nút mới, luôn hiện, khác nút tràn ⋯ và khác «Chèn». Trên thanh định dạng có: Gạch chân, Gạch ngang, Liên kết…, Xóa định dạng. Mục danh sách, trích dẫn chưa lưu được thì không vẽ.
- Thêm thư viện thì chạy `python3 tools/gen_licenses.py` rồi commit tệp sinh (P-C39).
- Gói liên kết: tắt `autolink`, `linkOnPaste`, `openOnClick`; hàm kiểm địa chỉ của app chỉ nhận ba kiểu (gói cho qua cả `ftp`, `tel`, `sms`). Bỏ phím mặc định của gói gạch ngang, vì bảng phím chưa có.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** danh sách, trích dẫn; ghim lệnh lên thanh.

## Phần 2 · Nhập Word, Markdown giữ đủ ba dấu

[P-G34](P-G34-doc-tep-word-va-tach-chuong.md) đã gộp trước nên bộ đọc tệp đang bỏ gạch chân, gạch ngang, liên kết và kể là mất.

| # | Tình huống | Được |
|---|---|---|
| N1 | Tệp Word có gạch chân, gạch ngang, liên kết `https` | giữ đủ ba dấu, không kể là mất |
| N2 | Liên kết trỏ `file:`, `ftp:`, dấu trang trong tệp | giữ chữ, bỏ liên kết, kể ra |
| N3 | Xuất Markdown rồi nhập lại | ba dấu còn nguyên; nay `<u>`, `~~`, `[chữ](đích)` hiện thành chữ thường |

- Phạm vi thêm: `crates/lilikan-core/src/foundation/n1_vault/manuscript/` và bộ thử. Dùng cùng hàm kiểm địa chỉ của lõi.

## Tiến độ

- [x] Kế hoạch (bỏ, theo lam-tu-dong.md mục 4: viết mã ngay)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [x] Mọi ca của Bảng ca; bộ thử dán của P-B25 đạt, riêng ca giữ chữ dán từ Word được đổi kỳ vọng để giữ liên kết, gạch chân, gạch ngang. Ca của P-B75 về số nút và bước mũi tên trên thanh định dạng cũng đổi theo nút «Thêm».
- [ ] **Người kiểm:** dán từ Word trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1586 đã duyệt Đạt.

## Không làm

Đổi ID đoạn.

## Bàn giao

- **Đã đọc:** 11/11. Đọc thêm `DocPane.svelte` và `versions/compare.ts` (chỗ dựng cây từ nội dung), `Dialog.svelte`, `modal.ts` (focus).
- **Đã xong:** Bảng ca 1 đến 11, N1 đến N3. Hai ảnh ở `app/tests/screenshots/P-F07/`.
- **Kiểm:** `editor-marks.spec.js`: 18 ca đỏ trên mã cũ; ca 10 và Bất biến 1 là hồi quy, xanh trên mã cũ. Lõi: `export/tests/marks.rs`, `manuscript/tests/marks.rs`.
- **Bản mở liên kết:** `~2.5.5` ở cả hai phía. Từ 2.6 plugin đòi Tauri 2.12 và Rust 1.90, repo ghim 2.11 và 1.88. Đã tắt đoạn mã của plugin tự mở mọi `target="_blank"` khi bấm thường.
- **Bất biến 4:** khóa nằm trong trình soạn (`foreign-content.ts`), không nơi dùng nào mở sửa lại được; `getContent` trả nguyên bản gốc.
- **Ngoài Phạm vi sửa:** `DocPane.svelte` (Bất biến 4), `features/versions/` (ca 6 đòi So sánh hiện dấu), `n1_vault/link_address.rs` (hàm địa chỉ dùng chung), `licenses.json` (tệp sinh).
- **Đổi byte khi xuất:** `~~` tác giả gõ tay nay ra `\~\~`. Bài chỉ có đậm, nghiêng không đổi.
- **Còn mở:** Bảng lệnh chưa nối Gạch ngang, Liên kết, Xóa định dạng (`studio-commands.ts` ngoài phạm vi). Chưa bấm mở liên kết trên Windows thật. Phần hình ở [nợ hình](../phat-trien/no-hinh/P-F07.md).
- **Tiêu hao:** 1 phiên; không đo được số chính xác.

**Chỗ lệch bản sao**

| Khối | Bản sao A0 | Mã | Vì sao |
|---|---|---|---|
| Menu «Thêm» | hai cột, bốn nhóm, nút ghim | một nhóm «Định dạng», bốn mục | phiếu giới hạn; ghim ngoài miền |
| Hộp Liên kết | không có mẫu | `Dialog` dùng chung: Địa chỉ, Chữ hiện ra, Gỡ, Hủy, Lưu | chọn cách hẹp nhất |

**Câu hỏi cho TL**

1. Bài viết của mục Wiki cũng dùng trình soạn này, nên nội dung lạ ở đó cũng hiện câu «Chương này được viết bằng bản Lilikan mới hơn». Có cần câu riêng không? Đang giữ một câu.
2. Gõ `lilikan.vn` vào hộp thì báo chưa dùng được, không tự thêm `https://`. Có muốn tự thêm không?

**Đóng phiếu (TL, 31/12):** PR #1586 đã gộp vào `main` qua PR ghép #1612. Mục Nên sửa còn lại nằm ở P-F88.
