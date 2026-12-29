# P-A84 · Điểm nối chung: lệnh dời, Lưu trữ, khôi phục báo cho mọi mô-đun

- **Tạo lúc** 2026-12-29 07:00 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Tauri của Lịch, Mệnh đề, Dữ kiện theo mốc ([P-E39](P-E39-lenh-tauri-lich.md), [P-E41](P-E41-lenh-tauri-menh-de.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)); [P-E04](P-E04-noi-bo-cong-cu.md).
- **Bản sửa của** Không có. Viết theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080), câu 1 đến 3 (TL 29/12): ba phiếu lệnh cùng cần, làm riêng thì sửa trùng tệp. **Bản đầu**: TL kiểm lại số dòng khi P-A81 đã vào `main`. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 2, 3. TL sửa theo mô phỏng [#1105](https://github.com/nguyenvanhoang0/Lilikan/pull/1105). Vòng 2 [#1131](https://github.com/nguyenvanhoang0/Lilikan/pull/1131): TL chốt nốt. [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 3; [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 1: TL chốt 29/12.

- **Làn** A · **Bước** Đợt 4 (lệnh) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N2) · **Mô phỏng** #1131 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A81](P-A81-hoan-tac-khoi-phuc-quyen.md) đã gộp #1069); **Mở khóa** [P-E39](P-E39-lenh-tauri-lich.md), [P-E41](P-E41-lenh-tauri-menh-de.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**17 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A84`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 393–415 | 393–415 | 100 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 88–179 | 88–179 | 378 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 442–502 | 442–502 | 191 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 45–73 | 45–73 | 109 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 180–196 | 180–196 | 57 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 1–60 | 1–60 | 278 |
| 7 | `src-tauri/src/library.rs` | dòng 61–157 | 61–157 | 205 |
| 8 | `src-tauri/src/vault.rs` | dòng 250–290 | 250–290 | 210 |
| 9 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 61–131 | 61–131 | 268 |
| 10 | `src-tauri/src/library.rs` | dòng 508–541 | 508–541 | 93 |
| 11 | `src-tauri/src/timeline.rs` | dòng 69–91 | 69–91 | 50 |
| 12 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 159–195 | 159–195 | 134 |
| 13 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 286–342 | 286–342 | 182 |
| 14 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 244–277 | 244–277 | 146 |
| 15 | `src-tauri/src/import_export.rs` | dòng 320–340 | 320–340 | 76 |
| 16 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 240–279 | 240–279 | 165 |
| 17 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 225–276 | 225–276 | 229 |

## Mục tiêu

Cửa sổ thật đưa cảnh 20.4, Chương 12, rồi cả Quyển 2 vào Lưu trữ và khôi phục. Mỗi mô-đun đã đăng ký nhận đúng một lần báo cho mỗi việc, trong cùng giao dịch; hôm nay `vault_archive`, `vault_restore` và ba lệnh cảnh gọi lõi với danh sách rỗng nên không mô-đun nào biết.

## Bất biến

