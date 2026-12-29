# P-B50 · Đối chiếu bản dịch trên kho thật

- **Tạo lúc** 2026-12-28 08:25 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo (đầu khung, menu ⋯ của bản chính); màn mẫu của [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md); phiếu nối Thuật ngữ và gói ngữ cảnh của [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md) (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md), lõi [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md), [P-M74](P-M74-luot-ra-ban-dich.md). Viết theo lệnh chủ dự án 28/12 08:21; nhận hai câu trả lời 28/12 08:12 ghi ở Bàn giao P-B86. Sửa 28/12 (TL) theo mô phỏng #979 và báo cáo 28/12 08:30, chủ dự án đồng ý 28/12 14:00: cho thêm một hàm đọc theo lô ở N4, thứ tự kiểm khi gửi lại, cách mở cạnh nhau, đầu khung khi bản dịch mở một mình, hoàn tác đổi nguồn. **Người kiểm** chờ [P-E04](P-E04-noi-bo-cong-cu.md) gộp.

- **Làn** B · **Bước** Đợt 3 (7F) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N3) · **Mô phỏng** #979 đã duyệt 28/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) (khung thật, «Sửa ở đây»); ([P-B56](P-B56-lenh-tauri-phien-ban.md) (lệnh `ver_list`), [P-B45](P-B45-lenh-tauri-doi-chieu-ban-dich.md), [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md), [P-M74](P-M74-luot-ra-ban-dich.md) đã gộp); **Mở khóa** phiếu nối Thuật ngữ và gói ngữ cảnh (dự kiến)

## Mục lục đọc

