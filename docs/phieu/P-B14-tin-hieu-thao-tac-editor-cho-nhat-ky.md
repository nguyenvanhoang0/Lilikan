# P-B14 · Tín hiệu thao tác editor cho nhật ký

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md) · **Mở khóa** —

## Mục tiêu

Nhật ký (17 §6.6) xác định phiên viết, đo viết tích cực, cụm gõ và số đếm từ **từng thao tác đã chốt** của editor, không suy từ sự kiện lưu. Tách từ P-B12 ngày 07/12 sau duyệt vòng 1 PR #86: C1 (gõ nhiều lần trong một nhịp lưu thì 0 quãng) và câu hỏi B12-Q2/Q3 (số đếm, phạm vi khi chưa có bộ đếm); phiên viết thêm vào sau duyệt vòng 2 (B12-Q7), vì N6 gắn việc mở phiên viết với ghi dòng đếm. Hợp đồng chốt 08/12.

## Đọc

- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2, khối "Dấu thao tác cho nhật ký"; `lenh_nen_v0.toml` mục `cfg_activity_mark`
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6, khối "Dấu thao tác và quy tắc đếm bản 1" (bất biến 1–7) và các quyết định 05/12; §5.2 bất biến kết phiên 2, 6
- `danh_muc_ma.toml` `[n6.journal] txn_kind`; `tham_so_mac_dinh.toml` `[phien]`
- P-B12 Bàn giao (bộ ghi ở adapter, lọc `op_id`), P-C03 Bàn giao (`record_edit`, C03-6)
- Mã: `session_recorder` (N6), `src-tauri/src/journal.rs`, `src-tauri/src/editor.rs`, `app/src/lib/workspace/` (vòng lưu, phiên viết), editor Tiptap (P-B04)

## Quyết định 08/12 sau duyệt vòng 1 (PR #93)

- **C1:** phân loại theo siêu dữ liệu giao dịch (17 §6.6 bất biến 2), không so chuỗi.
- **C2:** `age_ms` tính tại từng lượt gọi IPC; gửi lại cùng `op_id` chỉ khác `age_ms` (Hợp đồng §2).
- **C3:** adapter nhớ mọi `op_id` của `cfg_activity_mark` trong lần mở kho.
- **C4, C5, B14-Q1:** cửa sổ `[phien] cua_so_sap_xep` (30 giây) cho dấu, hoạt động, tick; tín hiệu vòng đời đi thẳng; kẹp theo đơn điệu, `clock_changed` đặt lại sàn UTC (bất biến 8).
- **B14-Q2:** đích lô từ `revision_id`. **Q3:** nhận U+2019; thêm ca `l’eau` (1/0). **Q4:** Enter là `typing`, dấu phân cảnh và đổi kiểu khối bằng lệnh không cho dấu. **Q5:** trong cổng đóng gửi dấu một lượt, chờ tối đa `cho_ket_qua_toi_da`, hết hạn bỏ (17 §5.2 bất biến 5).
- Vòng 2 xét C1–C5 và ca cho từng câu trả lời; làm luôn hai mục Nên sửa (ca kết hợp hai lượt lưu, IPC chậm, chuyển Doc; câu "25 giây" ở Bàn giao).

## Quyết định 08/12 sau duyệt vòng 2 (PR #93)

- **C4b, R2-01:** ranh giới là mục của dòng sắp xếp tại mốc đơn điệu của tick phát hiện; dấu xếp theo mốc của chính nó; mọi ranh giới đặt lại sàn UTC, lý do chốt tách khỏi đổi miền UTC (17 §6.6 bất biến 8, làm rõ (a), (b)).
- **B14-Q6:** chỉ mở/đóng kho đi thẳng; thiết lập ghi đổi khi chuyển Doc vào dòng sắp xếp (làm rõ (c)).
- **B14-Q7:** giữ việc adapter ghi nhận revision mở và lưu cho v0; API đọc đích revision chỉ làm khi có đường tạo revision khác cần gửi dấu.
- **Hoàn tác cấu trúc:** hoàn tác/làm lại chỉ gỡ hay chèn dấu phân cảnh, đổi kiểu khối thì không cho dấu (bất biến 9).
- **Vòng 3 là vòng cuối trước Dừng vá**, chỉ xét C4b, R2-01 và ca cho Q6, bất biến 9. Làm luôn mục Nên sửa (gửi lại cùng mã khi đồng hồ đã tiến: chỉ `age_ms` tăng).

## Quyết định 08/12 sau duyệt vòng 3 (PR #93, Dừng vá)