1. **Một danh sách ở một chỗ.** Adapter có một tệp giữ mọi điểm nối; lệnh nào dời, Lưu trữ, khôi phục, xóa Chương, Quyển, cảnh cũng lấy từ đó. Thêm mô-đun là thêm một dòng.
2. **Cùng giao dịch.** Điểm nối lỗi thì cả lượt quay lui, mã lỗi đi nguyên.
3. **Một việc, một lần báo.** Gửi lại cùng `op_id` không báo lần nữa.
4. **Lệnh đọc đi đường chỉ đọc.** Hàm đọc của M5, M6, M7 nhận `&Transaction`; kho chỉ đọc vẫn gọi được, không mượn đường ghi.
5. **Xét lại là một hàm chung,** chạy sau khi nhập gói và sau khi bật lại công cụ, **chỉ cho các Truyện được đưa vào** (Truyện gói vừa ghi, Truyện vừa bật lại). Chạy hai lần cho cùng kết quả.
6. **Xét lại không mở việc mới vì tác giả tự ghi mâu thuẫn** (Bất biến 6 của [P-M69](P-M69-doi-moc-anh-huong-du-kien.md)): lý do `conflict` chỉ cập nhật hoặc đóng việc sẵn có; `boundary_missing`, `empty_range` thì mở được. Việc tác giả đã «Đánh dấu xong» mà lý do vẫn như cũ thì vẫn xong, ở cả M5, M6, M7.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu với điểm nối ghi lại lời gọi | mỗi việc một lần, đúng loại, đúng ID |
| 2 | Dời Chương trong Quyển, sang Quyển khác; gom ba Chương rồi Hoàn tác (khi P-E11 đã gộp); dời cảnh; dời mà thứ tự kể không đổi | như ca 1; thứ tự không đổi thì không báo |
| 3 | Xóa Quyển; Lưu trữ cả Quyển ba Chương; khôi phục Quyển; hoàn tác khôi phục Quyển (P-A81) | xóa chỉ báo nhóm Quyển; Lưu trữ báo nhóm Quyển một lần **và** mạch kể một lần; khôi phục báo mạch kể một lần, không báo nhóm Quyển. Hoàn tác xóa chưa có lệnh, phiếu nào mở lệnh thì lấy danh sách chung |
| 4 | Điểm nối **thứ hai** trả lỗi | lượt quay lui, Chương vẫn chỗ cũ, phần điểm nối đầu đã ghi cũng mất, mã lỗi đi nguyên |
| 5 | Gửi lại cùng `op_id` | không báo lần hai |
| 6 | Mệnh đề có lượt ở cảnh 20.4 và cảnh đó có giờ (bộ thử dựng), Lưu trữ cảnh qua IPC, rồi khôi phục | lượt thành mất cảnh, việc của giờ cảnh tính lại; rồi về như cũ |
| 7 | Đọc bằng `&Transaction` ở kho chỉ đọc | được; cố ghi trong đó thì lỗi |
| 8 | Bộ thử làm lệch một lượt, một dữ kiện rồi gọi hàm xét lại hai lần, việc của dữ kiện vẫn đang mở; kho có ngữ cảnh Thư viện và hai Truyện, một Truyện lỗi; nhập gói | sửa đúng, `commit_seq` lần hai không tăng; Truyện kia vẫn được sửa; `vault_import` có gọi hàm này |
| 9 | Tắt Mệnh đề, Lưu trữ cảnh | theo luật của từng mô-đun khi tắt; không lỗi |
| 10 | Dữ kiện ở Chương đang Lưu trữ, dựng thẳng trong kho; xét lại hai lần | đúng một việc Cần xử lý; lần hai không ghi |
| 11 | Dời cảnh làm mệnh đề mất chỗ | việc mang giờ của lượt dời |
| 12 | Truyện có hai giá trị tác giả tự ghi mâu thuẫn nhau, nhập lại chính gói của Truyện đó | không có việc mới |
| 13 | Truyện khác trong kho có một việc đã đánh dấu xong; nhập gói của Truyện này | việc kia vẫn xong, không bị đọc lại |

## Phạm vi sửa