**16 mục · khoảng 4.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B50`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 21–62 | 21–62 | 222 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 62–107 | 62–107 | 143 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 21–80 | 21–80 | 281 |
| 4 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 81–169 | 81–169 | 342 |
| 5 | `crates/lilikan-core/src/modules/m10_tr/review.rs` | dòng 19–125 | 19–125 | 432 |
| 6 | `crates/lilikan-core/src/modules/m10_tr/types.rs` | dòng 52–112 | 52–112 | 241 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 598–676 | 598–676 | 290 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 66–130 | 66–130 | 279 |
| 9 | `src-tauri/src/translation.rs` | dòng 1–60 | 1–60 | 169 |
| 10 | `app/src/lib/features/translation/model.ts` | dòng 85–202 | 85–202 | 393 |
| 11 | `app/src/lib/features/translation/TranslationView.svelte` | dòng 32–170 | 32–170 | 554 |
| 12 | `app/src/lib/features/translation/CompareDialog.svelte` | dòng 1–150 | 1–150 | 463 |
| 13 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 505–613 | 505–613 | 513 |
| 14 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 341–352 | 341–352 | 139 |
| 15 | `crates/lilikan-core/src/foundation/n4_versions/mod.rs` | dòng 305–321 | 305–321 | 52 |
| 16 | `crates/lilikan-core/src/foundation/n4_versions/content.rs` | dòng 70–95 | 70–95 | 93 |

## Mục tiêu

Truyện «Mùa gió chướng» bật «Bản dịch song song». Đang viết Chương 12, tác giả mở menu ⋯, chọn «Đối chiếu bản dịch…», rồi «Tạo bản dịch…» sang English. Bản dịch trống mở cạnh bản gốc và gõ được ngay. Dịch xong, bấm «Đánh dấu đã rà»: đầu khung ghi «Đã rà với VI v1». Sửa tiếp Chương 12, lưu: đầu khung đổi thành «Cần rà · nguồn đã sửa sau lần dịch». Đóng app, mở lại: trạng thái còn nguyên.

## Bất biến

1. **Rà và đổi nguồn là hai việc.** Bản gốc vẫn ở phiên bản đã gắn thì «Đánh dấu đã rà» chỉ ghi lượt rà (`tr_review_record`); `reference` của liên kết không đổi. Bản gốc đã sang phiên bản khác, hoặc nguồn cũ mất, thì mới đổi nguồn (`tr_source_set`, `confirmed: true`) rồi ghi lượt rà.
2. **Rà đúng chữ đang thấy.** Trước khi rà, chữ chưa lưu ở khung đang sửa được lưu xong, rồi mới đọc mốc hai bên. Lõi trả `conflict.stale` thì đọc lại và hỏi lại, không tự rà mốc khác.
3. **Tạo bản dịch là một giao dịch.** Doc mới và liên kết nguồn cùng có hoặc cùng không. Không dùng lại bản thảo trống có sẵn: `ed_doc_create` với tên trống sẽ mở lại bản đó, có thể khác ngôn ngữ, nên không được ghép từ hai lệnh ở giao diện.
4. **Một quyền sửa.** Mọi chuyển quyền đi qua đường «Sửa ở đây» của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md); lưu bản gốc lỗi thì bản gốc giữ quyền.
5. **Trạng thái do lõi tính.** Giao diện không tự suy «Cần rà»; đọc lại sau mỗi lượt lưu, rà, đổi nguồn, hoàn tác.
6. **Không import mô-đun khác.** `m10_tr` chỉ gọi N2, N3, N4; chỉ `m10_tr` ghi `tr_*`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Tạo bản dịch khi cùng chỗ đã có bản thảo trống tiếng Việt không tên | Doc mới, đúng ngôn ngữ; bản thảo trống kia không đổi |
| 3 | Tạo bản dịch lỗi ở bước gắn nguồn | không có Doc nào được tạo |
| 4 | Gửi lại cùng `op_id`, kể cả khi nguồn của bản đó nay đã đổi | cùng `doc_id`, một liên kết hiệu lực, nguồn hiện tại giữ nguyên |
| 5 | Tạo xong mà lưu bản gốc lỗi | bản dịch mở chỉ đọc, bản gốc giữ quyền và chữ; lỗi hiện ở khung gốc |
| 6 | VI v1 sửa tiếp, rồi rà | `tr_review_record`, không gọi `tr_source_set`; `reference` như cũ |
| 7 | Mốc nguồn không đổi từ lúc gắn, chưa rà lần nào | hộp «đang gắn đúng bản hiện tại»; đồng ý thì «Đã rà» |
| 8 | Bản gốc đang viết ở VI v2, bản dịch gắn VI v1 | hộp hỏi đổi nguồn; đồng ý thì gắn VI v2 và có lượt rà |
| 9 | Như ca 8, đổi nguồn xong mà ghi lượt rà lỗi | «Khớp với VI v2», báo lỗi, bấm lại được; Hoàn tác đưa về VI v1 |
| 10 | Hoàn tác ca 6; hoàn tác ca 8 | về trạng thái trước; về nguồn VI v1, lượt rà cũ của VI v1 không theo nên có thể hiện «Cần rà» |
| 11 | Hoàn tác khi đã có lượt rà mới hơn | `conflict.state`; thông báo «Đã có lượt rà mới hơn», đọc lại |
| 12 | Đang gõ dở ở bản gốc rồi bấm «Đánh dấu đã rà»; đang ghép Telex | chữ được lưu trước, rà đúng mốc đó |
| 13 | Rà xong, sửa bản dịch | «Đã rà với VI v1 · bản dịch đã sửa sau lần rà»; rà lại được |
| 14 | Đánh dấu bản thảo cùng ngôn ngữ (`vi` và `vi-VN`) | chọn không được, nêu lý do; gọi thẳng lệnh thì `input.invalid` |
| 15 | Bản gốc ở Lưu trữ hoặc bị xóa vĩnh viễn; bản dịch ở Lưu trữ | bản dịch vẫn mở được một mình, đầu khung ghi «Thiếu bản nguồn», không có nút rà; bản dịch ở Lưu trữ không có trong danh sách |
| 16 | `lang.pair` tắt | menu không có lệnh; khung bản dịch đang mở vẫn đọc, sửa như bản thảo, không có dòng trạng thái; bốn lệnh ghi trả `module.off` |
| 17 | Kho chỉ đọc | xem danh sách, mở cạnh, đọc trạng thái được; tạo, gắn, rà mờ |
| 18 | Bản dịch đang mở ở khung hoặc tab khác | khung cũ đóng (lưu trước nếu đang sửa), bản dịch mở cạnh bản chính |
| 19 | Đủ ba khung; cửa sổ hẹp | theo `planFrame` và cách chồng khung sẵn có; khung bản chính không bị thay |
| 20 | Truyện có 1.000 bản thảo, 20 bản dịch của một Chương | hai lệnh đọc không gọi theo từng Doc; số câu SQL không tăng theo số bản |
| 21 | Đổi nguồn, khung khác đổi nguồn lần nữa, rồi Hoàn tác lượt đầu | không ghi; báo «Nguồn đã đổi ở nơi khác», đọc lại |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` (ba ca dùng mới, tách phần ghi của `set_source` để gọi trong giao dịch có sẵn) và bộ thử; `src-tauri/src/translation.rs`, `main.rs`, bộ thử adapter; kiểu và lệnh TS sinh lại; `app/src/lib/features/translation/`, phần Soạn thảo của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) (menu ⋯, đầu khung), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** ba dòng lệnh ở Hợp đồng (phiếu cho phép). `crates/lilikan-core/src/foundation/n4_versions/`: **chỉ** thêm một hàm đọc dòng đầu của nhiều phiên bản trong một câu SQL, giữ nguyên phép kiểm băm và giải nén sẵn có. Không migration, không sửa N2, N3.

