# P-B95 · Soạn thảo thật chạy trong tab và khung

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md), [P-B48](P-B48-noi-timeline-canh.md); mọi màn `place: "tab"` khi nối lệnh; [P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md).
- **Bản sửa của** Không có. Phiếu nối của [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md). Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #790, chủ dự án đồng ý 08:26: cho sửa Rust để trả quyền sửa khi mở bài lỗi, nhớ ngữ cảnh của từng khung, đóng khung Phụ đang sửa, bấm lại khung cũ khi đang chờ.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N0, N6) · **Mô phỏng** #790 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) đã gộp #570); **Mở khóa** [P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md), [P-B48](P-B48-noi-timeline-canh.md)

## Mục lục đọc

**16 mục · khoảng 5.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B95`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 234–310 | 234–310 | 242 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 453–556 | 453–556 | 415 |
| 3 | `app/src/lib/workspace/writing-session.ts` | dòng 1–60 | 1–60 | 647 |
| 4 | `app/src/lib/workspace/writing-session.ts` | dòng 180–300 | 180–300 | 637 |
| 5 | `app/src/app/App.svelte` | dòng 500–585 | 500–585 | 386 |
| 6 | `app/src/app/App.svelte` | dòng 965–981 | 965–981 | 24 |
| 7 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 14–70 | 14–70 | 305 |
| 8 | `app/src/lib/features/studio-tabs/sources.ts` | dòng 1–9 | 1–9 | 98 |
| 9 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 1–60 | 1–60 | 236 |
| 10 | `src-tauri/src/editor.rs` | dòng 72–137 | 72–137 | 288 |
| 11 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 45–80 | 45–80 | 750 |
| 12 | `app/src/lib/workspace/writing-session.ts` | dòng 60–180 | 60–180 | 816 |
| 13 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 173–205 | 173–205 | 183 |
| 14 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 28–80 | 28–80 | 198 |
| 15 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 202–237 | 202–237 | 124 |
| 16 | `app/src/app/App.svelte` | dòng 315–333 | 315–333 | 56 |


## Mục tiêu

Tác giả đang viết Chương 12 trong app thật. Chọn «Hai cột», mở Chương 11 ở khung bên: đọc được, không sửa được. Bấm «Sửa ở đây» ở Chương 11: chữ vừa gõ ở Chương 12 được lưu rồi khung 12 khóa, khung 11 nhận chữ. Sang Thư viện rồi quay lại: hai khung còn nguyên chỗ.

Hiện Soạn thảo thật chỉ mở một Doc, còn tab và khung chỉ chạy trên dữ liệu mẫu ở `#/p/studio`.

## Bất biến

