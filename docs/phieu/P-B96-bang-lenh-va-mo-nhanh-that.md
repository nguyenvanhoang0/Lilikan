# P-B96 · Bảng lệnh và Mở nhanh chạy thật trong Soạn thảo

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md) (gán phím); màn Wiki khi nối lệnh (tiền tố `@`, `#`).
- **Bản sửa của** Không có. Phiếu nối của [P-B83](P-B83-bang-lenh-va-mo-nhanh.md). Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #819, chủ dự án đồng ý 08:26: danh sách lệnh khớp thanh định dạng và menu của Soạn thảo, bản thảo trong từng Quyển, Viết tiếp khi điểm là bản thảo, chặn In kể cả khi có hộp mở. Sửa 28/12 (TL) theo báo cáo định kì 28/12 06:30, chủ dự án đồng ý 28/12 08:38: hai lệnh đổi tên, kiểu của dòng Viết tiếp, phím trong Cài đặt. Sửa 28/12 (TL) theo mô phỏng #983, chủ dự án đồng ý 28/12 14:00: mã ASCII cho ký hiệu, Chương không số, hai lý do mờ. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539).

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #983 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) (tab, khung, mở Doc); [P-B83](P-B83-bang-lenh-va-mo-nhanh.md) đã gộp #718; **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B96`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 22–160 | 22–160 | 583 |
| 2 | `app/src/lib/features/command-palette/commands.ts` | dòng 1–141 | 1–141 | 583 |
| 3 | `app/src/lib/features/command-palette/palette.ts` | dòng 1–200 | 1–200 | 773 |
| 4 | `app/src/lib/features/command-palette/CommandPaletteSample.svelte` | dòng 25–130 | 25–130 | 376 |
| 5 | `docs/phieu/P-B83-bang-lenh-va-mo-nhanh.md` | dòng 38–54 | 38–54 | 601 |
| 6 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 285–330 | 285–330 | 118 |
| 7 | `app/src/lib/features/command-palette/labels.ts` | dòng 1–60 | 1–60 | 192 |
| 8 | `app/src/lib/editor/format-items.ts` | dòng 5–167 | 5–167 | 448 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 69–105 | 69–105 | 171 |
| 10 | `app/src/lib/shell/registry.ts` | dòng 16–35 | 16–35 | 108 |
| 11 | `app/tests/command-palette.spec.js` | dòng 55–72 | 55–72 | 73 |
| 12 | `app/src/lib/editor/FindBar.svelte` | dòng 70–98 | 70–98 | 149 |

TL thêm mục đọc của khung Soạn thảo khi P-B95 gộp.


## Mục tiêu

Đang viết Chương 12 trong app thật, tác giả bấm Ctrl+P, gõ «11», Enter: Chương 11 mở, chữ vừa gõ ở Chương 12 đã lưu. Bấm Ctrl+Shift+P, gõ «>hai cot», Enter: tab đổi sang Hai cột và con trỏ về đúng chỗ. Bấm Ctrl+P rồi Enter: về chỗ Viết tiếp.

## Phạm vi sửa

`app/src/lib/features/command-palette/` (nguồn thật, bảng nối mã lệnh với việc làm), `app/src/app/` (chỗ gắn khung và hai phím ở Soạn thảo), `app/src/lib/editor/FindBar.svelte` (Tìm và thay chỉ mở khi khung sửa được), `app/tests/`; `app/src/lib/features/settings-general/` chỉ để thêm hai dòng Mở nhanh, Bảng lệnh vào danh sách phím thật, nếu [P-E03](P-E03-cai-dat-giao-dien-that.md) đã gộp. Không đổi Rust, không thêm lệnh Tauri.

## Hợp đồng