## Hợp đồng

**Lệnh mới**

- `tr_translation_list` (`query`): `Req { context_id, source_doc_id }`. `Res { translations: [{ doc_id, title, first_line, language_tag, version: SourceVersion, revision_id, source: ActiveSource, source_saved_utc_ms }] }`. Mỗi Doc dịch một dòng, lấy **phiên bản đang viết** của nó, vì khung chỉ mở được bản đang viết. `source_saved_utc_ms` là giờ lưu của mốc nguồn mà trạng thái đang so (mốc của lượt rà, chưa rà thì mốc đã gắn), trống khi mốc mất. Bỏ Doc ở Lưu trữ. Xếp theo ngôn ngữ, tên, ID.
- `tr_draft_list` (`query`): `Req { context_id }`, `Res { drafts: [{ doc_id, title, first_line, language_tag }] }`: bản thảo đang dùng của ngữ cảnh, ở mọi Quyển, mà phiên bản đang viết chưa có nguồn hiệu lực; sửa gần nhất trước. Chỉ gọi khi mở hộp «Đánh dấu là bản dịch». `first_line` cắt như `lib_draft_list` nhưng đọc theo lô bằng hàm mới ở N4; vòng lặp của `lib_draft_list` đọc từng Doc, không chép theo.
- `tr_translation_create` (`mutation`): `Req { op_id, context_id, source_doc_id, source_revision_id, language_tag, title }`, `Res { doc_id, version_id, source_binding_id }`. Gọi `create_doc` của N3 (`doc_kind` prose, cùng Quyển với bản gốc, `op_id` là `doc_id`) rồi gắn nguồn trong cùng giao dịch. Quyển của bản gốc lấy bằng `COALESCE` giữa chỗ của Chương và chỗ của bản thảo, như `source.rs` dòng 97–104. **Thứ tự:** xét gửi lại **trước**, rồi mới kiểm `lang.pair`, ngôn ngữ khác bản gốc, mốc thuộc bản gốc. Gửi lại: đã có Doc của `op_id` và Doc đó có ít nhất một dòng `tr_sources` (còn hiệu lực hay không) thì trả kết quả cũ, không gắn lại, không so nguồn vì nguồn có thể đã đổi; khác ngữ cảnh hoặc ngôn ngữ, hay Doc không có dòng nào, thì `conflict.state`.

Hai lệnh `tr_review_record`, `tr_review_undo` đã có trong danh mục, gọi thẳng `record_review`, `undo_review`; phiếu này viết phần adapter. `tr_review_undo` không có `op_id`: `review_id` đã chỉ đúng một lượt, gửi lại không đổi gì thêm (ngoại lệ có chủ ý của quy tắc chung).

**Mở**

