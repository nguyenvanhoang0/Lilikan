# P-F07 · Soạn thảo có gạch chân, gạch ngang, liên kết và xóa định dạng

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, dán, xuất Markdown.
- **Bản sửa của** Không có. TL viết 29/12 từ issue [#383](https://github.com/nguyenvanhoang0/Lilikan/issues/383) và HD-39 của [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md). ED-02, ED-03 xếp P0. Phần danh sách, trích dẫn ở phiếu sau vì đổi luật ID đoạn. TL sửa 30/12 theo mô phỏng [#1396](https://github.com/nguyenvanhoang0/Lilikan/pull/1396). TL chốt 30/12 theo mô phỏng vòng 2 [#1406](https://github.com/nguyenvanhoang0/Lilikan/pull/1406). TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md). TL sửa 31/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0530.md).

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Mô phỏng** #1406 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) đã gộp #1294); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 4.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F07`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/extensions.ts` | dòng 1–130 | 1–130 | 572 |
| 2 | `app/src/lib/editor/FormatBar.svelte` | dòng 1–107 | 1–107 | 549 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 25–190 | 25–190 | 590 |
| 4 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 24–45 | 24–45 | 699 |
| 5 | `docs/phieu/P-B25-editor-go-dinh-dang-dan-hoan-tac.md` | dòng 25–70 | 25–70 | 712 |
| 6 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 27–28 | 27–28 | 215 |
| 7 | `app/src/lib/editor/format-items.ts` | dòng 1–60 | 1–60 | 282 |
| 8 | `app/tests/editor.spec.js` | dòng 1215–1258 | 1215–1258 | 142 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 212–246 | 212–246 | 102 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/word/body.rs` | dòng 1–120 | 1–120 | 420 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/markdown.rs` | dòng 1–120 | 1–120 | 416 |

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

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử dán của P-B25 đạt, riêng ca giữ chữ dán từ Word được đổi kỳ vọng để giữ liên kết, gạch chân, gạch ngang. Ca của P-B75 về số nút và bước mũi tên trên thanh định dạng cũng đổi theo nút «Thêm».
- [ ] **Người kiểm:** dán từ Word trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi ID đoạn.

## Bàn giao

Điền trước khi mở PR.