1. **Một phiên viết trong cả cửa sổ.** Tối đa một khung sửa được, cũng là khung duy nhất có `WritingSession`. Khung khác không gọi `ed_doc_save`.
2. **Chuyển quyền sửa theo đúng thứ tự:** khóa khung cũ → `session.end()` thành công → mở đích với `is_main_pane: true` → khung mới sửa được. Lưu lỗi thì dừng: khung cũ mở lại, lỗi hiện ở khung cũ, vai trò và bố cục không đổi.
3. **Đích mở lỗi thì về khung cũ.** Adapter hiện chỉ trả quyền khi **nhận quyền** lỗi; nhận xong mà `ed_doc_open` của lõi lỗi thì quyền ở lại đích mới. Phiếu này sửa chỗ đó trong `src-tauri/src/editor.rs`: đọc lỗi thì trả quyền về đích cũ, không có đích cũ thì bỏ quyền. Giao diện mở lại phiên của khung cũ, không để lúc nào không khung nào viết được mà không báo.
4. **`pane_id` của khung đang sửa luôn là `MAIN_PANE_ID`.** Khung chỉ đọc mở với `is_main_pane: false` và ID riêng của khung, nên không nhận quyền và không đổi điểm Viết tiếp dự phòng. Viết tiếp theo **khung đang sửa**, còn địa chỉ theo bản chính (Bất biến 8); hai nơi được phép khác nhau khi app đang mở (Quyết định TL 28/12, #834).
5. **Một Doc chỉ ở một khung.** Mở Doc đang có thì tới khung đó.
6. **Mọi lối rời vẫn qua cổng kết phiên:** đổi tuyến, đóng tab, đóng khung đang sửa, mở Doc khác ở khung đang sửa, tạo bản thảo, đóng cửa sổ. Khung chỉ đọc không có gì để lưu nên không chờ. Đóng khung Phụ đang sửa, hoặc tab chứa nó: lưu xong, đóng, rồi quyền sửa về khung Chính dù ở tab khác (`settleEdit` của P-B63).
7. **Đổi tab, đổi bố cục, đổi chỗ khung không dựng lại editor.** Hoàn tác, con trỏ, vị trí cuộn giữ nguyên.
8. **Địa chỉ đi theo bản chính.** `#/studio/<ngữ cảnh>/<Doc>` là Doc của khung Chính, đổi bằng `replaceRoute`, không dựng lại màn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu; đúng một lượt lưu `session_end` cho Chương 12 trước lượt mở của Chương 11 |
| 2 | Gõ rồi bấm «Sửa ở đây» khi lưu trả `io.disk_full` | ở lại Chương 12, sửa tiếp được, lỗi hiện ở khung 12; Chương 11 vẫn chỉ đọc |
| 3 | `ed_doc_open` của đích trả `notfound.object` | lỗi ở khung đích; khung cũ sửa và lưu tiếp được |
| 4 | Bấm «Sửa ở đây» hai lần liền, hoặc ở hai khung khác nhau, khi lượt lưu còn chờ | một lượt chuyển; yêu cầu sau cùng thắng, không có hai phiên |
| 5 | Đang ghép Telex rồi bấm «Sửa ở đây» | chữ đang ghép được lưu trọn |
| 6 | «Đặt làm chính» ở cùng tab, ở tab khác | theo L3 §5, tab khác thì hỏi; địa chỉ đổi, không có mục lịch sử thừa |
| 7 | Mở từ Thư viện Doc đang ở khung Phụ | tới khung đó và đặt làm chính |
| 8 | Mở từ Thư viện Doc chưa mở, đang có bản chính | thay Doc của khung Chính, giữ tab, bố cục, khung khác |
| 9 | Như ca 8, không còn bản chính | vào ô trống của tab đang xem; hết ô thì tab mới |
| 10 | Đóng tab có bản chính khi lưu lỗi | hỏi, đồng ý, lưu lỗi: tab còn nguyên |
| 11 | Đóng cửa sổ khi khung Phụ đang sửa còn chữ chưa lưu | lưu rồi đóng; lưu lỗi thì hộp hỏi như nay |
| 12 | Kết quả Tìm kiếm ở mốc cũ | mở ở khung Chính, chỉ đọc, có nút mở bản hiện hành như nay |
| 13 | Kho chỉ đọc | mọi khung chỉ đọc; «Sửa ở đây», «Đặt làm chính» mờ |
| 14 | Mở app bằng Viết tiếp | một tab, một khung, đúng chỗ; mốc `resume_editable` vẫn báo |
| 15 | Đổi tab rồi về, Ctrl+Z; Đặt làm chính rồi Ctrl+Z | hoàn tác đúng chữ vừa gõ của khung đang sửa |
| 16 | Tám khung ở bốn tab, đi qua Thư viện rồi về | mở lại đủ, chỉ khung đang thấy đọc Doc ngay, khung ẩn đọc khi được mở |
| 17 | Doc của khung Phụ bị đưa vào Lưu trữ hoặc xóa khi đang ở Thư viện | khung hiện lỗi mở và nút đóng; khung khác không ảnh hưởng |
| 18 | Khung Phụ đang sửa, bản chính ở tab khác: đóng khung Phụ; đóng cả tab | lưu một lượt, khung Chính sửa được; mở bản chính lỗi thì báo ở khung Chính |
| 19 | Bấm «Sửa ở đây» ở B, rồi bấm lại ở A khi lượt lưu của A còn chờ | ở lại A, sửa tiếp được, B không được mở quyền |
| 20 | Đóng cửa sổ khi đang chuyển từ A sang B, rồi chọn «Tiếp tục viết» | khung A giữ quyền sửa |
| 21 | Khung Chính là kết quả Tìm kiếm ở mốc cũ, bấm «Sửa ở đây» ở khung Phụ; bấm mở bản hiện hành | khung Phụ sửa được; chỉ khung Chính đổi, khung khác giữ nguyên |
| 22 | Bản chính là Chương 12, bấm «Sửa ở đây» ở Chương 11, gõ, đóng app rồi mở lại (Quyết định TL 28/12) | Viết tiếp mở Chương 11, một tab, một khung, đúng chỗ vừa gõ |
| 23 | Như ca 22 nhưng đóng khung Chương 11 trước khi đóng app | quyền về Chương 12 (ca 18); Viết tiếp mở theo điểm sửa bền gần nhất, không báo lỗi |

## Phạm vi sửa

`app/src/app/StudioPage.svelte` (tách phần của một Doc thành thành phần khung), `App.svelte` (nhánh `studio`, `show()`), `app/src/lib/workspace/` (giữ không gian tab, chuyển quyền), `app/src/lib/features/studio-tabs/` (nhận nội dung khung qua props), `app/src/lib/bridge/sample-commands.ts` (mở nhiều Doc, quyền sửa), `app/src/lib/i18n/vi.json` nếu có chữ mới, `app/tests/`; `src-tauri/src/editor.rs` (`ed_doc_open`, `acquire`) và bộ thử adapter, chỉ cho Bất biến 3. Không đổi lõi, không thêm lệnh.

[P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md) (#767) đang sửa cùng `StudioPage.svelte` và `App.svelte`; PR gộp sau lấy `main`.

## Hợp đồng

- **Dùng lại** `tabs.ts`, `layout.ts`, `TabStrip`, `FrameArea` của P-B63, không viết mô hình thứ hai. `FrameArea` nhận nội dung khung qua snippet để bản mẫu và app thật dùng chung; `#/p/studio` vẫn chạy như trước.
- **Ngữ cảnh của từng khung:** `Frame` của P-B63 chỉ có `docId`; thêm trường tùy chọn `contextId`, bản mẫu không phải đổi. Lệnh luôn gửi đủ `context_id` và `doc_id` của khung.
- **Không gian tab giữ trong bộ nhớ của lần mở app** (tab, bố cục, tỷ lệ, tên tab, Doc của từng khung), ngoài thành phần, nên rời Soạn thảo rồi quay lại còn nguyên. Hoàn tác không giữ qua lần rời, như nay.
- **Lần đầu mở Doc:** một tab, bố cục Một khung. Khi có đúng một tab và một khung thì đầu trang (nút quay lại, tên, ⋯) như hiện nay, chỉ thêm dải tab; đầu khung chỉ hiện từ hai khung trở lên.
- **Thanh định dạng** theo khung đang sửa. Ctrl+F tìm ở khung có focus; Ctrl+H chỉ chạy khi khung đó đang sửa. Đổi tên, sao chép, xuất Markdown theo khung Chính.
- **Ô trống** gợi ý tối đa ba Doc chưa mở, theo thứ tự: Chương liền trước, Chương liền sau của bản chính, rồi bản thảo sửa gần nhất cùng chỗ chứa (cùng ngữ cảnh và cùng Quyển theo `lib_doc_place_get`; ngoài Quyển thì `volume_id` trống). Không có thì ô chỉ có câu trống.
- **Menu ＋** chỉ có «Tab mới» và các màn `place: "tab"` ở `register.ts` (`realFeatureViews("tab")`, nay chưa có màn nào). Tìm kiếm và Cài đặt vẫn là trang riêng, chưa vào tab.
- Nhãn khung: «Chương 12 · Cầu Bến Gió» từ `lib_doc_place_get` và `lib_chapter_list`; bản thảo chưa đặt tên thì chữ đầu bài như P-B57.

## Miền hỗ trợ

- Trong miền: tới 12 tab, 8 khung có Doc; cửa sổ 840–1.920 px; Telex, VNI; MHT-06.
- **Ngoài miền:** cùng một Doc ở hai khung; giữ tab qua lần mở app sau; tách cửa sổ; khung Tài liệu (Wiki, ghi chú).

## Tiến độ

- [x] Kế hoạch (tự động II không nộp kế hoạch, `lam-tu-dong.md` §4)
- [x] Ca đỏ theo Bảng ca trên cầu mẫu
- [x] Tách thành phần khung, giữ không gian tab
- [x] Chuyển quyền sửa và mọi lối rời
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Hai mươi mốt ca của Bảng ca đạt; ca 3 có thêm ca ở bộ thử adapter; ca 1–5, 10, 11, 18–20 đếm đúng lượt gọi lệnh và thứ tự.
- [x] Bộ thử cũ của Soạn thảo (`writing-flow`, `rename`, `chapter-export`, `search-b29`, `incident`, `studio-tabs`) đạt, không nới kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #834 đã duyệt Đạt, PR ghép #1096 CI xanh cả tám job.
- [ ] **Người kiểm:** gõ Telex, chuyển quyền sửa, đóng cửa sổ khi đang gõ, trên app Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Cột công cụ ([P-B48](P-B48-noi-timeline-canh.md)); thanh trạng thái và thẻ Viết tiếp thật; Tìm kiếm, Cài đặt trong tab; Bảng lệnh ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md)).