- C4b, R2-01 đã sửa. R3-01 (đổi múi giờ giữa lượt lưu) là vòng thứ ba lộ thêm một kiểu đổi đồng hồ; hướng: thiết kế lại phần quy mốc theo **miền đồng hồ** (17 §6.6 bất biến 10): mốc neo `(đơn điệu, UTC, độ lệch)` mở tại tick phát hiện thay đổi; dấu lấy giờ lịch từ mốc neo của nó; mỗi mốc neo là một ranh giới.
- **Vòng 4** chỉ xét bất biến 10 và bảng ca chung (10 ô); các ca đã đạt giữ làm hồi quy. Còn Chặn trong phần quy mốc thì chủ dự án thu hẹp miền (K1) theo đúng kiểu đổi đồng hồ còn lỗi và gộp.

## Phạm vi sửa

- `crates/lilikan-core/src/foundation/n6_framework/session_recorder/` (chỉ thêm kiểu `CfgActivityMarkReq`, `CfgActivityMarkRes`, dấu và ánh xạ `txn_kind`; không đổi quy tắc ghi)
- `src-tauri/src/` (lệnh `cfg_activity_mark`, quy đổi mốc, chống trùng `op_id`)
- `app/src/lib/editor/`, `app/src/lib/workspace/`, `app/tests/`, kiểu TS sinh lại
- Bộ đếm tiếng ở `app/src/lib/editor/` (TypeScript) kèm tệp ca mẫu `app/src/lib/editor/word-count-cases.json`

## Tiến độ

- [x] Viết ca trước: bảng ca đếm tiếng (mục Nghiệm thu) và ca C1 của duyệt #86, đỏ với mã hiện có
- [x] Bộ đếm tiếng theo 17 §6.6 bất biến 3–4
- [x] Editor sinh một dấu cho mỗi giao dịch đã chốt sau IME, phân loại theo bất biến 2
- [x] Vòng lưu gom dấu theo lượt lưu, gửi `cfg_activity_mark` sau khi lượt lưu thành công; bỏ dấu khi tác giả bỏ phần chưa lưu
- [x] Lệnh `cfg_activity_mark` ở adapter: quy mốc theo `age_ms`, kẹp thứ tự, chống trùng `op_id`, gọi `record_edit`

## Nghiệm thu

- [x] C1 của duyệt #86: gõ hai lượt trong một nhịp lưu ở mỗi Doc (M8 tắt) → mỗi Doc có quãng viết đúng `cap_thao_tac_tich_cuc`, có phiên viết
- [x] Gõ năm phím cách nhau 1 giây rồi dừng → một cụm gõ; dừng 6 giây rồi gõ tiếp → cụm mới (`cum_go`)
- [x] Dán và hoàn tác ghi dòng đếm với `txn_kind` đúng, không tạo cặp viết tích cực (17 §6.6: cặp bản 1 gồm gõ và xóa)
- [x] Bảng ca đếm tiếng (tối thiểu): gõ "Xin" (1/0); gõ thêm "h" thành "Xinh" (0/0); gõ " chào" (1/0); xóa "chào" (0/1); dán "Hà Nội, 2026" (2/0, bỏ chuỗi số); gõ "anh-em" (2/0, tách gạch nối); "l'eau" (1/0); thay vùng chọn "mèo" bằng "chó" (0/0); NFD "Việt" cho cùng kết quả NFC; tiếng có chữ số "B52" (1/0)
- [x] Lượt lưu lỗi rồi thành công ở lượt sau: dấu được gửi đúng một lần, kèm `revision_id` của lượt thành công; tác giả bỏ phần chưa lưu thì không gửi
- [x] Gửi lại `cfg_activity_mark` cùng `op_id`: không tăng dòng đếm, không đổi quãng
- [x] Gõ trong lúc IME đang soạn không sinh dấu; chốt IME sinh một dấu `typing`
- [x] Không có dòng `act_counts` nào khi không có thao tác (không ghi giữ chỗ)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; mọi giao dịch Tiptap của P-B04; IPC chậm hoặc lỗi theo vòng lưu.
- Ngoài miền: đếm ký tự UAX #29 và từ ước tính (bản quy tắc sau); nguồn dán nội bộ/ngoài; văn bản trộn ngôn ngữ ngoài chữ Latinh có dấu.

## Không làm

Không đổi vòng đời phiên sử dụng, khoảng chưa đo, ranh giới đồng hồ (P-B12). Không đổi quy tắc ghi của N6, không thêm thiết lập phạm vi `all`.

## Bàn giao