`src-tauri/src/` (tệp mới `module_hooks.rs`; `library.rs`, `timeline.rs`, `import_export.rs`, `vault.rs`) và bộ thử adapter; `n1_vault/storage/mod.rs`: chỉ nới `read_transaction` thành `pub(crate)`, bỏ phần này nếu [P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp; `n2_library/archive_commands.rs`; `n2_library/review.rs` (một điều kiện ở `ShiftReview::sync`); `m04_tl/commands.rs`; `m07_facts/shift.rs` (một hàm xét lại) và bộ thử (làn D, phiếu cho phép); bộ thử. Không migration, không lệnh mới, không sửa luật của mô-đun nào.

## Hợp đồng

- `lib_chapters_move`, `lib_chapters_move_undo` ([P-E11](P-E11-gom-chuong-va-nhan-chuong.md)) đã nhận danh sách ngay ở tham số nhưng đang được truyền rỗng: P-E11 gộp trước thì phiếu này truyền danh sách chung, gộp sau thì P-E11 nối. Ca quét mã cấm danh sách rỗng ở `move_chapters(`, `undo_move_chapters(`.
- `vault_archive`, `vault_restore` và ba hàm lệnh cảnh (`tl_scene_move`, `tl_scene_archive`, `tl_scene_restore`) nhận danh sách điểm nối; gọi các bản `_with_hooks` đã có của N2 và M4. Ba chỗ dễ sót:
  - `lib_volume_delete` nay gọi `lib_volume_delete_with_hooks`, chỉ báo cho điểm nối của Quyển. Đổi sang `lib_volume_delete_with_narrative_hooks` để M6, M7 cũng được báo khi Lưu trữ cả Quyển.
  - `lib_chapter_move` gọi bản không điểm nối. Đổi sang `lib_chapter_move_with_hooks`.
  - `tl_scene_move` ở M4 không nhận giờ và truyền số 0: thêm `now`, nếu không việc ở Cần xử lý mang giờ năm 1970.
- Danh sách chung có ba nhóm: `NarrativeChangeHook`, `VolumeLifecycleHook`, `SceneChangeHook`. Đăng ký ngay những mô-đun đã có điểm nối trên `main`: M1, M4 (`VolumeLifecycleHook`), `PropositionPlaces` của M6, `FactsShift` của M7, `SceneTimeReviews` của M5 (nhóm mạch kể và nhóm cảnh). P-A81 đặt danh sách điểm nối của Quyển ở `library.rs`: chuyển sang `module_hooks.rs`, không để hai nơi.
- Bản cuối của hai lệnh: `vault_archive`, `vault_restore` đều nhận danh sách mạch kể, `vault_archive` giữ thêm nhóm Quyển. Khôi phục Quyển chỉ báo mạch kể, vì nhóm Quyển không có việc khôi phục.
- Hàm xét lại đặt cạnh `fill_wiki_defaults`, gọi ở cùng chỗ sau khi nhập gói, nhận danh sách Truyện: từng ngữ cảnh **chính của Truyện** (`context_kind = 'main'`; Thư viện và nhánh phụ làm M5, M7 trả `input.invalid`), gọi `recalculate` của M6, hàm tương ứng của M7 và `refresh_scene_time_reviews` của M5. M7 chưa có hàm này (`refresh` chỉ tính lại việc đang có): thêm `FactsShift::recalculate(tx, ctx, now)` ở `shift.rs`, xét mọi bản ghi còn dùng của một ngữ cảnh theo Bất biến 6, dùng lại `Reviews::sync`, đọc mạch kể một lần. Nay `ShiftReview::sync` ở `n2_library/review.rs` ghi lại việc đang mở ở mọi lượt, nên `commit_seq` tăng dù không đổi gì: thêm một điều kiện, việc đang mở có cùng nội dung và cùng hồ sơ thì không ghi, như M5 và M6.
- **Hàm xét lại lỗi không làm hỏng lượt nhập đã xong:** mỗi ngữ cảnh một giao dịch, ngữ cảnh lỗi không chặn ngữ cảnh sau; kho chỉ đọc thì bỏ qua. [P-E04](P-E04-noi-bo-cong-cu.md) gọi nó sau khi bật lại công cụ.
- Bộ thử có một ca quét mã: ngoài tệp chung, adapter không gọi hàm nào của N2, M4 mà hàm đó có bản `_with_hooks`. Quét theo **tên hàm** (`lib_chapter_move(`, `lib_volume_delete(`, `move_scene(`…), vì `lib_chapter_move` ở adapter không có danh sách nào để thấy là rỗng. Danh sách cấm có cả `lib_volume_delete_with_hooks(`: tên đã có đuôi đó mà vẫn bỏ nhóm mạch kể. Chỉ quét mã chạy thật, bỏ bộ thử.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương, 1.000 mệnh đề.
- **Ngoài miền:** gửi lại lượt dời cảnh **sau khi** đã dời tiếp (`tl_scene_move` không giữ biên nhận); lệnh ghi của M5, M6, M7; điểm nối lúc lưu bản văn (đã có ở `Editor`).

## Tiến độ

- [x] Kế hoạch (bỏ qua theo [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4.5, bảng ca → bộ thử ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa; ca 9 hồi quy.
- [x] Bộ thử Lưu trữ, khôi phục, dời sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1226 đã duyệt Đạt.

## Không làm

Giao diện; lệnh mới.

## Bàn giao

- **Đã đọc** 17/17. Đọc thêm vì Điểm nối không đủ: phần còn lại của `n2_library/review.rs` (luật mở lại của M5, M6), `narrative.rs`, `import/apply.rs` (gói trả về gì).
- **Đã xong:** `src-tauri/src/module_hooks.rs` giữ ba danh sách (`VOLUME`, `NARRATIVE`, `SCENE`) và `recheck`; mọi lệnh dời, Lưu trữ, khôi phục, xóa lấy từ đó. `vault.rs` có `recheck_stories(vault, &[StoryId])`, gọi sau khi nhập gói; [P-E04](P-E04-noi-bo-cong-cu.md) gọi cùng hàm. M7 có `FactsShift::recalculate`. `read_transaction` đã được P-E06 nới.
- **Ngoài dòng Phạm vi:** `keep_settled_reviews` ở `n2_library/review.rs` (và một dòng ở `mod.rs`). M5, M6 mở lại việc đã xong ở mọi lượt, trái Bất biến 6. Hàm này đặt một trigger tạm trong giao dịch để việc đã xong mà nội dung như cũ thì không mở lại, không sửa luật hai mô-đun.
- **Kiểm:** ca ở `src-tauri/src/tests/module_hooks*`, `m07_facts/tests/states/recheck_cases.rs`, thêm một ca đọc ở M5, M6. Phá mười chỗ (từng luật mới, từng lệnh về hành vi cũ) thì đúng ca tương ứng đỏ. Bộ kiểm đầy đủ: xem thân PR.
- **Giới hạn:** việc do app tự đóng rồi lý do cũ trở lại lúc không ai báo (mô-đun đang tắt) thì lượt xét lại không mở, vì `review_queue` không phân biệt app đóng hay tác giả đóng. Lượt dời sau vẫn mở.
- **Giới hạn khi nhập:** N1 không trả ID Truyện đích. Adapter so Kệ trước và sau. Lượt Sao chép bị ngắt rồi chạy tiếp có thể bỏ sót Truyện mới; gói cả Thư viện thì xét mọi Truyện trên Kệ.
- **Chạm PR khác:** [P-M87](P-M87-ho-so-wiki-theo-quyen.md) (#1197) thêm vào `VOLUME_HOOKS` ở `library.rs`, nay là `VOLUME` ở `module_hooks.rs`; #1184 sửa `review.rs`. Bên gộp sau lấy `main`.
- **Tiêu hao:** một phiên, không đo được hạn mức; ngữ cảnh có thể đã quá mốc 150k.

**Câu hỏi cho TL**

1. Giữ trigger tạm, hay mở phạm vi để `recalculate` của M6 và `refresh_scene_time_reviews` của M5 nhận cờ «giữ việc đã xong»?
2. `tl_scene_create_from_text` vẫn tạo cảnh mà không báo mô-đun nào, nên cảnh mới chưa có việc thiếu giờ. Phiếu chỉ nêu ba lệnh cảnh. Mở phiếu nối?
3. Cho `ImportResult` trả ID Truyện đích để bỏ hai giới hạn khi nhập?

**Đóng phiếu (TL, 30/12):** PR #1226 đã gộp vào `main` qua PR ghép #1263. TL trả lời: câu 1 giữ trigger tạm; câu 2 làm ở [P-E65](P-E65-lenh-danh-sach-canh-theo-thu-tu-ke.md); câu 3 làm ở [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md).