- **Chỉ hiện lệnh chạy được.** Một bảng nối `code` của `commands.ts` với hàm; mã chưa có hàm thì không vào danh sách của app thật. Bản mẫu ở `#/p/command-palette` giữ đủ danh mục.
- **Lệnh có ở phiếu này:** Hoàn tác, Làm lại và mọi lệnh định dạng, kiểu đoạn, chèn mà `FormatBar` đang có, **trừ Cắt** (thanh định dạng không có, để sau); Tìm và thay; năm bố cục và Bố cục kế tiếp; Tab mới, Đóng tab, Đổi tên tab; Đặt làm chính, Đổi chỗ; Mở nhanh, Đổi tên, hai lệnh sao chép (Markdown, chữ thuần), Xuất Markdown; mỗi màn ở `app/src/lib/features/*/register.ts` không cần tham số một lệnh «Mở <tên màn>».
- **Sửa `commands.ts` cho khớp nút thật:** thêm `insert.scene_break`; `insert.symbol` tách thành một lệnh cho mỗi ký hiệu của `format-items.ts` (`insert.symbol.<tên>`, tên ASCII lấy từ khóa `symbol_*` như `star`, `ellipsis`; `id` ở `format-items.ts` là chính ký hiệu, không dùng làm mã), để gõ «dau sao» là chạy; `more.find_replace` đổi thành `writes: true`; `document.copy_all` thay bằng `document.copy_markdown`, `document.copy_plain`. Bản mẫu và ca của P-B83 đổi theo.
- **Màn cần tham số:** `needsParams` của `FeatureView` đã có từ P-B94; màn có cờ này không có lệnh «Mở …».
- **Cùng đích, cùng điều kiện với nút.** Lệnh gọi đúng hàm mà nút hay phím đang gọi, kể cả hộp hỏi và cổng kết phiên. Lệnh ghi mờ khi khung có focus không giữ quyền sửa hoặc kho chỉ đọc; lý do ghi đúng từng trường hợp («Khung chỉ xem», «Kho chỉ đọc»; cả hai cùng đúng thì ghi «Kho chỉ đọc»). `PaletteCommand` thêm `writeScope?: "pane" | "vault"`, mặc định `pane`; `document.rename` là `vault`. Tìm và thay là lệnh ghi. Hai lệnh đổi tên không theo khung có focus: `document.rename` đổi tên bản chính nên chỉ xét kho chỉ đọc, chạy được cả khi focus ở khung chỉ xem; `tab.rename` không ghi vào kho nên đổi thành `writes: false`, luôn chạy. Khung Chính là bản thảo thì **không hiện** Xuất Markdown.
- **Mở nhanh** lấy Chương và bản thảo của Truyện chứa bản chính (`lib_chapter_list`; `lib_draft_list` mọi trang, gọi cho phần ngoài Quyển **và** từng Quyển của `lib_story_get`, vì lệnh chỉ trả đúng một chỗ chứa). Chương chưa có Doc thì bỏ; Chương không số, bài không tên ghi nhãn như Thư viện (`ChapterItem.chapter_no` thành `number | null`; tìm theo số bỏ qua Chương không số); bản chính là bản thảo cấp Thư viện thì lấy bản thảo của Thư viện. Đọc lại mỗi lần mở khung, không giữ bản cũ. Đang đọc thì hiện `loading`, gõ trước vẫn giữ chữ.
- **«Viết tiếp»** từ `ed_resume_get` cấp không gian; lấy cả điểm lưu lẫn điểm lùi về khung Chính; không có điểm thì không có dòng này. Điểm có thể là bản thảo hoặc thuộc Truyện khác: thiếu nhãn thì hỏi `lib_doc_place_get`; lệnh này không trả số Chương nên Chương ở Truyện khác chỉ ghi tên. Dòng ghi «Viết tiếp · <nhãn Doc>», bỏ số bản và số đoạn vì lệnh chưa trả. `ResumeItem` ở `palette.ts` đổi thành `{ kind: "resume"; target: ChapterItem | DocItem }`, dòng phụ chỉ ghi «máy này»; bản mẫu đổi theo, không điền số giả; câu `command_palette.done.resume` và ca `command-palette.spec.js` dòng 63, 68 cũng bỏ số bản, số đoạn.
- **Gần đây:** Doc lấy từ `recent` của `ed_resume_get`, còn nguyên sau khi mở lại app; lệnh chỉ nhớ trong lần mở app này. Trộn theo lần dùng, mới nhất trước, tối đa 8; vừa mở app thì chỉ có Doc.
- **Mở Doc** theo Hợp đồng của P-B95: Doc đang mở thì tới khung đó, chưa mở thì vào khung Chính.
- **Tiền tố `@`, `#`** chưa có màn đích: không ghi ở dòng gợi ý (prop tùy chọn, bản mẫu vẫn ghi); gõ thì hiện câu không có kết quả.
- **Hai phím** chỉ chạy trong Soạn thảo, không mở khung khi hộp khác đang mở hay đang ghép chữ. Ctrl+P trong Soạn thảo **luôn** bị chặn hành vi mặc định, kể cả lúc không mở khung, để WebView2 không bật hộp In.
- Lỗi đọc danh sách: hiện `ErrorState` trong khung kèm Thử lại; lệnh vẫn dùng được. Một nguồn lỗi thì các nguồn đã đọc được vẫn hiện.

## Miền hỗ trợ