- Commit (sau rebase lên `main` có #96): `d068f8f` nhận phiếu; `bfa4868` ca trước (đỏ); `611dc24` bộ đếm tiếng; `bac40db` lệnh `cfg_activity_mark` ở adapter; `55a0f0f` editor sinh dấu; `011b88a` vòng lưu gom và gửi dấu; `10ba747` tách luồng nhật ký sang `journal/worker.rs`. Vòng 2: `375f909` adapter (C3, C4, C5, B14-Q1, B14-Q2); `19f4924` giao diện (C1, C2, B14-Q3, B14-Q4, B14-Q5). Vòng 3: `bfaba36` adapter (R2-01, C4b, B14-Q6); `ded6b78` giao diện (bất biến 9, ca Nên sửa). Vòng 4: `8f04996` adapter (R3-01, bất biến 10).
- Đã xong:
  - **Kiểu N6** (`session_recorder/activity_mark.rs`): `CfgActivityMarkReq { op_id, doc_id, revision_id, marks }`, `ActivityMark { kind, age_ms, added, removed }`, `CfgActivityMarkRes { accepted }`; `TransactionKind` thêm serde/ts-rs, mã theo `[n6.journal] txn_kind`. Quy tắc ghi của N6 không đổi.
  - **Bộ đếm tiếng** (`app/src/lib/editor/word-count.ts`, ca mẫu `word-count-cases.json`): tiếng theo bất biến 3 (L, M, chữ số, nháy đơn U+0027 hoặc U+2019 giữa hai chữ cái; bỏ chuỗi chỉ gồm số; NFC); số thêm/bỏ theo đổi ròng của vùng chạm (bất biến 4): vùng đổi là phần giữa phần đầu/cuối chung, tiếng chạm biên vùng được tính.
  - **Dấu ở editor** (`activity-marks.ts`, `create-editor.ts`): mỗi giao dịch đổi văn bản cho một dấu `{ kind, at = performance.now(), added, removed }`; đang soạn IME thì không sinh dấu, chốt IME (giao dịch cuối hoặc `compositionend`) sinh một dấu `typing`; nạp lại nội dung không cho dấu. Phân loại theo siêu dữ liệu giao dịch, không so chuỗi (bất biến 2, vòng 2): giao dịch lịch sử → `undo`, trừ khi mọi bước chỉ gỡ hay chèn dấu phân cảnh hoặc đổi kiểu khối, không bỏ hay chèn chữ (bất biến 9, vòng 3) thì không có dấu; `uiEvent` `paste`/`drop` → `paste`; `uiEvent` `cut`, hoặc ý định của sự kiện nhập gần nhất là xóa (phím Backspace/Delete, `beforeinput` kiểu `delete*`) → `delete`; giao dịch mang `STRUCTURAL_META` (chèn dấu phân cảnh, đổi kiểu khối bằng lệnh) → không có dấu; còn lại (gõ, gõ đè vùng chọn, Enter) → `typing`. Dấu đi cùng nội dung qua `onChange(content, marks)`.
  - **Vòng lưu** (`autosave.ts`, `writing-session.ts`): dấu gom vào lượt lưu chứa nội dung của chúng; chỉ khi lượt đó thành công với revision mới mới gọi `cfg_activity_mark` (`age_ms` tính tại từng lượt gọi IPC; gửi lại cùng `op_id` tối đa `[luu] gui_lai_toi_da`, chỉ khác `age_ms`; các lô gửi lần lượt theo một chuỗi của cửa sổ, qua các lần đổi Doc; cổng đóng cửa sổ chờ chuỗi đó tối đa `[luu] cho_ket_qua_toi_da` và không gửi lại khi đang đóng); lượt lỗi không gửi lại được trả dấu về phần chưa lưu; `dispose` (bỏ phần chưa lưu) bỏ dấu.
  - **Adapter** (`src-tauri/src/activity.rs`, `journal.rs`, `journal/worker.rs`): lệnh `cfg_activity_mark`; đích (Doc, nhánh, `version_id`) lấy từ `revision_id` của lô: adapter ghi nhận revision của mọi `ed_doc_open` khung chính và mọi `ed_doc_save` tạo revision mới trong lần mở kho (revision mới cùng đích với `expected_rev`); revision không biết hoặc thuộc Doc khác `doc_id` thì bỏ lô, trả `accepted: false`; phạm vi `story` nếu Doc thuộc Truyện, còn lại `standalone` (bất biến 6); cờ ghi hiệu lực của Doc như các tín hiệu khác; nhớ mọi `op_id` đã nhận trong lần mở kho. Mốc dấu = mốc nhận − `age_ms` theo đồng hồ đơn điệu; giờ lịch (UTC, độ lệch múi giờ) lấy từ mốc neo miền đồng hồ của mốc đó (vòng 4); mỗi dấu một lần `record_edit`.
  - **Thứ tự mốc ở luồng nhật ký** (17 §6.6 bất biến 8, làm rõ (a)–(c), vòng 2–3): dấu, hoạt động, nhịp, đổi Doc (kèm thiết lập ghi của Doc mới) và ranh giới được giữ trong cửa sổ giữ mốc `[phien] cua_so_sap_xep` (30 giây, tính so với quan sát mới nhất), xếp theo mốc đơn điệu rồi phát cho bộ ghi. Đây là cửa sổ giữ mốc, không phải tuổi tối đa của dấu: lô dấu có thể tới muộn hơn (vòng lưu chờ và gửi lại nhiều lần, mỗi lần tới 15 giây, cộng hàng đợi dấu), khi đó dấu có mốc sớm hơn mốc đã phát cuối được kẹp vào mốc đó (sai lệch đã công bố). Chỉ mở kho (kèm thiết lập ghi lúc mở) và đóng kho đi thẳng: phát ngay sau khi xả các mục giữ có mốc sớm hơn. Ranh giới ngủ máy, đổi đồng hồ vẫn phát hiện bằng cách so hai mốc trực tiếp liên tiếp như P-B12, nhưng là một mục của cửa sổ tại mốc đơn điệu của quan sát phát hiện: dấu tới muộn xếp trước hay sau nó theo mốc của chính dấu, dấu rơi trước ranh giới lấy giờ lịch theo miền đồng hồ trước ranh giới. Khi phát, ranh giới chốt phiên với lý do của nó (`sleep` ưu tiên).
  - **Miền đồng hồ** (17 §6.6 bất biến 10, vòng 4): luồng nhật ký giữ các mốc neo `(đơn điệu, UTC, độ lệch múi giờ)`. Quan sát mở kho là mốc neo đầu; quan sát phát hiện ngủ máy (khoảng đơn điệu quá `nhip_quan_sat + lech_ranh_gioi`), đổi UTC (lệch quá `lech_ranh_gioi`) hoặc đổi riêng múi giờ mở mốc neo mới và đặt ranh giới (`sleep` hoặc `clock_changed`) tại mốc đơn điệu của nó. Mọi dấu và tín hiệu lấy UTC = UTC neo + (đơn điệu − đơn điệu neo) và độ lệch của mốc neo cuối cùng bắt đầu không muộn hơn mốc đơn điệu của nó, không theo lúc nhận. Sai lệch công bố: tối đa một `nhip_quan_sat` quanh mỗi mốc neo (đổi đồng hồ chỉ thấy ở quan sát kế tiếp), trong một miền thì UTC suy ra lệch đồng hồ thật dưới `lech_ranh_gioi`. Mốc neo mà mốc neo kế bắt đầu trước mốc đã phát cuối quá `cua_so_sap_xep` được bỏ. Tiến trình bị ngắt thì mất tối đa phần đang giữ.
- Đỏ trước khi sửa:
  - `cargo test -q -p lilikan activity` trên mã `main` với bốn ca qua IPC (hai ca dùng ký hiệu mới chưa biên dịch được nên tách ra): 3 hỏng (`cfg_activity_mark` chưa có), 1 đạt (`no_marks_leave_no_count_rows`).
  - `node --test src/lib/editor/word-count.test.js`: 15/15 hỏng (chưa có `word-count.ts`).
- Bộ thử theo nghiệm thu:
  - C1 #86: `two_edits_in_one_save_give_each_doc_a_span_and_a_writing_session` (M8 tắt, hai Doc, mỗi Doc một lượt lưu với hai dấu → 1 phiên viết, 1 phiên sử dụng, 2 quãng mỗi Doc 200 ms ≤ `cap_thao_tac_tich_cuc`, dòng đếm `story`).
  - Cụm gõ: `five_keys_a_second_apart_make_one_typing_burst` (mốc quy bằng `place_mark` của adapter, cụm do `record_edit` trả: 4 cặp 1 giây, dừng 6 giây thì cụm mới).
  - Dán và hoàn tác: `paste_and_undo_count_without_active_pairs` (0 quãng; dòng `paste` 4/0, `undo` 0/2).
  - Bảng ca đếm tiếng: `word-count.test.js` (11 ca của bảng, gồm NFD, cộng ca gõ từng phím, NFC/NFD toàn văn, xóa khoảng trắng giữa hai tiếng).
  - Lượt lưu lỗi rồi thành công: `autosave.test.js` "marks go out once, with the revision of the save that finally succeeds", "marks of content the author discards are never sent", "a save that keeps the revision sends no marks"; `writing-session.test.js` "marks of a successful save are sent with its revision and resent unchanged".
  - Gửi lại cùng `op_id`: `resending_the_same_marks_changes_nothing`.
  - IME: `editor.spec.js` "an IME composition gives no mark until it commits, then one typing mark"; phân loại: "each committed transaction gives one mark of the right kind" (gõ, thay vùng chọn 0/0, xóa, dán 2/0, hoàn tác, làm lại, định dạng không có dấu).
  - Không ghi giữ chỗ: `no_marks_leave_no_count_rows` (kèm: lô có `revision_id` của Doc khác trả `accepted: false`).
  - Thứ tự mốc: `marks_older_than_the_save_and_the_tick_keep_their_own_times` (nhịp 3 s, lưu 6 s, dấu ở 0 và 4 s đến lúc 6,1 s → 1 phiên `closed`, quãng 4.000 ms bắt đầu đúng mốc của dấu đầu).
  - N6: `transaction_kind_codes_match_the_catalog`.
- Kiểm đã chạy (cục bộ, Linux):
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (lõi 321, adapter 42, danh mục lỗi 1); kiểu TS sinh lại và `bridge/gen/commands.ts` (`python3 tools/gen_ts.py`) đã commit.
  - `kiem_tra.py` 1871/0, `kiem_hop_dong.py` 212/0, `check_boundaries.py` 159/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt, `test_bundled_sqlite.py` đạt, `test_generated_commands.mjs` 5/5.
  - `pnpm run check`, `pnpm run lint`, `pnpm run format:check`; `node --test` 60/60; Playwright cả bộ 125/125 (Chromium cài sẵn của máy, qua tệp cấu hình tạm chỉ đường dẫn trình duyệt, không commit).
- CI: PR [#93](https://github.com/nguyenvanhoang0/Lilikan/pull/93) đạt 5/5 trên Linux và Windows tại `458f4a4`: [run 47959707813](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47959707813). Commit sau đó chỉ sửa tệp phiếu. Vòng 2: đạt 5/5 trên Linux và Windows tại `e8cd5ed`: [run 47967794335](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47967794335); commit sau đó chỉ sửa tệp phiếu. Vòng 3: đạt 5/5 trên Linux và Windows tại `a7db928`: [run 47972731233](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47972731233); commit sau đó chỉ sửa tệp phiếu. Vòng 4: đạt 5/5 trên Linux và Windows tại `d420d86`: [run 47978517643](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47978517643); commit sau đó chỉ sửa tệp phiếu.
- Ngoài phạm vi sửa, có lý do:
  - `app/src/lib/bridge/commands.ts`, `sample-commands.ts`: thêm `cfgActivityMark` vào `WritingCommands` (bản mẫu nhận rồi bỏ) để phiên viết gọi lệnh qua bridge như các lệnh khác.
  - `app/src/app/StudioPage.svelte`: chuyển dấu từ `DocEditor` sang `session.change` (hai dòng).
  - `app/src/lib/bridge/gen/commands.ts`: tệp sinh, đổi khi ts-rs có kiểu.
- **Vòng 2 (duyệt vòng 1 #93, quyết định 08/12).** Rebase lên `main` có #94, không xung đột.
  - Bất biến phải giữ: (1) mỗi giao dịch đã chốt cho đúng một dấu, loại lấy từ siêu dữ liệu giao dịch và sự kiện nhập, lệnh cấu trúc không cho dấu; (2) mốc của dấu là mốc thao tác: `age_ms` đo tới đúng lượt gọi IPC mang nó; (3) một lô chỉ được chuyển cho bộ ghi một lần trong lần mở kho, dù lượt gửi lại tới sau lô mới hơn; (4) bộ ghi nhận mốc theo thứ tự đơn điệu, dấu tới muộn không làm mốc lùi, mốc sau `clock_changed` theo miền đồng hồ mới; (5) khoảng chưa đo của phạm vi tắt ghi bền ngay từ lúc mở kho, không chờ cửa sổ; (6) đích của lô là Doc và nhánh của revision đã gửi; (7) đóng cửa sổ chờ dấu tối đa `cho_ket_qua_toi_da`, lỗi nhật ký không chặn đóng.
  - Đỏ trước khi sửa (mã `0f558d3`): `cargo test -q -p lilikan --bin lilikan tests::activity` 6 đạt, 4 hỏng: `resending_an_older_batch_after_a_newer_one_changes_nothing` (C3: tổng `added` 3, cần 2), `marks_after_the_clock_goes_back_keep_the_new_clock` (C4: `start_utc_ms` lệch đúng 3.593.600 ms về miền cũ), `a_disabled_scope_at_open_is_durable_before_close` (C5: 0 dòng `act_unmeasured`, cần 1), `marks_for_an_unknown_revision_are_dropped` (B14-Q2: `accepted: true`, cần `false`). Playwright `editor.spec.js` 2 hỏng: "typing over a selection that keeps its first letter is typing" (C1: `delete`, cần `typing`), "enter is typing, scene breaks and block types give no mark" (B14-Q4: dấu phân cảnh cho `typing` 0/0). `node --test word-count.test.js` 1 hỏng (B14-Q3: `l’eau`). `node --test writing-session.test.js` 2 hỏng: "mark ages are taken at each IPC call, in order across saves and a doc switch" (C2: `age_ms` 1.500, cần 5.000), "closing sends pending marks once and waits for them at most cho_ket_qua_toi_da" (B14-Q5: đóng xong trước khi dấu có kết quả).
  - Ca thêm cho mục Nên sửa: `late_marks_of_the_previous_doc_keep_their_times_after_a_doc_switch` (adapter: lô của Doc A tới sau khi mở Doc B, mỗi Doc một quãng đúng khoảng giữa hai dấu, một phiên viết); ca Node C2 ở trên gồm hai lượt lưu, IPC chậm và chuyển Doc; ca C5 kiểm khoảng chưa đo sau nhịp đầu khi ngắt kênh, không gọi `close`.
  - Sửa ca cũ: `five_keys_a_second_apart_make_one_typing_burst` dùng `Floor` mới của `place_mark`; "marks of a successful save are sent with its revision and resent unchanged" so lượt gửi lại bỏ `age_ms`; bỏ `isPureDeletion` (không còn dùng).
  - Kiểm đã chạy ở `9b05baa` (cục bộ, Linux): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (lõi 321, adapter 47, danh mục lỗi 1); `kiem_tra.py` 1872/0, `kiem_hop_dong.py` 212/0, `check_boundaries.py` 159/0, `check_generated_ts.py` đạt, `test_generated_ts.py` 10/10, `test_bundled_sqlite.py` đạt, `test_generated_commands.mjs` 5/5; `pnpm run check`, `lint`, `format:check`; `node --test` 63/63; Playwright 127/127 (Chromium cài sẵn qua tệp cấu hình tạm, không commit).
- **Vòng 3 (duyệt vòng 2 #93, quyết định 08/12 sau vòng 2).** Rebase lên `main` có #95, không xung đột.
  - Bất biến phải giữ: (1) không cặp viết tích cực nào nối qua ranh giới ngủ hay đổi đồng hồ, kể cả khi hai dấu ở hai phía tới trong cùng một lô; số đếm vẫn đủ; (2) mốc UTC sau mọi ranh giới thuộc miền đồng hồ mới, lý do chốt phiên không đổi (`sleep` ưu tiên); (3) chỉ mở kho và đóng kho đi thẳng, đổi Doc và thiết lập ghi của Doc mới xếp theo mốc, nên dấu của Doc trước tới trong cửa sổ giữ mốc thật; (4) hoàn tác, làm lại chỉ đổi cấu trúc không cho dấu, hoàn tác đổi chữ hoặc tách/gộp khối vẫn cho `undo`; (5) gửi lại cùng `op_id` chỉ khác `age_ms`, tăng đúng thời gian đã trôi.
  - Đỏ trước khi sửa (mã `94f20ed`): `cargo test -q -p lilikan --bin lilikan tests::activity` 11 đạt, 3 hỏng: `a_batch_across_a_sleep_boundary_makes_no_span_over_it` (R2-01: 1 quãng nối qua ranh giới, cần 0), `marks_after_waking_with_the_clock_back_keep_the_new_clock` (C4b: `start_utc_ms` lệch 3.589.900 ms về miền cũ), `late_marks_keep_their_times_after_switching_to_a_disabled_doc` (B14-Q6: 0 ms đo được vì dấu bị kẹp vào mốc đổi Doc, cần 1.000). Playwright `editor.spec.js` "undoing a structure-only change gives no mark" hỏng (Ctrl+Z gỡ dấu phân cảnh cho `undo` 0/0, cần 0 dấu).
  - Ca Nên sửa: `writing-session.test.js` "a resend after the clock moved changes only the ages, by the elapsed time" (lượt đầu lỗi có thể thử sau 700 ms: cùng mã, Doc, revision, thứ tự, số đếm; tuổi 1.500/500 → 2.200/1.200). Ca này đạt ngay trên mã vòng 2 (bản sửa C2), thêm để khóa hành vi.
  - Sửa ca cũ: `five_keys_a_second_apart_make_one_typing_burst` truyền sàn đơn điệu cho `place_mark` (sàn UTC giờ áp lúc phát).
  - Kiểm đã chạy ở `9e76da7` (cục bộ, Linux): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (lõi 321, adapter 50, danh mục lỗi 1); `kiem_tra.py` 1872/0, `kiem_hop_dong.py` 212/0, `check_boundaries.py` 159/0, `check_generated_ts.py` đạt, `test_generated_ts.py` 10/10, `test_bundled_sqlite.py` đạt, `test_generated_commands.mjs` 5/5; `pnpm run check`, `lint`, `format:check`; `node --test` 64/64; Playwright 128/128 (Chromium cài sẵn qua tệp cấu hình tạm, không commit).
- **Vòng 4 (duyệt vòng 3 #93, quyết định 08/12 sau vòng 3, Dừng vá).** Rebase lên `main` có #96 (bất biến 10 trong 17 §6.6), không xung đột.
  - Bất biến phải giữ: (1) giờ lịch của mọi dấu và tín hiệu suy từ mốc neo chứa mốc đơn điệu của nó, không từ lúc nhận; (2) đổi UTC tới, lùi, ngủ máy, ngủ kèm đổi UTC, đổi riêng múi giờ đều mở mốc neo mới và là ranh giới của dòng sắp xếp; (3) không cặp viết tích cực nào nối qua đầu một mốc neo, dòng đếm theo ngày của từng dấu theo miền của nó, dù lô có dấu một phía hay hai phía ranh giới; (4) mốc neo bị bỏ chỉ khi không dấu hợp lệ nào còn rơi vào nó (cũ hơn `cua_so_sap_xep` so với mốc đã phát cuối).
  - Đỏ trước khi sửa (mã vòng 3 sau rebase, có bảng ca): `cargo test -q -p lilikan --bin lilikan tests::activity::clock_domains` 4 đạt, 1 hỏng: `clock_domains_time_zone_only` (lô hai phía: dòng đếm `[("2026-12-14", 2)]`, cần `[("2026-12-14", 1), ("2026-12-15", 1)]`, tức R3-01).
  - Bảng ca (`tests/activity.rs`, `clock_case`): {`clock_domains_utc_forward`, `_utc_back`, `_sleep`, `_sleep_with_utc_back`, `_time_zone_only`} × {lô có dấu một phía, lô có dấu hai phía}; mỗi ô kiểm `act_counts` theo ngày và quãng: hai phía không có quãng, một phía đúng một quãng 500 ms bắt đầu theo miền mới. Các ca đã đạt giữ làm hồi quy: C4, C4b, R2-01, Q6.
  - Sửa ca cũ, có lý do: bộ thử mở kho qua `Journal::start_at` với quan sát mở kho của chính bộ thử (mốc neo đầu là quan sát đó, nên mốc gốc của ca P-B12 khớp tới mili giây); `resending_the_same_save_keeps_the_usage_session_end` cho phép lệch tới `lech_ranh_gioi` (UTC suy từ mốc neo, sai lệch công bố trong một miền); `late_marks_of_the_previous_doc_keep_their_times_after_a_doc_switch` tính `age_ms` từ mốc gõ thật thay cho số cố định (khi chạy song song, chi phí giữa mở Doc B và gửi lô vượt 100 ms làm dấu thứ hai của A rơi sau lần đổi Doc).
  - Kiểm đã chạy ở `8f04996` (cục bộ, Linux): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (lõi 321, adapter 55, danh mục lỗi 1; bộ thử adapter chạy 6 lần liền đạt cả 6); `kiem_tra.py` 1872/0, `kiem_hop_dong.py` 212/0, `check_boundaries.py` 159/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt, `test_bundled_sqlite.py` đạt, `test_generated_commands.mjs` 5/5; `pnpm run check`, `lint`, `format:check`; `node --test` 64/64; Playwright 128/128 (Chromium cài sẵn qua tệp cấu hình tạm, không commit).
- Phiếu kế: không có phiếu được mở khóa (mục Mở khóa: —).
- Hạn mức đã dùng: chưa có số đo.

### Câu hỏi cho chủ dự án

Vòng 1 (B14-Q1 đến B14-Q5) đã được trả lời ở mục "Quyết định 08/12 sau duyệt vòng 1"; B14-Q6, B14-Q7 đã được trả lời ở mục "Quyết định 08/12 sau duyệt vòng 2" (Q6: chỉ mở/đóng kho đi thẳng, đã làm ở vòng 3; Q7: giữ cách ghi nhận revision ở adapter cho v0). Giữ nguyên văn bên dưới để đối chiếu. Vòng 3 và vòng 4 không có câu hỏi mới. Câu của vòng 2:

- **B14-Q6 · Đổi Doc trong cửa sổ sắp xếp.** Bất biến 8 liệt kê tín hiệu vòng đời là mở kho, thiết lập ghi, đóng kho. Đổi Doc ở khung chính cắt quãng (`observe_doc_change`), nên nếu phát ngay thì dấu của Doc trước tới sau lần đổi bị kẹp vào mốc đổi Doc và mất quãng. Đã chọn: đổi Doc vào cửa sổ như dấu; riêng khi Doc mở ở phạm vi đang tắt ghi, phần thiết lập ghi phát ngay như tín hiệu vòng đời (khoảng chưa đo bền ngay). Giữ vậy không?
- **B14-Q7 · Tra revision ở adapter.** Lõi chưa có ca dùng đọc revision → Doc/nhánh/phiên bản, mà adapter không chạy SQL. Đã chọn: adapter ghi nhận revision của mọi `ed_doc_open` khung chính và `ed_doc_save` tạo revision mới trong lần mở kho (bộ nhớ, theo lần mở kho); dấu chỉ gửi sau một lượt lưu thành công trong cùng lần chạy nên revision luôn được biết. Có cần một ca dùng N3/N4 đọc đích của revision không?

- **B14-Q1 · Kẹp mốc dấu.** Hợp đồng ghi "kẹp không sớm hơn quan sát cuối bộ ghi đã nhận". Làm đúng chữ thì mọi dấu bị kẹp về mốc lưu: `ed_doc_save` báo hoạt động trước khi dấu của chính lượt lưu đó tới, và nhịp quan sát 5 giây chen vào khi gõ liền quá 5 giây trước lượt lưu; dấu cùng mốc thì không có quãng, không có cụm (C1 hỏng). Đã chọn: luồng nhật ký giữ các mốc không phải dấu tới khi có dấu muộn hơn, hoặc tới khi cũ hơn `[luu] tu_luu_toi_da + cho_ket_qua_toi_da` (25 giây, tuổi tối đa của dấu trong một lượt lưu bình thường), rồi chuyển cho bộ ghi theo thứ tự thời gian; chỉ dấu cũ hơn hạn đó mới bị kẹp. Hệ quả: dấu vết bền của hoạt động (phục hồi sau ngắt) và việc nhận rảnh/tắt ghi trễ tối đa chừng ấy. Có muốn một tham số riêng trong `[phien]` thay cho tổng hai tham số `[luu]` không?
- **B14-Q2 · Đích của dấu.** Yêu cầu chỉ có `doc_id`; adapter lấy nhánh và `version_id` từ lần `ed_doc_open` khung chính gần nhất của Doc trong lần mở kho này, Doc chưa mở thì trả `accepted: false`. `revision_id` được nhận nhưng adapter chưa đối chiếu. Giữ vậy, hay thêm `context_id` vào hợp đồng?
- **B14-Q3 · Dấu nháy.** Chỉ nháy đơn U+0027 nối tiếng ("l'eau" 1 tiếng); nháy cong U+2019 ("l’eau") tách thành 2 tiếng. Có thêm U+2019 vào quy tắc bản 1 không?
- **B14-Q4 · Xuống dòng và dấu phân cảnh.** Văn bản đếm tách khối bằng xuống dòng, nên Enter hay chèn dấu phân cảnh là giao dịch đổi văn bản, cho một dấu `typing` (0/0, hoặc 1/0 khi tách đôi một tiếng). Có muốn coi thay đổi chỉ cấu trúc là "không đổi văn bản" (không dấu) không?
- **B14-Q5 · Dấu khi đóng cửa sổ.** Dấu của lượt `session_end` được gửi sau khi lượt lưu thành công nhưng cổng đóng cửa sổ không chờ (bất biến kết phiên 5 không liệt kê dấu), nên đóng ngay có thể mất dấu của lượt cuối. Có cần thêm vào các việc chờ trước khi hủy cửa sổ không?
- **Miền hỗ trợ.** MHT-01 (`age_ms`, `added`, `removed` là `u32`), MHT-04 (mốc quy về đồng hồ đơn điệu của adapter, UTC theo miền đồng hồ hiện tại), MHT-05, MHT-06 (gửi lại cùng `op_id` trong cùng lần mở kho; adapter nhớ mọi `op_id`). Ngoài miền theo phiếu: ký tự UAX #29, từ ước tính, nguồn dán, văn bản ngoài chữ Latinh có dấu (bộ đếm vẫn chạy với chữ L/M bất kỳ nhưng không có ca mẫu).
