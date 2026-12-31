# P-E57 · Cài đặt soạn thảo chạy thật: phông, cỡ chữ, độ dài Chương dự kiến

- **Tạo lúc** 2026-12-29 09:50 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, vùng viết, thanh trạng thái.
- **Bản sửa của** Không có. Phần «nối nhóm Soạn thảo» mà [P-E03](P-E03-cai-dat-giao-dien-that.md) để lại, chưa có phiếu nào nhận; TL viết 29/12 khi xét mô phỏng [#1119](https://github.com/nguyenvanhoang0/Lilikan/pull/1119). **Bản đầu**: TL kiểm lại số dòng trước khi chuyển `san_sang`. [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1030.md), mục 6; câu 2 của [P-E16](P-E16-sua-hinh-cai-dat-du-lieu.md). [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 9 (TL 29/12). TL sửa 30/12 theo mô phỏng [#1321](https://github.com/nguyenvanhoang0/Lilikan/pull/1321); #1284 cũng sửa `live.ts`, `App.svelte`: lấy `main` sau đợt gộp 30/12. TL sửa 30/12 theo [đối chiếu mục đích 11:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1112-cai-dat.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1321 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md), [P-E03](P-E03-cai-dat-giao-dien-that.md) đã gộp) ([P-E26](P-E26-noi-viet-tiep.md) đã gộp #1153); **Mở khóa** [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md)

## Mục lục đọc

**12 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E57`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-writing/WritingSettings.svelte` | dòng 77–103 | 77–103 | 38 |
| 2 | `app/src/lib/features/settings-writing/choices.ts` | dòng 1–16 | 1–16 | 75 |
| 3 | `app/src/lib/features/settings-general/live.ts` | dòng 1–183 | 1–183 | 625 |
| 4 | `app/src/lib/features/settings-general/SettingsGeneral.svelte` | dòng 22–92 | 22–92 | 298 |
| 5 | `app/src/lib/editor/DocEditor.svelte` | dòng 66–105 | 66–105 | 154 |
| 6 | `app/src/app/DocPane.svelte` | dòng 790–832 | 790–832 | 100 |
| 7 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 309–316 | 309–316 | 265 |
| 8 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | dòng 30–43 | 30–43 | 360 |
| 9 | `app/src/app/App.svelte` | dòng 391–411 | 391–411 | 128 |
| 10 | `app/src/app/App.svelte` | dòng 1690–1713 | 1690–1713 | 73 |
| 11 | `app/src/lib/features/settings-general/settings.ts` | dòng 52–95 | 52–95 | 168 |
| 12 | `app/src/lib/ui/token/tokens.css` | dòng 13–41 | 13–41 | 140 |

## Mục tiêu

Ở Cài đặt › Soạn thảo, tác giả đổi phông sang Segoe UI, cỡ chữ Lớn, độ dài Chương dự kiến 3.000 tiếng. Chương 12 đang mở đổi phông, cỡ ngay; thanh trạng thái (đã bật mục Độ dài chương dự kiến, mặc định ẩn) ghi «Độ dài 50 %» khi Chương có 1.500 tiếng. Đóng app mở lại vẫn vậy.

## Bất biến

1. Đổi phông, cỡ không đổi nội dung, không tạo lượt lưu, không mất chỗ con trỏ hay chữ đang ghép.
2. Mọi vùng viết cùng một phông, cỡ: khung chính, khung phụ, tên bài trên trang giấy, khung so sánh phiên bản, nội dung ý tưởng (nay là một `textarea` ở `VaultIdeas.svelte`, chưa dùng biến chữ). Bài hồ sơ: [P-E53](P-E53-viet-bai-o-muc-ho-so.md) dùng cùng biến.
3. Ghi lỗi thì màn và vùng viết về giá trị đã lưu, có câu báo và Thử lại.

## Phạm vi sửa

`app/src/lib/features/settings-writing/` (bản thật của nhóm Soạn thảo), `app/src/lib/features/settings-general/live.ts`, `settings.ts`, `SettingsGeneral.svelte` (chỗ lọc nhóm ở cột trái và ô tìm) và chỗ truyền `write` ở `app/src/app/App.svelte`, `app/src/lib/features/versions/VersionPane.svelte`, `app/src/lib/editor/DocEditor.svelte`, `app/src/app/DocPane.svelte`, `app/src/lib/features/ideas/` (chỉ phông, cỡ của ô nội dung), `app/src/lib/ui/token/` nếu cần đổi biến chữ của vùng viết, `app/tests/settings-writing.spec.js`, `live-settings.spec.js`, tệp nợ hình của phiếu. `docs/phat-trien/sqlite/danh_muc_ma.toml` và tệp sinh: đúng một giá trị mới của `ed.font_size` (Rất lớn) và một khóa máy `ed.spellcheck`, phiếu cho phép. Không sửa lõi khác. Thêm `app/src/lib/editor/create-editor.ts` (thuộc tính `spellcheck`), `app/src/lib/features/library/LibraryPage.svelte` (chỉ nút Bộ công cụ).

## Hợp đồng

- Khóa theo máy đã có: `ed.font`, `ed.font_size`, `ed.chapter_length`. Đọc, ghi bằng `cfg_local_get`, `cfg_local_set`, dùng lại cách giữ thứ tự, hoàn về và Thử lại của `live.ts`, không viết bộ thứ hai.
- **Cỡ chữ:** Nhỏ 16,5 px, Vừa 18,5 px như nay, Lớn 21 px, **Rất lớn 26 px** (nấc cuối thêm theo MD-141; TL 29/12, trong khoảng 14–26 px của A1.2; chủ dự án đổi được). Chiều cao dòng đi theo cỡ, giữ tỉ lệ hiện tại 32 / 18,5. Phông mới giữ dãy dự phòng Nhật, Hàn, Trung.
- **Thêm biến riêng cho vùng viết** (phông, cỡ, chiều cao dòng tính theo cỡ) ở `tokens.css`; không đổi `--font-writing`, `--font-size-writing`, vì hơn 20 tệp khác dùng chúng cho tiêu đề. Chép phông, cỡ vào bản `localStorage` để khung đầu không nháy.
- «Segoe UI» dùng đúng dãy của `--font-ui`; «Phông hệ thống» là `system-ui` rồi cùng dãy dự phòng. Cột chữ rộng theo cỡ như nay. Dòng dùng `SettingRow` của `settings-general` để ô tìm nhảy tới được. Kho chỉ đọc: khóa cả ba dòng.
- Độ dài Chương dự kiến: ô số, 100 đến 50.000 tiếng, kèm câu «Dùng cho mục Độ dài chương dự kiến trên thanh trạng thái.» Số ngoài khoảng thì báo tại ô, không lưu. Bản sao A22 không vẽ ô này (P10b có): ghi Chỗ lệch.
- Bản thật **chỉ hiện** khối Chữ và ô độ dài. Quy ước biên tập, Bộ danh sách của Thư viện, Bộ công cụ chưa có lõi hoặc thuộc phiếu khác: không hiện, không để nút chết. Màn mẫu giữ nguyên.
- Nhóm Soạn thảo nay bị lọc khỏi ô tìm trong Cài đặt: cho tìm ra bốn thiết lập này. Phông của khung Cài đặt sửa ở gốc app bởi #1388: không làm lại.
- **Chữ mẫu:** hai dòng tiếng Việt có dấu ngay dưới ô chọn, dùng đúng biến chữ của vùng viết (MD-144; A22 bỏ khối này: ghi Chỗ lệch).
- **Gạch chân lỗi chính tả:** một công tắc, một khóa máy mới `ed.spellcheck` ở `danh_muc_ma.toml` (phiếu cho phép), đổi ngay thuộc tính `spellcheck` của vùng viết đang mở. Mặc định **tắt** (chủ dự án chốt 30/12 14:09; MD-140): tên riêng tiếng Việt và tên tự đặt bị gạch đỏ khắp trang.
- **Mặc định cho Truyện mới:** lối vào ở nhóm «Công cụ» của [P-F62](P-F62-bo-cong-cu-noi-that.md), không thêm nút ở nhóm này; phiếu nào gộp trước thì dời nút ở đầu Thư viện vào ⋯. Dòng mô tả của nhóm chỉ kể thứ đang có (MD-143).
- **Độ dài Chương trên thanh trạng thái** lấy từ chỗ giữ thiết lập đang chạy (`live.ts`), không đọc lại khi cửa sổ nhận focus như nay: đổi 2.000 thành 3.000 thì phần trăm đổi ngay. Thêm `app/src/app/StudioStatus.svelte` vào Phạm vi.
- Thêm hai dòng «Tự đóng ngoặc» (`ed.auto_pair`) và «Kiểu ngoặc kép» (`ed.quote_style`) của [P-F75](P-F75-phim-ngoac-va-tu-dong-dong-ngoac.md), áp ngay cho khung đang mở; P-F75 chưa gộp thì để phiếu đó nối.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Doc 20.000 tiếng.
- **Ngoài miền:** phông tự cài; giãn dòng, bề rộng cột chữ; giấy kẻ.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Một ý đang mở đổi phông, cỡ theo.
- [x] Bật, tắt gạch chân khi đang viết: chữ, con trỏ còn nguyên. Bốn cỡ chữ: đo cỡ và chiều cao dòng ở vùng viết; chữ có dấu chồng không bị cắt.
- [ ] Đi hết Mục tiêu trên kho thật; mở lại app còn đúng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1605 đã duyệt Đạt).
- [x] Đổi biến khi vùng viết đang mở (không đi qua Cài đặt, vì mở Cài đặt thì trang Soạn thảo bị gỡ; giữ Hoàn tác qua Cài đặt là của [P-F19](P-F19-trang-ung-dung-thanh-tab.md)): con trỏ, chữ chưa lưu và hoàn tác còn nguyên; không có lượt lưu mới.
- [x] Hai khung cùng mở đổi cùng lúc, thử như ô trên. Tiêu đề ở Thư viện, trang Truyện giữ phông. Bấm đổi nhanh ba lần: giá trị cuối thắng.
- [x] Lệnh ghi lỗi: về giá trị cũ, có Thử lại.
- [x] Ô độ dài: 99, 100, 50.000, 50.001, để trống, chữ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1605 đã duyệt Đạt.
- [ ] **Người kiểm:** đổi phông, cỡ trên Windows và đọc thử một Chương dài.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Bộ danh sách của Thư viện và của Truyện; tô vai trò khi viết.

