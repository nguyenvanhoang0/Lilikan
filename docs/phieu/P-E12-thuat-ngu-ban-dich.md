# P-E12 · Thuật ngữ bản dịch: bảng theo cặp ngôn ngữ trên kho thật

- **Tạo lúc** 2026-12-28 09:09 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện (một lối vào); phiếu nối Chuẩn bị chương và gói ngữ cảnh (dự kiến); [P-B50](P-B50-noi-doi-chieu-ban-dich.md) dùng lại danh sách ngôn ngữ.
- **Bản sửa của** Không có. Lõi có từ [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md), màn vẽ ở A28 từ 22/12, nhưng chưa có lệnh và giao diện (báo cáo định kì 26/12 16:30). Viết theo lệnh chủ dự án 28/12 09:06; sáu dòng «Cần chốt» của A28 trả lời ở Hợp đồng. Sửa 28/12 (TL) theo mô phỏng #978 và báo cáo 28/12 09:30, chủ dự án đồng ý 28/12 14:00: cách đọc hồ sơ theo lô, `op_id`, mã ngôn ngữ gốc, hồ sơ đã xóa vĩnh viễn. **Người kiểm** chờ [P-E04](P-E04-noi-bo-cong-cu.md) gộp; phần còn lại không chờ.

- **Làn** B · **Bước** Đợt 3 (7F) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #978 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md), [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md), [P-B97](P-B97-xuat-markdown-that.md), [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) đã gộp); **Mở khóa** phiếu nối Chuẩn bị chương và gói ngữ cảnh (dự kiến)

## Mục lục đọc

**16 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E12`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 1–139 | 1–139 | 430 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/context.rs` | dòng 84–130 | 84–130 | 146 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/context.rs` | dòng 181–185 | 181–185 | 17 |
| 4 | `crates/lilikan-core/src/modules/m10_tr/tests/context.rs` | dòng 120–180 | 120–180 | 204 |
| 5 | `src-tauri/src/translation.rs` | dòng 1–60 | 1–60 | 169 |
| 6 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 9–49 | 9–49 | 386 |
| 7 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 50–70 | 50–70 | 349 |
| 8 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 139–157 | 139–157 | 497 |
| 9 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 169–191 | 169–191 | 422 |
| 10 | `app/src/lib/features/journey/register.ts` | dòng 1–11 | 1–11 | 30 |
| 11 | `app/src/lib/features/library/StoryPage.svelte` | dòng 390–413 | 390–413 | 41 |
| 12 | `app/src/lib/bridge/scope-features.ts` | dòng 1–30 | 1–30 | 168 |
| 13 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 14 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 118–200 | 118–200 | 504 |
| 15 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 79–130 | 79–130 | 196 |
| 16 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 129–169 | 129–169 | 170 |

## Mục tiêu

Người dịch «Mùa gió chướng» mở Thuật ngữ bản dịch từ trang Truyện, cặp VI → EN. Thêm «Lão Lục» → «Old Six» kèm hồ sơ Lão Lục: mục mới nằm ở Đề xuất. Bấm Duyệt: sang Đã duyệt, thông báo có Hoàn tác. Sửa cách dịch thành «Old Luc»: mục về Đề xuất để duyệt lại. Đóng app, mở lại: vẫn còn.

## Bất biến

1. **Chỉ duyệt đích danh mới thành Đã duyệt.** Thêm và mọi lần sửa đều đưa về Đề xuất, như lõi đang làm. Kể cả chỉ sửa ghi chú hay gắn hồ sơ. Ngoại lệ duy nhất: Hoàn tác ngay sau đó trả mục về đúng trạng thái trước lần sửa.
2. **Không ghi Wiki.** Tên hồ sơ và tên dịch đọc qua `contracts::wiki`; lệch thì hiện cả hai, không có lệnh chép sang.
3. **Từ chối không phải xóa.** Không có lệnh xóa cho tác giả. Gỡ hẳn một mục chỉ dùng cho Hoàn tác ngay sau khi thêm, và chỉ khi mục còn ở Đề xuất.
4. **Đọc không phụ thuộc công tắc.** `lang.term` tắt thì vẫn đọc được, mọi lệnh ghi trả `module.off`. Wiki tắt thì bảng vẫn chạy, phần Wiki ẩn.
5. **Một bảng một cặp.** Đổi cặp thì đổi cả bảng, số đếm và khối «Hồ sơ chưa có tên»; không trộn.
6. **Gói đã xuất không đổi** khi thuật ngữ đổi (hồi quy của [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md)).

## Phạm vi sửa

`app/src/lib/features/translation-terms/` (mới: màn, `register.ts`, `register.sample.ts`, `vi.json`), `app/src/lib/features/library/StoryPage.svelte` và `app/src/app/App.svelte` (một liên kết), `app/src/lib/features/translation/` (chỉ dời danh sách ngôn ngữ ra chỗ dùng chung), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`, `docs/phat-trien/no-hinh/P-E12.md`; `crates/lilikan-core/src/modules/m10_tr/terms.rs`, `mod.rs` (xuất hàm, kiểu) và bộ thử, `app/src/lib/i18n/vi.json` (một khóa cho liên kết ở trang Truyện), `src-tauri/src/translation.rs`, `main.rs` và bộ thử adapter, kiểu và lệnh TS sinh lại; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** năm dòng lệnh ở Hợp đồng (phiếu cho phép). Không migration.