- Lệnh «Đối chiếu bản dịch…» ở menu ⋯ của bản chính, chỉ hiện khi `lang.pair` bật ở phạm vi của Doc (`cfg_scope_get`). Không dùng tab riêng của màn mẫu: bản dịch là một khung thật, nên đọc, sửa, tìm, lưu theo [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md). Mở bằng `planFrame`/`openFrame`; chỉ có một khung thì chuyển sang «Hai cột». Bản dịch đang mở ở chỗ khác thì `planFrame` trả `reveal`, trái ca 18: khi đó lưu và đóng khung cũ trước, rồi gọi `openFrame` cạnh bản chính. Lưu lỗi thì dừng, khung cũ ở lại. Không sửa `planFrame` chung.
- **Bản dịch vừa tạo** mở rồi nhận quyền sửa ngay, để viết được. Mở một bản dịch có sẵn thì chỉ đọc, bấm «Sửa ở đây» khi muốn sửa.
- Tên gửi khi tạo là tên của bản gốc; bản gốc chưa đặt tên thì gửi trống.
- Hộp tạo, hộp chọn, hộp đánh dấu dùng lại của [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md). Ô «Bản nguồn», «Mốc của bản gốc» là dropdown từ `ver_list`: đầu của mỗi phiên bản và các mốc ở `checkpoints`, không liệt kê từng lượt tự lưu. Mặc định là bản đang viết.
- Các hộp giữ `op_id` tới khi thành công hoặc đóng; đang gửi thì nút chính mờ; lỗi thì hộp ở lại, giữ lựa chọn.

**Đầu khung bản dịch** hiện khi trong cùng tab có bản gốc của nó ở khung Chính: dòng trạng thái và nút «Đánh dấu đã rà». Chữ và luật hiện nút lấy từ `model.ts`; `reviewed` nay là có `source.review`. «Nguồn đã có v2» so phiên bản đang viết của bản gốc với `source.version`. Bản dịch mở **một mình** (từ danh sách bản thảo) mà có nguồn hiệu lực thì đầu khung vẫn hiện dòng trạng thái, đọc từ `tr_source_list`, không có nút rà.

| Trường hợp | Câu trong hộp «Đánh dấu đã rà» |
|---|---|
| Mốc nguồn không đổi | {name} đang gắn đúng bản hiện tại của {next}. Đánh dấu đã rà? |
| Cùng phiên bản, có mốc mới | Đánh dấu {name} đã rà với {next}? Nguồn vẫn là {version}. |
| Khác phiên bản | Đổi nguồn của {name} từ {previous} sang {next}? (câu sẵn có) |
| Nguồn cũ mất | Gắn {name} với {next}? Bản nguồn cũ không còn nên không hoàn tác được. (câu sẵn có) |

- Hoàn tác lượt rà gọi `tr_review_undo`; hoàn tác đổi nguồn thì đọc `tr_source_list` trước: nguồn hiệu lực vẫn là `source_binding_id` vừa tạo mới gọi `tr_source_set` với nguồn cũ, vì lõi không tự kiểm chỗ này (ca 21). Câu thông báo như màn mẫu.
- Khác màn mẫu: «Cần rà» hiện sau lượt lưu kế tiếp của bản gốc, không hiện theo từng phím (Bất biến 5).
- Màn mẫu `#/p/translation` vẫn chạy; ca của [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md) chỉ đổi khi câu ở bảng trên đổi.
- Tạo, gắn và rà xong thì nhớ như một lần đã ghi, để rời Soạn thảo có lượt sao lưu tự động (`note_saved`).

## Miền hỗ trợ

- Trong miền: 1.000 bản thảo mỗi Truyện, 20 bản dịch mỗi Chương; cửa sổ từ 840 px; Telex, VNI; MHT-02, MHT-04, MHT-05, MHT-06.
- Ngoài miền: mở phiên bản dịch cũ trong khung (chờ phiếu nối cột Phiên bản); nguồn ngoài (`external`); bản dịch ở nhánh phụ; bản dịch ở Truyện khác với bản gốc.

## Tiến độ

- [ ] Kế hoạch: bất biến → ca đỏ
- [x] Ba ca dùng, năm lệnh, bộ thử lõi và adapter
- [ ] Ca đỏ của giao diện trên cầu mẫu
- [ ] Nối menu, khung, hộp, trạng thái
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Hai mươi mốt ca của Bảng ca đạt; ca 2–4, 6, 14–16, 20 có ở bộ thử lõi hoặc adapter; ca 2, 3, 6, 8 đỏ trước khi sửa.
- [ ] Năm lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [ ] Bộ thử của P-M25, P-M74, P-B45, P-B86, P-B95 đạt, không nới kỳ vọng ngoài câu chữ ở Hợp đồng.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, `pnpm` (lint, check, build), Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** tạo, dịch, rà một Chương trên app Windows. Cần Truyện đã bật «Bản dịch song song»; app có chỗ bật từ [P-E04](P-E04-noi-bo-cong-cu.md).

