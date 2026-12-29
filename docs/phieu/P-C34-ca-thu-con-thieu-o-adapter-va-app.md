# P-C34 · Bổ sung ca thử còn thiếu ở adapter và app

- **Tạo lúc** 2026-12-29 09:50 (UTC+07:00)
- **Ảnh hưởng đến** bộ thử của adapter và app; không đổi hành vi app.
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-C33](P-C33-ca-thu-con-thieu-sau-khi-gop.md) theo mô phỏng [#1121](https://github.com/nguyenvanhoang0/Lilikan/pull/1121), báo cáo đó đã xét các dòng dưới đây. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 10: hàng 2 đã có trên `main`, bỏ.

- **Làn** C · **Bước** Đợt 3 (dọn bộ thử) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #1121 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp #1042); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C34`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/idea.rs` | dòng 1–83 | 1–83 | 180 |
| 2 | `src-tauri/src/tests/wiki.rs` | dòng 1–80 | 1–80 | 219 |
| 3 | `app/tests/overlay.spec.js` | dòng 1–60 | 1–60 | 235 |

## Mục tiêu

Mỗi dòng dưới đây là một chỗ mà mã đang đúng nhưng không bộ thử nào giữ. Xong phiếu thì sửa sai ở chỗ nào, CI đỏ ở chỗ đó.

## Bảng ca

| # | Tệp | Ca cần thêm |
|---|---|---|
| 1 | `src-tauri/src/tests/idea.rs` | P-B41: `idea_list` với `tag_id` và con trỏ, `limit` 1 |
| 3 | `app/tests/editor.spec.js` | P-B74: Thay tất cả, gõ thêm, hoàn tác hai lần |
| 4 | `app/tests/overlay.spec.js` | P-B94: đóng `ImageViewer` khi ảnh lớn chưa tải xong |
| 5 | tệp thử giao diện của P-C26 | P-C26: `readOnly()` đổi theo kho đang mở |

## Phạm vi sửa

`src-tauri/src/tests/`, `app/tests/` và tệp `*.test.js` cạnh mã của ca 5. Không sửa mã chạy thật.

## Hợp đồng

- Với mỗi ca, sửa sai tạm đúng chỗ nó canh rồi chạy cho thấy đỏ; ghi một dòng ở thân PR, không commit bản sửa sai.
- Ca nào `main` đã có thì ghi «đã có ở …», không thêm bản thứ hai.
- Thấy mã sai thật: dừng dòng đó, ghi cách tái hiện vào Câu hỏi cho TL.

## Miền hỗ trợ

- Trong miền: bốn ca ở bảng.
- **Ngoài miền:** lõi ([P-C33](P-C33-ca-thu-con-thieu-sau-khi-gop.md)).

## Tiến độ

- [x] Adapter
- [x] App
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi ca có bộ thử hoặc lý do; có bằng chứng đỏ khi mã sai.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1222 đã duyệt Đạt.

## Không làm

Đổi hành vi; sửa kỳ vọng sẵn có.

## Bàn giao

**Trạng thái:** đủ bốn ca, chờ duyệt. Chỉ thêm bộ thử, không sửa mã chạy thật. Đã đọc 12/12 mục `bat-dau`, 3/3 mục của phiếu, báo cáo mô phỏng #1121.

**Đã làm**

| Ca | Bộ thử | Sửa sai tạm làm đỏ |
|---|---|---|
| 1 | `src-tauri/src/tests/idea.rs`, `list_pages_one_tagged_idea_at_a_time` | bỏ lọc `tag_id`; bỏ con trỏ |
| 3 | `editor.spec.js`, «typing after Replace all takes two undos…» | bỏ lượt khép nhóm hoàn tác sau khi thay |
| 4 | `overlay.spec.js`, ba ca «image viewer» | giữ ảnh khi đã đóng; chờ ảnh tải xong mới đóng; luôn kéo focus về nơi mở |
| 5 | `ideas-live.spec.js`, hai ca «capture follows a switch…» | `readOnly()` luôn sai; chỉ lật một chiều |

- **Ca 3:** `main` đã có «typing right after a replaced match…», nhưng ca đó vẫn xanh khi bỏ lượt khép nhóm. Lượt thay ghi từ cuối lên, nên lịch sử chỉ coi chữ gõ sát chỗ khớp **đầu** là liền với lượt thay; ca cũ gõ ở chỗ khớp cuối. Vì vậy thêm ca mới, giữ nguyên ca cũ.
- **Ca 5:** `readOnly()` nằm ở `App.svelte` nên không có tệp `*.test.js` cạnh mã. Ca đi đường thật: Cài đặt › Dữ liệu › Phục hồi › «Mở kho mới», rồi xem nút «Ghi ý». Bộ lệnh mẫu trả cùng một quyền cho mọi kho, nên ca sửa câu trả lời của `vaultOpen` bằng `page.route`, theo cách sẵn có ở `editor.spec.js`.

**Đọc ngoài mục lục** (để biết ca phải canh chỗ nào): `m01_idea/ideas.rs` (`read_page`), `find-replace.ts` (`replace`), `ImageViewer.svelte`, `modal.ts`, `App.svelte` (`openVault`), `VaultIdeas.svelte`.

**Kiểm:** `fmt`, `clippy`, các bộ kiểm Python, `pnpm` check, lint, format:check, `node --test` 563 ca đều đạt. `cargo test`: chỉ đỏ ba ca `p_c13_round_*` về tệp chỉ đọc vì phiên chạy bằng root; chạy lại bằng người dùng thường thì đạt. Playwright: chỉ chạy ba tệp đã sửa, 189/189, bằng Chromium có sẵn của máy; các tệp khác để CI.

**Chạm:** #484 cũng sửa `src-tauri/src/tests/idea.rs`; bên gộp sau lấy `main`.

**Còn mở:** CI trên PR.

**Câu hỏi cho TL:** Có bỏ ca «typing right after a replaced match…» ở `editor.spec.js` không? Nó không giữ được lượt khép nhóm. Phiếu cấm sửa kỳ vọng sẵn có nên để nguyên.

**Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1222 đã gộp vào `main` qua PR ghép #1263.