[P-B50](P-B50-noi-doi-chieu-ban-dich.md) cũng thêm lệnh ở `translation.rs`; bên gộp sau lấy `main`.

## Thiết kế

`docs/thiet-ke/bang/A28-Thuat-ngu-ban-dich.dc.html`. Khung tạm: dựng từ bản sao, phần hình vào nợ hình.

## Hợp đồng

**Lệnh mới**, tất cả nhận `story_id`:

- `tr_term_list` (`query`): `Req { story_id, pair: { source_lang, target_lang } | null }`. `Res { enabled, wiki_off, pairs, pair, terms }`.
  - `pairs: [{ source_lang, target_lang, pending, approved, rejected }]`: cặp đã có thuật ngữ, cộng cặp của bản dịch đang liên kết trong Truyện (ngôn ngữ Doc nguồn và Doc dịch của `tr_sources` hiệu lực; bỏ liên kết ngoài, vốn không có Doc nguồn). Xếp theo mã. `pair` trống thì lấy cặp đầu; không có cặp nào thì trả trống.
  - `terms: [{ term_id, source_text, target_text, note, status, profile }]` của cặp đó, đủ ba trạng thái, thứ tự như `terms()`. `profile` trống, hoặc `{ profile_id, title, archived, wiki_names }`; `wiki_names` là tên vai `translated` ở ngôn ngữ đích. Hồ sơ đã gộp thì trả tên hồ sơ hiện hành.
- `tr_term_save` (`mutation`): `Req { op_id, story_id, term_id | null, source_lang, target_lang, source_text, target_text, note, profile_id | null }`, `Res { term_id }`. Thêm mới thì `op_id` là `term_id`; gửi lại cùng nội dung trả ID cũ; khác nội dung, hoặc ID đã thuộc Truyện khác, thì `conflict.state`. Sửa mục mà **không đổi** hồ sơ đã gắn thì giữ nguyên hồ sơ đó, kể cả khi nó đã xóa vĩnh viễn; chỉ khi gắn mới hay đổi mới kiểm hồ sơ còn dùng. Lỗi trống trường ghi rõ `fields[]` (`source_text`, `target_text`…), nay lõi chưa ghi.
- `tr_term_status_set` (`mutation`): `Req { op_id, story_id, term_id, status }`, ba mã của DDL. Mở rộng `review_term`; «Đưa về đề xuất» dùng lệnh này.
- `tr_term_remove` (`mutation`): `Req { op_id, story_id, term_id }`, chỉ khi còn `pending`, ngoài ra `conflict.state`; không còn thì `notfound.object`.
- `tr_term_missing_list` (`query`): `Req { story_id, source_lang, target_lang }`, `Res { wiki_off, profiles: [{ profile_id, title }], total }`. Hồ sơ đang dùng của **cả Truyện**, chưa có thuật ngữ nào ở cặp này (kể cả Từ chối) và chưa có tên `translated` ở ngôn ngữ đích; tối đa 200 dòng, theo tên. Chỉ gọi khi mở khối.