## Bàn giao

**Trạng thái:** chờ duyệt vòng 3, PR #834. Đã đọc 16/16. Bảng ca → bộ thử ở thân PR; trả lời vòng 1, 2 ở bình luận PR. Vòng 2 chỉ sửa bộ thử: hai ca ở `studio-frames.spec.js` chờ vùng viết nhận tiêu điểm rồi mới gõ.

**Đã có**

- `src-tauri/src/editor.rs`: đọc nội dung lỗi sau khi nhận quyền thì quyền về đích cũ, không có đích cũ thì bỏ quyền (Bất biến 3).
- `App.svelte` giữ không gian tab suốt lần mở app. `version` tăng là một lượt mở, đi qua `EditHandover`; bản chính đổi thì `followMain` thay địa chỉ.
- `DocPane` cài `EditPane`: nhận quyền thì mở với `MAIN_PANE_ID`; không thì tự mở chỉ đọc khi được thấy lần đầu.
- Mở lại địa chỉ của bản chính thì hiện tab của khung đang sửa (`returnToDoc`); kết quả Tìm kiếm vẫn tới đúng Doc của nó (Quyết định TL 28/12).
- Một thanh định dạng trên mọi khung, qua snippet `toolbar` của `StudioTabs`. Đang chuyển, hoặc tab đang xem không có khung đang sửa, thì mọi nút mờ, kể cả «Tìm»; Ctrl+F vẫn chạy.
- Không khung nào mở được để sửa thì không khung nào giữ quyền: đầu khung ghi «Chỉ đọc», có «Sửa ở đây» và «Thử lại».

