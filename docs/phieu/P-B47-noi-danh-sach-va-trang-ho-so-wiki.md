# P-B47 · Danh sách và trang hồ sơ Wiki trên kho thật (phần đọc)

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** tab Wiki của Thư viện, trang hồ sơ; phiếu nối tạo, sửa, gộp hồ sơ (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md). Lõi đọc đã đủ dữ liệu từ [P-M73](P-M73-lenh-doc-wiki-day-du.md); chủ dự án đồng ý 25/12 15:37. Sửa 25/12 (TL) theo mô phỏng #875, chủ dự án đồng ý 21:22: trang hồ sơ nhận tên từ hồ sơ đã gộp, luật gộp danh mục loại, mục ngoài trang, tên trống. Sửa 26/12 (TL) theo mô phỏng #904, chủ dự án đồng ý 08:30: loại gộp chỉ từ phạm vi đang dùng, mục con khi mục cha ẩn, cầu lệnh.

- **Làn** B · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #904 đã duyệt 26/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md) #624, [P-M73](P-M73-lenh-doc-wiki-day-du.md) #835, [P-B91](P-B91-muc-mac-dinh-cua-wiki.md) #762, [P-B97](P-B97-xuat-markdown-that.md) #833 đã gộp); **Mở khóa** phiếu nối ghi hồ sơ (dự kiến)

## Mục lục đọc