`op_id` của hai lệnh sau có để đúng quy tắc chung; đặt cùng trạng thái lần nữa là thành công, gỡ mục đã gỡ là `notfound.object`.

**Đọc hồ sơ:** gọi `WikiProvider::profile_get` theo lô 500 ID (giới hạn của hàm), không gọi theo từng thuật ngữ. ID không có trong kết quả thì gọi `resolve` để biết đã gộp vào đâu. Bên trong `profile_get` hiện chạy câu SQL theo từng ID; phiếu này **không** sửa `m02_wiki`, chỉ ghi số đo.

**Mã ngôn ngữ:** cặp, thuật ngữ, hồ sơ chưa có tên và tên `translated` đều so và lưu theo **mã gốc viết thường** (phần trước dấu «-»), như `source.rs`. Nhờ vậy Doc «vi-VN» và lựa chọn «vi» ở hộp Thêm vào cùng một bảng. `preview` của gói còn so đúng cả mã: để phiếu nối gói ngữ cảnh sửa, ghi vào Còn mở.

**Trả lời các dòng Cần chốt của A28**

| Câu | Trả lời |
|---|---|
| Sửa mục đã duyệt | về Đề xuất, theo lõi; hộp Sửa của mục đã duyệt có câu «Lưu xong, thuật ngữ về Đề xuất.» (ghi Chỗ lệch) |
| Từ chối về Đề xuất | được, bằng `tr_term_status_set` |
| Trùng tên gốc trong một cặp | cho lưu; hộp nêu mục đã có và trạng thái, so không phân biệt hoa thường, có phân biệt dấu |
| Cặp khi chưa có thuật ngữ | từ bản dịch đang liên kết; không có nữa thì hộp Thêm cho chọn hai ngôn ngữ |
| Khối «Hồ sơ chưa có tên» | hồ sơ của cả Truyện |
| Mở từ hồ sơ Wiki, lọc theo hồ sơ | để phiếu sau |

**Màn**

- Đăng ký `translation-terms`, `place: "page"`, `needsParams`, mở bằng `#/p/translation-terms?story=<ID>`. A28 đặt ở tab Soạn thảo; tab thật chờ [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md), nên phiếu này là trang riêng (ghi Chỗ lệch). Bản mẫu ở `translation-terms-sample`.
- **Lối vào:** một liên kết ở đầu trang Truyện, cạnh Hành trình viết, chỉ hiện khi `lang.term` bật (`scope-features.ts`). Các lối khác của A28 mục 5 chưa làm.
- Bảng năm cột, ô Trạng thái kèm số đếm, ô tìm lọc trên màn theo gốc, đích, ghi chú, không phân biệt dấu. Mở trang vào Đã duyệt; chưa có mục đã duyệt thì vào Đề xuất.
- Hộp Thêm, Sửa giữ `op_id` tới khi thành công hoặc đóng; đang gửi thì nút chính mờ; lỗi thì hộp ở lại, giữ chữ. Ô chọn hồ sơ: trang đầu lấy từ `wiki_profile_list` của Truyện, gõ thì tìm bằng `wiki_profile_find`; bỏ hồ sơ Dùng chung ở cả hai. Không tải hết 3.000 hồ sơ khi mở hộp.
- **Hoàn tác** ở thông báo: thêm → `tr_term_remove`; đổi trạng thái → đặt lại trạng thái cũ; sửa → lưu lại nội dung cũ, rồi đặt lại trạng thái cũ. Bước hai lỗi thì mục ở Đề xuất và báo cần duyệt lại.
- Hồ sơ ở Lưu trữ: thẻ «đã lưu trữ, không vào gói». Wiki tắt: ẩn cột Hồ sơ Wiki và khối «Hồ sơ chưa có tên»; sửa mục đã gắn hồ sơ thì giữ nguyên hồ sơ đó.
- `lang.term` tắt mà mở bằng địa chỉ: câu của A28 cho mức Cơ bản, vẫn xem bảng, nút ghi mờ. Kho chỉ đọc: như vậy, kèm dải báo.
- «Mở hồ sơ» chỉ hiện khi app đã có trang hồ sơ thật ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md)).