## Không làm

Thuật ngữ bản dịch (A28) và gói ngữ cảnh của [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md); ánh xạ cảnh, cuộn đồng bộ; «Xem thay đổi nguồn»; việc Cần xử lý `tr_review_needed`; số lượt rà bị bỏ khi nhập gói (phiếu nối nhập gói); đổi ngôn ngữ của Doc.

## Bàn giao

**Trạng thái:** đang làm. Phần Rust xong. **Chưa viết dòng nào ở `app/`** ngoài tệp sinh. Phiên thứ hai chỉ lấy `main` vào nhánh và chốt cách nối dưới đây, dừng khi ngữ cảnh đã khoảng 240k (mốc 150k). Đã đọc 16/16.

**Đã có:** N4 `first_lines`; `m10_tr` có `create_translation`, `list_translations`, `list_unlinked_drafts`, `bind_source`; năm lệnh ở adapter; `m10_tr/tests/create.rs`, `src-tauri/src/tests/translation.rs`. Ca 2, 3, 4, 14 đỏ trên bản thử.

**Cách nối, chia hai phần làm riêng được**

1. *Cầu, bản mẫu, `model.ts`:*
   - `WritingCommands`, `TAURI_COMMANDS`: bảy lệnh `tr_*` và `ver_list`.
   - Bản mẫu: mỗi Doc mới có một phiên bản và không có ngôn ngữ; `lang.pair` luôn tắt, cần tham số bật.
   - Bỏ `reviewed`, dùng `source.review`. Giờ của mốc đang so lấy ở `source_saved_utc_ms`, vì mốc đó có thể không có trong `ver_list`.
   - `Original.versions` xếp bản đang viết (chứa `working_revision_id`) ở cuối; `currentPoint` và «Nguồn đã có v2» dựa vào thứ tự này.
2. *`StudioPage`:*
   - Mở: `activateTab` tab của bản chính, rồi `StudioTabs.requestFrame`. Bản vừa tạo thì xin `takeEdit` **sau** khi khung đã có, kể cả khi qua hộp «không đủ chỗ»; nhờ vậy ca 5 tự thành khung chỉ đọc.
   - Ca 18: khung ở tab khác thì `handover.close(closeFrame)` trước; cùng tab thì chỉ hiện ra.
   - Dòng trạng thái là snippet **ngoài** `<header>` của `DocFrame`, vì khung đơn ẩn header.
   - `DocPane` chưa báo ra ngoài khi lưu xong; cần thêm `onsaved` để đọc lại trạng thái.
   - Bản thảo ở Thư viện: ID phạm vi lấy từ `libShelfList().library_id`.
   - Gắn bản thảo cần ID phiên bản: đọc `ver_list` của bản thảo.
   - `tr_draft_list` chỉ gọi khi mở hộp gắn, nên bước chọn có một nút «Đánh dấu là bản dịch…»; phải bỏ bản gốc khỏi danh sách.

**Câu hỏi cho TL**

1. Giao diện cần ngôn ngữ của bản gốc («VI v1», chặn cùng ngôn ngữ) nhưng chỉ có ở `lib_chapter_stages_get` (Chương), chưa có cho Bản thảo. Đề xuất thêm `source_language_tag` vào `Res` của `tr_translation_list`.
2. Hai phiên đều chạm mốc 150k. Tách phiếu theo hai phần trên?
3. Hoàn tác lượt rà không đổi nguồn, nên câu «Đã đặt lại nguồn cũ của…» sai. Đề xuất «Đã bỏ lượt rà của {name}.»
4. Cho N2 `lib_draft_list` dùng `first_lines` ở phiếu sau để bỏ bản chép `first_text`?

**Máy phiên này:** Playwright chưa chạy; mạng chặn tải Chromium đúng bản, có sẵn `/opt/pw-browsers/chromium`.

**Chạm** #1156 ở `src-tauri/src/translation.rs`: bên gộp sau lấy main.

**Tiêu hao:** hai phiên; % hạn mức không đo được; ngữ cảnh cao nhất khoảng 240k.