**21 mục · khoảng 5.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B47`; không mở cả tệp. Đọc đủ 21/21 mục trước khi sửa, ghi "Đã đọc 21/21" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 168–300 | 168–300 | 389 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 339–404 | 339–404 | 302 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 22–130 | 22–130 | 486 |
| 4 | `app/src/lib/features/wiki-browse/WikiBrowse.svelte` | dòng 1–115 | 1–115 | 415 |
| 5 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 1–125 | 1–125 | 434 |
| 6 | `app/src/lib/features/wiki-browse/browse.ts` | dòng 1–89 | 1–89 | 344 |
| 7 | `app/src/lib/features/wiki-browse/labels.ts` | dòng 1–24 | 1–24 | 113 |
| 8 | `app/src/lib/features/transfer/register.ts` | dòng 1–13 | 1–13 | 40 |
| 9 | `app/src/lib/bridge/app-commands.ts` | dòng 1–37 | 1–37 | 234 |
| 10 | `src-tauri/src/wiki.rs` | dòng 23–38 | 23–38 | 34 |
| 11 | `docs/phieu/P-B65-wiki-danh-sach-va-trang-ho-so.md` | dòng 38–53 | 38–53 | 606 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 24–53 | 24–53 | 124 |
| 13 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 142–168 | 142–168 | 156 |
| 14 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 155–273 | 155–273 | 494 |
| 15 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 311–494 | 311–494 | 553 |
| 16 | `app/src/lib/features/wiki-browse/WikiBrowse.svelte` | dòng 117–237 | 117–237 | 239 |
| 17 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 125–218 | 125–218 | 212 |
| 18 | `crates/lilikan-core/src/modules/m02_wiki/tests/read_model.rs` | dòng 677–691 | 677–691 | 53 |
| 19 | `src-tauri/src/tests/wiki.rs` | dòng 188–215 | 188–215 | 65 |
| 20 | `app/src/lib/bridge/commands.ts` | dòng 48–96 | 48–96 | 163 |
| 21 | `app/src/lib/features/command-palette/CommandPaletteSample.svelte` | dòng 34–46 | 34–46 | 40 |


## Mục tiêu

Trong app thật, tác giả mở Thư viện › Wiki: thấy hồ sơ của mọi Truyện và hồ sơ Dùng chung, mỗi hàng có tên Truyện. Gõ «hat» ra Hạnh, vì «Hạt» là bí danh. Bấm vào thì mở trang hồ sơ với tóm tắt, tên khác, các mục và trường đã điền; Quay lại về đúng hàng đó. Mở hồ sơ đã gộp thì thấy «Đã gộp vào Ông Sáu».

## Phạm vi sửa

`app/src/lib/features/wiki-browse/` (`register.ts` mới, thành phần nối), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `crates/lilikan-core/src/modules/m02_wiki/` (`commands.rs`, `wiki_reader.rs`, `read_model.rs`: phạm vi trống và các trường ở Hợp đồng) và bộ thử, `src-tauri/src/tests/wiki.rs`, `app/src/lib/features/command-palette/CommandPaletteSample.svelte` (dòng 38–41, bộ lọc màn: bỏ ID màn mẫu mới), kiểu TS sinh lại. Không migration, không lệnh mới.

[P-M77](P-M77-bi-danh-cua-ho-so-da-gop.md) đã gộp (#918): `read_other_names` nay trả cả bí danh của hồ sơ đã gộp.

## Hợp đồng

- **Lõi:** `WikiProfileListReq.scope_id` thành trống được: trống là mọi Truyện đang dùng và Thư viện. Hồ sơ Dùng chung chỉ một hàng dù nhiều Truyện dùng; bỏ hồ sơ của Truyện ở Lưu trữ. `WikiProfileListItem` thêm `scope_id`, `story_title` (trống khi là hồ sơ Dùng chung). `types` ở trang đầu gộp danh mục theo mã, chỉ từ Thư viện và các Truyện **đang dùng**, cùng tập với danh sách; cùng mã khác tên thì lấy tên ở Thư viện (tên dựng sẵn cũng tính là tên ở Thư viện), không có thì lấy theo ID phạm vi nhỏ nhất (so theo byte, như SQLite); `hidden` chỉ đúng khi **mọi** phạm vi có loại đó đều ẩn; Thư viện không có dòng cho một loại dựng sẵn thì coi là đang hiện. `WikiProfileGetRes` thêm `other_names`, dùng lại `read_other_names`, gồm tên đến từ hồ sơ đã gộp; `aliases` giữ nguyên. `wiki.v1` không đổi. Hỏi có `scope_id` cho kết quả như nay, trừ khi Wiki tắt.
- **Đọc danh sách:** gọi lần lượt từng trang 500 tới hết rồi mới lọc trên màn, như P-B65 đang lọc. Trong lúc đọc hiện «Đang đọc hồ sơ…»; rời màn thì bỏ kết quả về trễ. Quay lại từ hồ sơ thì hiện ngay bản đang nhớ rồi đọc lại phía sau, để không mất chỗ cuộn. Đổi kho thì bỏ bản đang nhớ.
- **Trang hồ sơ** gọi `wiki_profile_get`. Nhóm hiển thị dựng từ `sections` và `suggestions` của lệnh, theo tám nhóm của P-B65; mục tự đặt đứng trong nhóm của mục cha, không có cha thì vào nhóm cuối «Mục khác». Lõi không trả mục cha cho mục `on_page = false`, nên mục tự đặt loại này cũng vào «Mục khác». Mục, trường đang ẩn không hiện. Mục có con và mục `on_page = false` mà có giá trị vẫn hiện, kể cả khi mục cha đang ẩn; khi đó chỉ vẽ mục con trong nhóm, không vẽ tiêu đề mục cha.
- **Giá trị trường:** chữ, số kèm đơn vị, ngày, lựa chọn (tên; đã ẩn vẫn hiện tên), tham chiếu (liên kết tới hồ sơ; ở Lưu trữ có dấu; đã xóa vĩnh viễn hay không có tên thì «Hồ sơ đã xóa», không liên kết). Mở qua địa chỉ của hồ sơ đã gộp mà tên cũ trống thì câu báo không nêu tên cũ. `unreadable` thì hiện «Không đọc được giá trị này», các trường khác vẫn hiện.
- **Tên khác** lấy từ `other_names`, có dấu «đã gộp» theo `merged`. Trích dẫn chưa có trong lệnh: không vẽ khối đó (ghi Chỗ lệch).
- **Lệnh ghi chưa nối:** không hiện «+ Tạo hồ sơ», «+ Thêm» và menu ⋯ khi màn không truyền hàm; không để nút chết. Bản mẫu giữ đủ. Kho chưa có hồ sơ: câu trống không mời tạo.
- **Wiki tắt:** màn hiện hồ sơ đã có như thường. `wiki_profile_get` đã đọc được; `wiki_profile_list` **đang trả `contract.provider_off`** vì đi qua `WikiReadProvider`, nên phiếu này đổi sang `list_profiles`, hàm đọc nội bộ sẵn có. `wiki.v1`, `wiki_profile_find` vẫn chặn. Được sửa kỳ vọng đúng hai chỗ: ca danh sách ở `m02_wiki/tests/read_model.rs` (dòng 683) và dòng `wiki_profile_list` ở `src-tauri/src/tests/wiki.rs` (dòng 210). Ngoài ra ba chỗ dựng `WikiProfileListReq` ở `read_model.rs` (dòng 99, 621, 649) chỉ bọc `Some(...)` cho biên dịch được, không đổi kỳ vọng. Trạng thái «Wiki đang tắt» của bản mẫu không dùng trong app thật ở phiếu này (ghi Chỗ lệch).
- Thêm `wikiProfileList`, `wikiProfileGet` vào `WritingCommands` ở `bridge/commands.ts` và vào cầu mẫu `bridge/sample-commands.ts`, theo mẫu `cfgScopeGet`.
- Màn lấy lệnh qua `appCommands()` của [P-B97](P-B97-xuat-markdown-that.md). Đăng ký `wiki` (`library`) và `wiki-profile` (`page`); bản mẫu đổi ID thành `wiki-sample`, `wiki-profile-sample`, ca của P-B65 chỉ đổi đường dẫn.
- **ID lạ, hồ sơ ở Lưu trữ:** ID lạ như P-B65; hồ sơ ở Lưu trữ vẫn mở được, có dòng «Đang ở Lưu trữ».
- **Lỗi đọc:** `ErrorState` kèm Thử lại; lỗi ở trang thứ hai của danh sách không xóa phần đã đọc.

## Miền hỗ trợ

- Trong miền: 5.000 hồ sơ, 500 Truyện; cửa sổ từ 840 px; Telex, VNI; MHT-02, MHT-05.
- Ngoài miền: thanh mốc, quan hệ, giá trị theo mốc; nhớ chỗ giữa hai lần mở app; danh sách riêng trong trang Truyện.

## Tiến độ

- [x] Phạm vi trống ở lõi và bộ thử
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Danh sách, trang hồ sơ
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; tải lại trang ở giữa.
- [x] Hồ sơ Dùng chung có hai Truyện dùng: một hàng. Truyện ở Lưu trữ: hồ sơ của nó không có trong danh sách.
- [x] 5.000 hồ sơ: đủ hàng, số lượt gọi bằng số trang 500; ghi thời gian tới khi lọc được ở Bàn giao.
- [x] Mỗi kiểu giá trị một ca; một trường hỏng không che trường khác; tham chiếu tới hồ sơ đã gộp mở hồ sơ giữ lại.
- [x] Đang đọc thì đổi kho, đang đọc thì rời màn: không hiện dữ liệu cũ.
- [x] Trang thứ hai lỗi rồi Thử lại; kho chỉ đọc; kho chưa có hồ sơ; Wiki tắt ở Truyện và ở Thư viện, hỏi có và không có `scope_id`.
- [x] Trong app thật không có nút nào bấm mà không làm gì.
- [x] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** xem trên app Windows với kho có sẵn hồ sơ (nhập từ bản sao lưu), vì app chưa có chỗ tạo hồ sơ. (chờ người kiểm)
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Tạo, sửa, đổi tên, gộp, lưu trữ hồ sơ; tìm hồ sơ ở trang Tìm kiếm ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md)).

## Bàn giao

- **Đã đọc 6/6 mục bước + 21/21 mục phiếu** (lượt mở lại chỉ đọc 6/6 mục bước, báo cáo vòng 2 và quyết định TL; mở `LibraryGroups.svelte`, `opening.rs` vì ca đỏ trỏ vào đó). Đọc thêm quyết định PR #937, WikiBrowseView.svelte, live.ts và wiki-live.spec.js để nối bộ nhớ theo kho với ca B1, commands.rs để đối chiếu wiki.v1. Khi rebase đối chiếu sample-commands.ts, register.ts và feature-views.spec.js để giữ dữ liệu cùng thứ tự tab của main.
- **Đã xong** Đọc một tập theo chủ sở hữu trước khi cắt trang, một khóa xuyên kho, giữ wiki.v1. Danh mục bỏ Truyện lưu trữ. Danh sách và trang đọc được khi Wiki tắt. Theo TL, sửa M2, bổ sung đúng hai trường ở UNUSED_FIELDS của Bảng lệnh và nhớ tab trong LibraryGroups theo kho. Tab mất thì về Bản thảo. Không đổi API vỏ.
- **Bất biến B1** Quay lại hiện ngay phần đã đọc, Thử lại, đúng hàng và vị trí cuộn. Đọc lỗi không thay bản đầy đủ bằng phần thiếu. Đổi kho bỏ cả dữ liệu lẫn lỗi. Khi Wiki tắt, danh sách vẫn đọc được, tìm tên trả `contract.provider_off`.
- **Lượt mở lại (quyết định TL 29/12 07:07)** Chỉ sửa bộ thử, không đổi mã của màn. Lấy `main` `a1b02117`; xung đột một chỗ ở `sample-commands.ts`, giữ cả `wiki` và `reviews`.
  - **C1** Hai ca B1 chờ `h1` đúng tên hồ sơ rồi tìm tóm tắt trong vùng Tổng quan. Giữ `hashchange` 400 ms: ca cũ đỏ 2/2, khớp 24 phần tử như CI, ca mới xanh 2/2.
  - **C2** Bốn ca của hai tệp chọn tab Ý tưởng trước khi chờ lượt đọc. Riêng `vault-gate` còn một nguyên nhân khác: IPC giả thiếu `vault_folder`, trường lõi luôn trả, nên `LibraryGroups` ném lỗi và không có tab nào. Đã bổ sung trường này vào IPC giả.
  - **10 lượt liên tiếp**, `Emulation.setCPUThrottlingRate` 4: C1 20/20, C2 40/40.
- **Kiểm** Lượt mở lại: Rust 3.327 đạt, 7 bỏ qua (ba ca chỉ đọc `p_c13` phải bỏ quyền root mới đạt); Node 444; Playwright 1.591 trên Chromium hệ thống (tám ca `scrollbar` chạy riêng với đường dẫn trình duyệt của máy). fmt, Clippy, lệnh Python, pnpm check/lint/format:check đạt. Cầu mẫu 500 Truyện, 5.000 hồ sơ, 10 lượt, 1.387 ms tới ô lọc.
- **Chỗ lệch bản sao** B1/A9/A23 bản 1798123671-83e7. Giữ token P-B65, thêm cột nguồn, nhãn 216 thay 200 px, thẻ đệm 12 × 16 và bo 8 thay 10 × 14 và bo 10 px. Không vẽ trích dẫn, thao tác ghi, trạng thái tắt vì hợp đồng đọc. [Nợ hình](../phat-trien/no-hinh/P-B47.md).
- **Còn mở** Người kiểm Windows và duyệt hình. Kết quả CI xem trên PR.
- **Tiêu hao** 5 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn.

**Đóng phiếu (TL, 29/12):** PR #937 đã gộp vào `main` qua PR ghép #1143. Trang đọc chưa hiện mục chỉ có bài viết: [P-E53](P-E53-viet-bai-o-muc-ho-so.md) làm.