## Miền hỗ trợ

- Trong miền: 2.000 thuật ngữ và 3.000 hồ sơ mỗi Truyện; cửa sổ từ 840 px; Telex, VNI; MHT-02, MHT-05, MHT-06.
- Ngoài miền: gắn hồ sơ Dùng chung của Thư viện (lõi chỉ nhận hồ sơ của Truyện); hai cửa sổ cùng sửa một mục; nhập, xuất bảng thuật ngữ.

## Tiến độ

- [x] Lõi, năm lệnh, bộ thử lõi và adapter
- [x] Ca của giao diện trên cầu mẫu
- [x] Màn, hộp, Hoàn tác, lối vào
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; mở lại kho vẫn còn.
- [x] Mười một ca ở mục Ca kiểm của A28, trừ chỗ bảng trên trả lời khác.
- [x] Hết hạn chờ khi thêm rồi gửi lại: một mục. Lưu lỗi: hộp còn đủ chữ đã gõ.
- [x] Hoàn tác thêm, duyệt, từ chối, sửa; Hoàn tác thêm sau khi mục đã được duyệt: từ chối, mục còn nguyên.
- [x] Truyện chưa có thuật ngữ nhưng có một bản dịch VI → EN: có sẵn cặp đó. Không có gì: hộp Thêm cho chọn ngôn ngữ, lưu xong bảng mở đúng cặp mới.
- [x] Hồ sơ đã gộp, ở Lưu trữ, đã xóa vĩnh viễn (sửa cách dịch vẫn lưu được); Wiki tắt; `lang.term` tắt; kho chỉ đọc.
- [x] 2.000 thuật ngữ: một lượt gọi lệnh, gõ ở ô tìm không mất ký tự; số câu SQL **của `m10_tr`** như khi có 20, `profile_get` gọi tối đa bốn lần. Ghi thời gian đo của lệnh với 2.000 thuật ngữ gắn 2.000 hồ sơ; quá 500 ms thì báo TL để mở phiếu đọc lô ở Wiki.
- [x] Doc gốc «vi-VN», bản dịch «en-US», thuật ngữ thêm bằng «vi», «en»: một cặp, một bảng.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter. Bộ thử của [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md) đạt, không sửa kỳ vọng.
- [x] Enter khi đang ghép Telex không gửi hộp; Esc đóng hộp, focus về nút đã mở.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, `pnpm` (lint, check, build), Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1156 đã duyệt Đạt.
- [ ] **Người kiểm:** thêm, duyệt, sửa một thuật ngữ trên app Windows. Cần Truyện bật mức Nâng cao của Đối chiếu bản dịch; app có chỗ bật từ [P-E04](P-E04-noi-bo-cong-cu.md).
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Chuẩn bị chương, gói ngữ cảnh; tab trong Soạn thảo, mục ở menu Thêm công cụ, Bảng lệnh, chuột phải ở vùng chọn; lối vào từ hồ sơ Wiki; chép tên về Wiki.

## Bàn giao