- Trong miền: Truyện 3.000 Chương; Telex, VNI; cửa sổ từ 840 px.
- Ngoài miền: Truyện khác; tìm trong nội dung (Tìm kiếm); lệnh do tác giả tự đặt.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [x] Nguồn thật, bảng nối lệnh
- [x] Phím, focus, lỗi
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Đóng app, mở lại, Mở nhanh với ô trống: thấy tài liệu đã mở lần trước.
- [x] Ca ở Mục tiêu; Chương 12 có đúng một lượt lưu trước khi mở Chương 11.
- [x] Lưu lỗi khi mở Doc khác từ khung: ở lại, chữ còn nguyên, lỗi hiện như bấm từ Thư viện.
- [x] Ca duyệt bảng nối: mọi mã hiện trong app thật đều có hàm; mọi mã không có hàm đều vắng.
- [x] Bôi chữ, mở khung, chạy In đậm: đúng vùng đã bôi; Hoàn tác một lần là hết.
- [x] Khung chỉ đọc đang có focus: lệnh ghi mờ, có lý do; lệnh bố cục vẫn chạy. (Hiểu theo Quyết định TL 29/12: chỉ Tìm và thay mờ; định dạng mờ khi tab không có khung sửa được.)
- [x] Focus ở khung chỉ đọc: Đổi tên tài liệu vẫn đổi bản chính. Kho chỉ đọc: Đổi tên tài liệu mờ, Đổi tên tab vẫn chạy.
- [x] 3.000 Chương: gõ liên tục không mất ký tự.
- [x] Vừa đổi tên Chương rồi mở Mở nhanh: thấy tên mới.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1139 đã duyệt Đạt.
- [ ] **Người kiểm:** Ctrl+P trong app Windows không mở hộp In.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi phím; hồ sơ và thẻ Wiki; nút Bảng lệnh ở đầu vùng viết.

## Bàn giao

**Trạng thái:** đã sửa theo góp ý vòng 1, chờ duyệt vòng 2, PR #1139. Đã đọc 12/12.

**Sửa vòng 1** (từng mục và ca đỏ ở trả lời trong PR)

- Khung đang hiện mốc cũ mà rời kết quả Tìm kiếm thì đọc lại bản hiện hành (`DocPane`). Mở nhanh chỉ rời kết quả khi chọn đúng Doc của nó, hoặc khi không còn khung nào hiện nó; lưu lỗi thì giữ dòng báo.
- Đổi chỗ, Đặt làm chính chỉ có khi khung ở tab đang xem.
- Enter lúc đang đọc danh sách: đọc xong thì mở dòng đầu; sửa chữ, đóng khung hay có nguồn lỗi thì bỏ.

**Đã có**

- `studio-commands.ts`: bảng nối mã lệnh với `StudioActions`.
- `live.ts`: đọc Chương, bản thảo mọi trang ngoài và trong Quyển, Viết tiếp, Gần đây. Mỗi nguồn lỗi riêng; Doc đã mất thì bỏ, không báo lỗi.
- `StudioPalette.svelte`: khung của app thật, đọc lại mỗi lần mở, chờ tên đang sửa lưu xong rồi mới đọc.
- `writeBlock` cho lý do mờ. Lệnh nào theo khung nào: Quyết định TL 29/12, #1139. `make_main` thành lệnh ghi cấp kho, vì nút của nó mờ khi kho chỉ đọc.

**Điểm nối:** thêm lệnh thì thêm mã vào `WIRES`; lệnh của tab, khung đi qua `StudioTabs.runCommand`. Khi màn Wiki có đích cho `@`, `#`: bỏ `wikiPrefixes={false}` và đưa `profiles`, `tags` vào nguồn.

**Ngoài Phạm vi sửa**

- `studio-tabs/`: `StudioTabs` xuất một hàm `runCommand`, `TabStrip` xuất hàm bắt đầu đổi tên.
- `editor/format-items.ts`: xuất `SYMBOLS`.
- `bridge/sample-commands.ts`: bản mẫu trả `recent`, trước đó luôn rỗng.

**Ca cũ đổi theo phiếu:** `editor.spec.js`, P-B74 ca 12: Ctrl+H ở khung chỉ xem không mở thanh nữa, Ctrl+F vẫn mở.

**Chọn cách hẹp nhất**

- Chương không số xếp sau Chương có số trong kết quả tìm.
- Dòng Viết tiếp và Gần đây có thể cùng một tài liệu: phiếu không nói phải bỏ trùng.
- Hoàn tác, Làm lại vẫn hiện khi không còn gì để làm; chạy thì không đổi gì, như phím.

**Chỗ lệch bản sao** (A24 mục 1): dòng gợi ý bỏ `@`, `#` theo phiếu; dòng Viết tiếp bỏ số bản, số đoạn theo phiếu.

**Nợ hình:** [P-B96](../phat-trien/no-hinh/P-B96.md), ảnh ở `app/tests/screenshots/P-B96/`. **Chưa làm:** ô Người kiểm trên Windows.

**Tiêu hao:** hai phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 29/12):** PR #1139 đã gộp vào `main` qua PR ghép #1201. TL trả lời: không có câu hỏi. Chọn Chương cho khung phụ và lệnh Chương sau làm ở [P-E84](P-E84-mo-chuong-bat-ky-canh-ban-van.md), [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md).
