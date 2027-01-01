# P-G75 · Nháp đã ghi ý vẫn đưa được vào Truyện, và ý theo bài khi thành Chương

- **Tạo lúc** 2027-01-01 00:25 (UTC+07:00)
- **Ảnh hưởng đến** Ghi ý, đưa bản thảo vào Truyện, cột Ý tưởng ở Soạn thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 23:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2318-y-tuong.md), MD-304 (mức đỏ), MD-305, MD-306. Phần [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) để lại 22/12, chưa phiếu nào nhận. TL đã đối chiếu `doc_references.rs`, `draft_move.rs`, `draft_moves.rs`, `place.ts`. TL sửa 1/1 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0030.md). TL sửa 1/1 theo mô phỏng [#1731](https://github.com/nguyenvanhoang0/Lilikan/pull/1731). TL sửa 1/1 theo mô phỏng [#1737](https://github.com/nguyenvanhoang0/Lilikan/pull/1737).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, M1), UI/UX · **Mô phỏng** #1737 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F38](P-F38-viet-tu-y-nay.md), [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**12 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G75`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/doc_references.rs` | dòng 72–118 | 72–118 | 243 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 85–161 | 85–161 | 272 |
| 3 | `app/src/lib/features/idea-capture/place.ts` | dòng 1–51 | 1–51 | 211 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 1–244 | 1–244 | 883 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 93–270 | 93–270 | 577 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 319–465 | 319–465 | 509 |
| 7 | `src-tauri/src/module_hooks.rs` | dòng 1–72 | 1–72 | 283 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/shared_refs.rs` | dòng 25–96 | 25–96 | 248 |
| 9 | `crates/lilikan-core/src/modules/m01_idea/use_targets.rs` | dòng 20–140 | 20–140 | 542 |
| 10 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 100–139 | 100–139 | 123 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 44–72 | 44–72 | 123 |
| 12 | `app/src/lib/features/idea-capture/LiveIdeaPanel.svelte` | dòng 93–146 | 93–146 | 228 |

## Mục tiêu

Viết ba tháng trong một nháp rời, dọc đường ghi mười ý. Quyết định đây là Chương 1 của truyện mới: đưa vào Truyện được ngay, mở cột Ý tưởng thấy đủ mười ý. Nay app báo «Bản thảo còn gắn với Ý tưởng nên chưa dời được. Gỡ phần đó trước rồi thử lại.»; gỡ hết ý vẫn bị từ chối, vì phép kiểm đếm cả lượt đã gỡ.

## Bất biến

1. Không ý nào, lượt dùng nào mất hay nhân đôi vì lượt dời; lịch sử dùng, kể cả lượt đã gỡ, đi theo bài; riêng lượt đã gỡ của ý **thuộc Truyện** thì ở lại Truyện khi Hoàn tác (ca 4b).
2. Dời bài và dời lượt dùng nằm trong một giao dịch; Hoàn tác trả lại đủ, kể cả việc Truyện nhận dùng chung ý.
3. Dữ liệu của mô-đun khác thì từ chối như nay.
4. Không ghi lại ngày giờ, trạng thái của ý.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu, dời một bài | — | bài vào Truyện; mười ý còn gắn; Truyện dùng chung các ý của Thư viện đó, như lúc gắn tay |
| 2 | Ý đã gỡ khỏi nháp; ý ở Lưu trữ còn đang gắn, sau đó lấy ra | — | dời được, lịch sử còn; ý lấy ra thì Truyện thấy |
| 3 | Dời 35 nháp một lượt, ba nháp có ý | — | cả lượt chạy |
| 4 | Hoàn tác lượt dời; sau khi dời đã gắn thêm một ý **của Thư viện** | — | về như trước; ý gắn thêm đi theo bài |
| 4b | Như vậy nhưng ý gắn thêm là ý **của Truyện** (ghi ngay trong Soạn thảo) | — | từ chối, nêu tên: «Bản thảo đang gắn ý «lá thư» của Truyện. Gỡ ý đó rồi hoàn tác.» Lượt đã gỡ thì không chặn, ở lại lịch sử của Truyện |
| 4c | Ý vừa được dùng chung nhờ lượt dời, nay đã gắn vào Chương 3; Hoàn tác | — | bài về Thư viện; Truyện vẫn dùng chung ý đó |
| 5 | Truyện nhận đã dùng chung sẵn một ý trong đó | — | không thêm dòng; Hoàn tác không thôi dùng chung |
| 6 | Gửi lại cùng `op_id`; ngắt giữa hai lượt ghi | trước khi chốt | một kết quả; không dời nửa chừng |
| 7 | Ý gắn vào **đoạn** của nháp | — | neo vẫn trỏ đúng đoạn |
| 8 | Tắt Ý tưởng ở Truyện nhận hoặc ở Thư viện | — | vẫn dời được, dữ liệu còn, bật lại thì thấy |
| 9 | Nháp còn gắn mô-đun khác, ví dụ cảnh ở Timeline | — | từ chối như nay, câu báo nêu đúng mô-đun, không nêu Ý tưởng |
| 10 | Bản thảo trong Truyện có sáu ý, bấm «Tạo Chương», mở cột (MD-305) | — | thấy sáu ý, nơi dùng ghi «Chương 7». Nay cột trống |
| 11 | Sau ca 10, gắn lại một ý vào Chương; Hoàn tác «Tạo Chương» | — | nhận lượt đang có, không thành hai nơi dùng: gắn vào Chương và gắn vào Doc chính của Chương là **một** đích. Phần Hoàn tác «Tạo Chương» kiểm khi có [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) |
| 12 | Ý gắn vào cảnh «Hạnh tìm thấy lá thư», cảnh có đoạn ở Chương 1; mở Chương 1 (MD-306) | — | cột «Gắn với bản thảo này» có ý đó (cảnh tính theo phần văn đầu tiên, như `scenes_of_chapters` nay trả), dòng phụ «ở cảnh «Hạnh tìm thấy lá thư»». Timeline tắt thì không hiện dòng này |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (điểm nối khi dời bản thảo), `crates/lilikan-core/src/modules/m01_idea/`, `crates/lilikan-core/src/contracts/` (nếu cần cho ca 12) và bộ thử; `src-tauri/src/module_hooks.rs`, `library.rs`, `idea.rs`, `src-tauri/src/tests/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/lib/features/idea-capture/`, `app/src/lib/features/library/` (câu từ chối ở ca 4b), `app/src/lib/i18n/vi.json`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`, `app/src/lib/bridge/` (bộ lệnh mẫu phải từ chối và cho dời như lõi), `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- N2 mở một điểm nối cho lượt dời bản thảo, cùng khuôn `VolumeLifecycleHook`; M1 đăng ký ở `module_hooks.rs`, tự đổi `context_id` của lượt dùng và tự cho Truyện dùng chung. N2 không ghi bảng của M1. Mô-đun đã đăng ký điểm nối thì không còn nằm trong danh sách từ chối.
- **Dùng chung:** ghi cho mọi ý **còn đang gắn**, kể cả ý ở Lưu trữ (`add_shared_ref` nay từ chối ý ở Lưu trữ, cần một lối riêng cho lượt dời). Ý chỉ còn lượt đã gỡ thì không thêm. Hoàn tác chỉ thôi dùng chung khi chính lượt này đã thêm **và** Truyện không còn nơi dùng nào khác.
- Ca 7: lõi chưa có lệnh gắn theo đoạn; bộ thử dựng sẵn dòng có neo, không thêm lệnh.
- **Ca 12:** `idea_list` nhận thêm phần đọc Timeline như `idea_use_list`; `IdeaSummary` thêm `via_scene_title?`. Đọc trong một giao dịch như `idea_use_list`. Ý gắn cả vào Chương lẫn cảnh thì bỏ trống trường này; gắn nhiều cảnh thì lấy cảnh đứng trước theo thứ tự kể.
- **Ca 4b:** `lib_drafts_move_undo` trả ở `fields` thêm một dòng { `field`: ID của ý, `reason_key`: `story_idea` } cho mỗi ý chặn; màn lấy tên ý theo ID rồi ghép câu, nhiều ý thì «và 2 ý khác». Lõi không trả câu, mỗi ý chỉ một dòng dù chặn nhiều bản. Chưa màn nào gọi lệnh này: ở phiếu này chỉ viết hàm dựng câu trong `draft-moves.ts` kèm bộ thử; màn hoàn tác nhiều bản nối sau.
- `module_references` bỏ qua theo **mã mô-đun** đã đăng ký điểm nối. Ca ở `draft-move.spec.js` đang lấy `m01_idea` làm ví dụ bị chặn: đổi sang `m04_tl`.
- Ca 10: lọc theo một Chương thì tính cả ý gắn vào Doc chính của Chương đó, và nơi dùng ấy ở trang chi tiết ý (`use_targets.rs`) cũng ghi «Chương 7». Chỉ đổi cách đọc, không ghi lại dòng nào, để Hoàn tác «Tạo Chương» của [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) không vướng.
- [P-G02](P-G02-tim-y-bang-vai-tu-roi.md) (#1688) đang sửa hàm lọc ý; [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) sửa lượt tạo Chương: bên gộp sau lấy `main`.
- Dấu «Ý đã để dành» ở ⋯ của cảnh trên Timeline: để phiếu Timeline sau. A25, A26 chưa vẽ ca 12: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** dời dữ liệu của mô-đun khác theo bản thảo; dời bài giữa hai Truyện; theo dõi gieo và thu hoạch.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3, 10, 12 đỏ trước khi sửa; ca 1 qua lệnh thật.
- [x] Bộ thử của P-A52, P-A97, P-A88 đạt; ca nào đổi kỳ vọng thì kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1752 đã duyệt Đạt.

## Không làm

Đổi cách gắn ý, trừ ca 11.

## Bàn giao

- **Đã đọc:** 12/12, hai báo cáo mô phỏng #1731, #1737; thêm `n3_editor/relocation.rs` (neo đi theo bài), `contracts/timeline.rs`, `m01_idea/commands.rs`, `ideas.rs` (đoạn lọc), `volume_lifecycle.rs` (khuôn điểm nối).
- **Đã xong:** `DraftMoveHook` ở `n2_library/draft_move_hook.rs`; M1 đăng ký `IdeaDraftMoves` ở danh sách `DRAFT_MOVE`. ID các ý Truyện vừa dùng chung vì lượt dời nằm trong `after.shared` của lịch sử cấu trúc, không thêm bảng. Hoàn tác gỡ dùng chung một lần sau khi mọi bản đã về, và chỉ gỡ đúng tham chiếu thêm lúc dời (so `added_utc_ms`). Chương và Doc chính là một đích khi lọc, khi gắn, khi lấy lại lượt đã gỡ và ở trang chi tiết ý (`link_target.rs`).
- **Kiểm:** 11 ca IPC (`src-tauri/src/tests/idea/draft_moves.rs`) đều đỏ khi chạy trên `main` cũ. Ca 6, 7, 9 ở lõi dùng điểm nối mới nên không chạy được trên mã cũ. Một chuỗi 20 lệnh ở `app/tests/fixtures/p-g75/` chạy cả ở lõi lẫn cầu mẫu. Hai ca Playwright mới 10/10. Ba ca P-C13 về chỉ mục chỉ đọc đỏ khi chạy bằng root trên máy này, xanh khi chạy bằng người dùng thường.
- **Đổi kỳ vọng:** chỉ `B60-5` ở `draft-move.spec.js`, ví dụ bị chặn đổi từ Ý tưởng sang Timeline. Ca của P-A52, P-A97, P-A88 giữ kỳ vọng, chỉ thêm tham số.
- **Ngoài Phạm vi sửa:** `tools/ci_scope.sh` một dòng cho tệp mẫu (phien-code.md §3 cho phép); `crates/lilikan-core/tests/large_vault/search.rs`, bộ thử của M9, M10, N1 thêm tham số mới.
- **Chỗ lệch bản sao:** dòng phụ «ở cảnh «…»» chưa có ở A25, A26; đặt giữa tên ý và dòng trạng thái, cùng kiểu chữ dòng trạng thái. Cảnh chưa đặt tên ghi «ở cảnh chưa đặt tên».
- **Còn mở:** hoàn tác «Tạo Chương» của ca 11 chờ P-G44. `undoErrorText` chờ màn của P-F08. Tạo Chương ngay trong Soạn thảo thì ô ghi ý vẫn ghi «Gắn vào» tên bản thảo tới khi mở lại trang; ý vẫn hiện đủ và gắn đúng đích. Cầu mẫu không đưa ý vừa gắn lên đầu danh sách như lõi (có từ trước, chưa sửa).
- **Câu hỏi cho TL:** (1) Kho đã có sẵn cả lượt ở Chương lẫn lượt ở Doc chính của nó (gắn tay trước phiếu này) thì trang chi tiết ý hiện hai dòng cùng «Chương 7», vì phiếu dặn không ghi lại dòng nào; có cần gộp khi đọc không? (2) Lượt đã gỡ của ý thuộc Truyện ở lại Truyện sau Hoàn tác; nếu lấy lại lượt đó khi bài đã ở Thư viện thì lõi vẫn cho, như với đích đã mất. Có nên từ chối không?

**Đóng phiếu (TL, 1/1):** PR #1752 đã gộp vào `main` qua PR ghép #1789. Nháp đã ghi ý đưa được vào Truyện, ý theo bài khi thành Chương. Hoàn tác bị ý ở Lưu trữ chặn: ca 5h, 5i của P-F08.