- **Đã đọc:** 16/16. Đọc thêm: bảng A28 (HTML), `Dropdown`, `Dialog`, `ContextMenu`, `LiveTimeline` (mẫu Hoàn tác, `op_id`), `commands.rs` của Wiki.
- **Đã xong:** năm lệnh `tr_term_*`; màn `translation-terms`, bản mẫu `translation-terms-sample`, hộp Thêm và Sửa, Hoàn tác, liên kết ở trang Truyện; danh sách ngôn ngữ dời sang `app/src/lib/text/languages.ts`.
- **Kiểm:** trên mã đã lấy main: Rust 3.063 ca lõi cùng các gói khác đạt (ba ca `p_c13_…` đỏ bằng root, đạt bằng người dùng thường), Node 496, Playwright 1.810 (30 ca của màn), fmt, Clippy, lệnh Python, pnpm check, lint, format, build. Playwright chạy bằng Chromium có sẵn của máy; sáu ca `progress` và tám ca `scrollbar` đỏ ở lượt đầu vì máy chủ dev cũ và đường dẫn trình duyệt, chạy lại đạt. Tám chỗ sửa sai tạm (không commit) đều làm ca tương ứng đỏ. Cầu mẫu không phải lõi: đường từ màn tới kho thật chờ Người kiểm.
- **Số đo** (debug, Linux, 3.000 hồ sơ): `tr_term_list` với 2.000 thuật ngữ gắn 2.000 hồ sơ khoảng 155 ms, bốn lượt `profile_get`; `tr_term_missing_list` khoảng 390 ms. Dưới 500 ms.

**Khác chữ của phiếu**

- `terms[]` có thêm `profile_id` đang lưu, để hộp Sửa không làm mất liên kết khi Wiki tắt, hồ sơ đã gộp hay đã xóa.
- `tr_term_list` không gọi `resolve` vì `redirected_from` đã đủ; `tr_term_status_set`, `tr_term_remove` trả `{ term_id }`.
- Đổi chữ sau khi lượt thêm hết giờ chờ mà lõi đã ghi: hộp báo mục đã lưu với nội dung cũ, không tạo mục thứ hai.

**Chỗ lệch bản sao** (A28 `1798123671-83e7`)

- Trang riêng, không phải tab; «Quay lại» thay «Quay lại vùng viết»; không có số đếm ở thanh trạng thái.
- Sửa mục đã duyệt hoặc từ chối: hộp và thông báo nói mục về Đề xuất.
- Bỏ «Xem trước khi bật…»: app chưa có trang đó. «Mở hồ sơ» mở trang hồ sơ của P-B47, không mở trong khung Tài liệu; kho chỉ đọc thì ⋯ mờ nên không có lệnh này.
- Số ở khối «Hồ sơ chưa có tên» chỉ hiện sau khi mở; dòng không kèm loại hồ sơ (lệnh không trả).
- Ô chọn hồ sơ không ghi tên Wiki; hồ sơ vừa chọn chưa có dòng «Wiki ghi…» (lệnh Wiki không trả vai của tên).
- Báo trùng gồm cả mục Từ chối. Kho chỉ đọc dùng câu chung của `ViewStateNotice`.

**Còn mở**

- `preview` của gói còn so đúng cả mã ngôn ngữ: phiếu nối gói ngữ cảnh.
- **Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Câu hỏi cho TL**

1. Cặp cùng ngôn ngữ (VI → VI): hộp Thêm đã chặn, lõi vẫn nhận. Giữ vậy?
2. Gắn mới vào hồ sơ ở Lưu trữ: lõi nhận, để Hoàn tác trả lại được liên kết cũ. Giữ vậy?
3. Truyện đã có một cặp thì hộp Thêm không cho chọn cặp khác, đúng dòng «Cặp khi chưa có thuật ngữ». Muốn thêm cặp thứ hai phải liên kết bản dịch trước. Có cần lối thêm cặp không?

**Đóng phiếu (TL, 29/12):** PR #1156 đã gộp vào `main` qua PR ghép #1201. TL trả lời: câu 1 giữ (hộp chặn, lõi vẫn nhận); câu 2 giữ, để Hoàn tác trả lại được liên kết; câu 3 giữ, muốn cặp khác thì liên kết bản dịch trước. Ba mục Nên sửa làm ở [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md).