## Bàn giao

- **Đã đọc:** 12/12.
- **Đã xong:** Cài đặt › Soạn thảo có phông, cỡ (bốn nấc), hai dòng chữ mẫu, gạch chân chính tả, hai dòng ngoặc của P-F75 và ô độ dài Chương. Vùng viết, tên bài, khung phiên bản, nội dung ý tưởng cùng dùng biến `--editor-*`; thanh trạng thái lấy độ dài từ thiết lập đang chạy. Ghi lỗi thì về giá trị cũ, có Thử lại.
- **Ngoài Phạm vi, có lý do:** `main.ts` (khung đầu không nháy), `studio-status.ts` (đưa độ dài xuống thanh), `PaperHead.svelte` (tên bài, Bất biến 2), `editor/typing-settings.ts` (đưa ba thiết lập gõ chữ tới mọi vùng viết, không qua từng tầng), `sample-commands.ts` (cầu mẫu trả mặc định như lõi), `src-tauri/src/tests/` và `editor.spec.js` (chỉ bộ thử).
- **Để phiếu khác:** nút Bộ công cụ ở Thư viện đã được P-E73 (#1564) dời vào ⋯, nên không sửa `LibraryPage.svelte`.
- **Chỗ lệch bản sao (A22):** thêm ô độ dài (P10b có, A22 không vẽ); thêm chữ mẫu (MD-144); cỡ chữ là dropdown vì có bốn nấc; chưa hiện Quy ước biên tập và Bộ danh sách. Phần hình: `docs/phat-trien/no-hinh/P-E57.md`.
- **Kiểm:** ca mới ở `live-writing-settings.spec.js` 14 ca đỏ trên mã cũ, 1 ca hồi quy (tiêu đề Thư viện, trang Truyện giữ phông); xanh 10/10 sau khi sửa; một ca so cầu mẫu với lõi thật qua cùng tệp mẫu; đủ bộ kiểm ở `AGENTS.md`; ba ca `p_c13_round_*` về tệp chỉ đọc đỏ khi chạy bằng root, xanh bằng tài khoản thường. Đi hết Mục tiêu mới chạy trên cầu mẫu, chưa bấm trong app thật; Người kiểm đọc thử trên Windows.
- **Tiêu hao:** một phiên; không đọc được hạn mức.
- **Sửa theo TL 31/12:** tệp mẫu vào `tools/ci_scope.sh`. Bốn ca «settings area» chọn nhóm theo thứ tự nút nên mở nhầm Phím tắt; nay chọn «Dữ liệu» theo tên, màn không mất nội dung. `the_fallback_exit_reports_a_hung_save` chạy riêng xanh 10/10: chập chờn. `ed.spellcheck` là `enum` `off`, `not_vi`, `all`; màn có «Tắt», «Mọi bản», còn `not_vi` coi như tắt tới P-F79. Dòng ngoặc thêm «Áp cho mọi Truyện trên máy này».

**Câu hỏi cho TL:**

1. Tên bài phóng theo cùng tỉ lệ với cỡ chữ (Rất lớn: 35 thành 49 px). Đang làm vậy; có muốn giữ cỡ tên bài cố định không?
2. Ô độ dài nhận cả «3.000» và lưu 3000. Có đúng ý không?

**Đóng phiếu (TL, 1/1):** PR #1605 đã gộp vào `main` qua PR ghép #1680. Cài đặt soạn thảo chạy thật. Trả lời hai câu: tên bài phóng theo cỡ chữ, ô độ dài nhận «3.000», giữ cả hai. Mục Nên sửa ở hàng 1 của P-F94.