**Điểm nối:** mở Doc trong Soạn thảo thì đổi địa chỉ hoặc gọi `show()`; mở khung phụ thì `StudioTabs.requestFrame`. Màn `place: "tab"` tự vào menu ＋.

**Chọn cách hẹp nhất:** ô trống thiếu Chương liền kề thì điền tiếp bằng bản thảo, đủ ba. Ctrl+H ở khung chỉ đọc: không làm gì. Bấm đúng Chương đang là bản chính ở Thư viện cũng tính là quay lại.

**Chỗ lệch bản sao** (A0)

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Tên bài | bấm để sửa ở khung đang sửa | chữ thường | tên sửa ở đầu trang, phiếu giữ đầu trang |
| Cỡ chữ tên, bài | khung sau nhỏ hơn khung đầu | mọi khung một cỡ | chưa có thiết lập cỡ chữ |
| Chân khung, bên phải | có công tắc «Vị trí chương» | luôn hiện «12 / 31 chương» | chưa có thiết lập |

**Nợ hình:** [P-B95](../phat-trien/no-hinh/P-B95.md), ảnh ở `app/screenshots/P-B95/`. **Chưa làm:** ô Người kiểm trên Windows.

**Đọc ngoài mục lục:** các tệp của khung và `FormatBar`, vì phải tách và nối.

**Câu hỏi cho TL:** không còn.

**Tiêu hao:** 6 phiên; không đọc được % hạn mức.

**Đóng phiếu (TL, 29/12):** PR #834 đã gộp vào `main` qua PR ghép #1096. Hình ở [nợ hình](../phat-trien/no-hinh/P-B95.md).
