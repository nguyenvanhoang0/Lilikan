# P-E05 · Tạo hồ sơ Wiki, đổi tên, tên khác, nhãn và Lưu trữ trên kho thật

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** danh sách và trang hồ sơ Wiki; phiếu nối trang soạn hồ sơ (dự kiến).
- **Bản sửa của** Không có. Phiếu nối đầu tiên có ghi của Wiki: dùng chín lệnh đã có từ [P-B42](P-B42-lenh-tauri-wiki.md), nên không phải chờ lõi. Mục và trường ở [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md); chủ dự án đồng ý 25/12 17:46. Sửa 25/12 (TL) theo mô phỏng #890, chủ dự án đồng ý 21:22: nguồn mã Thư viện và cờ Wiki, tên từ hồ sơ đã gộp, ca hoàn tác đổi tên, không import chéo thư mục. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539). Nhận hai mục Nên sửa của [#624](https://github.com/nguyenvanhoang0/Lilikan/pull/624), [#653](https://github.com/nguyenvanhoang0/Lilikan/pull/653). [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 4, 6 (TL 29/12).

- **Làn** B · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #890 đã duyệt 25/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) đã gộp #911) ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937); **Mở khóa** phiếu nối trang soạn hồ sơ (dự kiến)

## Mục lục đọc

**13 mục · khoảng 5.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E05`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 92–137 | 92–137 | 123 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 305–445 | 305–445 | 403 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 446–581 | 446–581 | 372 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 24–184 | 24–184 | 658 |
| 5 | `app/src/lib/features/wiki-edit/ProfileEditor.svelte` | dòng 45–130 | 45–130 | 328 |
| 6 | `app/src/lib/features/wiki-edit/profile.ts` | dòng 90–222 | 90–222 | 494 |
| 7 | `app/src/lib/features/wiki-usage/RenameDialog.svelte` | dòng 1–138 | 1–138 | 402 |
| 8 | `app/src/lib/features/wiki-usage/ArchiveDialog.svelte` | dòng 1–63 | 1–63 | 169 |
| 9 | `app/src/lib/features/wiki-usage/UsageDialog.svelte` | dòng 1–110 | 1–110 | 395 |
| 10 | `docs/phieu/P-B66-wiki-tao-va-soan-ho-so.md` | dòng 42–60 | 42–60 | 702 |
| 11 | `docs/phieu/P-B47-noi-danh-sach-va-trang-ho-so-wiki.md` | dòng 33–55 | 33–55 | 623 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 138–305 | 138–305 | 591 |
| 13 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 118–279 | 118–279 | 602 |


## Mục tiêu

Trong app thật, ở Thư viện › Wiki tác giả bấm «+ Tạo hồ sơ», chọn «Mùa gió chướng», gõ «Hạnh», gắn nhãn Nhân vật. Hồ sơ mở ra, thêm tên khác «Hạt». Hôm sau đổi tên thành «Hạnh Bến Gió»: tên cũ thành tên khác, tìm «hạnh» vẫn ra. Lưu trữ rồi Hoàn tác. Gõ «Ông Sáu» khi tạo hồ sơ mới thì được báo tên đã có.

## Phạm vi sửa

`app/src/lib/features/wiki-browse/` (nơi P-B47 đăng ký màn thật), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. `RG-06` cấm hai thư mục tính năng import nhau và bản mẫu P-B66, P-B67 vẫn cần thành phần của mình, nên **chép** phần nhỏ cần dùng (`leave-guard.ts`, khung hộp) vào `wiki-browse/`, không dời. Bản mẫu của P-B66, P-B67 giữ nguyên hành vi. Không đổi Rust, không lệnh mới.

## Thiết kế

`docs/thiet-ke/bang/` A15 mục 1, A20 mục 2, A23 mục 3. Khung tạm; phần hình đã có ở P-B65, P-B66, P-B67.

## Hợp đồng

- **Tạo:** trang `wiki-new` mở như một tài liệu: ô «Thuộc về» (Dùng chung hoặc từng Truyện; mở từ danh sách đang lọc một Truyện thì chọn sẵn Truyện đó, không lọc thì lấy Truyện của điểm Viết tiếp cấp không gian: `lib_doc_place_get` của Doc đó cho `story_id`; chưa có điểm, hoặc bản đang viết không thuộc Truyện nào, thì chọn Truyện đầu Kệ; không có Truyện thì Dùng chung; ID của Dùng chung là `library_id` ở `lib_shelf_list`, [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md)), ô tên, nhãn. Theo P-B66: vào danh sách khi ô tên có chữ và nhấn Enter hoặc rời ô; đang có dải trùng tên thì chờ «Vẫn tạo hồ sơ mới»; rời hẳn trang, đổi cửa sổ, đang ghép vần thì không tự tạo. Tạo xong mở trang hồ sơ, thay địa chỉ để Quay lại không về trang trống.
- **`op_id`** cấp một lần cho mỗi lượt tạo; hết hạn chờ thì gửi lại cùng `op_id` nên chỉ có một hồ sơ. Đang gửi thì ô tên khóa.
- **Trùng tên:** `wiki_profile_find` trong đúng phạm vi đã chọn, sau 200 ms ngưng gõ và một lần nữa ngay trước khi tạo; kết quả về trễ của tên cũ bị bỏ. Chỉ báo khi **cả tên** khớp sau `foldVi`, khớp đủ dấu xếp trước. Không tự gộp.
- **Danh sách và trang hồ sơ** nhận lại «+ Tạo hồ sơ», «⋯» mà P-B47 đã ẩn: Đổi tên…, Nhãn…, Tên khác…, Lưu trữ… (Khôi phục khi đang ở Lưu trữ). «Gộp với hồ sơ khác…», «Đổi biểu tượng…», «Soạn» **không** hiện vì chưa nối được.
- **Đổi tên:** lõi luôn giữ tên cũ làm tên khác, nên không có ô chọn «Giữ tên cũ»; hộp ghi câu «Tên cũ vẫn tìm được, nằm ở Tên khác.». «Thay chữ trong bản văn» không hiện vì lõi chưa có (ghi Chỗ lệch). Hoàn tác: gọi đổi về tên cũ (lõi nâng tên cũ lại thành tên chính và hạ **tên mới** thành tên khác), rồi gỡ tên khác có chữ bằng tên mới. Tên khác có từ trước thì giữ. Bước gỡ lỗi thì báo «Đã đổi lại tên; tên «…» còn ở Tên khác» và đọc lại hồ sơ. Tên mới vốn đã là một tên khác thì lõi nâng nó lên tên chính; Hoàn tác đưa nó về lại tên khác, không gỡ.
- **Tên khác…:** hộp danh sách có thêm, sửa, gỡ. Chỉ sửa, gỡ được tên của chính hồ sơ (`aliases`); tên đến từ hồ sơ đã gộp (`other_names` của `wiki_profile_get`, có `merged`) hiện mờ, ghi «từ hồ sơ đã gộp». Thêm mà lõi trả trống thì báo «Trùng tên chính», trả ID có sẵn thì báo «Đã có tên này», **chỉ khi ID đó đã có trong danh sách trước lượt gửi đầu**: lõi không nhận ra lượt gửi lại, nên gửi lại sau khi mất phản hồi mà nhận ID lạ thì coi là đã thêm; `conflict.state` khi sửa thì báo tại ô.
- **Nhãn…:** chọn nhiều trong danh mục của phạm vi hồ sơ; nhãn đang ẩn chỉ hiện khi hồ sơ đang mang. Bỏ hết nhãn được.
- **Lưu trữ…:** hộp hỏi xác nhận ghi «Hồ sơ rời danh sách. Chỗ đang trỏ tới vẫn giữ và hiện tên cũ.»; **không** ghi số chỗ dùng, vì lõi chưa trả. Có Hoàn tác bằng `wiki_profile_restore`, `op_id` mới.
- **Lưu trữ mà kho bận hoặc hồ sơ vừa đổi:** phải có thông báo kèm Thử lại; `WikiUsage.svelte` của bản mẫu im lặng ở đường lưu trữ thẳng, chép sang thì sửa luôn.
- **Mở hồ sơ bằng Enter hay liên kết:** tiêu điểm vào tiêu đề hồ sơ, không rơi về `body`.
- **Sau mỗi lượt ghi** đọc lại hồ sơ từ lõi rồi mới vẽ, và báo cho danh sách đang nhớ để hàng đó đổi theo.
- **Wiki tắt, kho chỉ đọc:** nút ghi mờ kèm câu giải thích, cờ `wiki.prof` đọc bằng `cfg_scope_get` của [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md). Khi Wiki tắt, `wiki_profile_find` trả `contract.provider_off`: hiện cùng câu `loi.module.off`. Tra trùng chỉ thấy hồ sơ đang dùng, không thấy hồ sơ ở Lưu trữ. Tạo ở Truyện có Wiki tắt thì lõi trả `module.off`: hiện `loi.module.off`, chữ đang gõ còn nguyên.
- `op_id` mới cho mỗi thao tác; mỗi lúc một lượt ghi cho mỗi hồ sơ.

## Miền hỗ trợ

- Trong miền: 5.000 hồ sơ, 500 Truyện; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: soạn mục, trường, nội dung; gộp; xóa vĩnh viễn; chuyển hồ sơ sang phạm vi khác; hai cửa sổ cùng sửa một hồ sơ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [ ] Tạo hồ sơ
- [ ] Đổi tên, tên khác, nhãn, Lưu trữ
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Vừa viết ở Truyện thứ ba trên Kệ rồi tạo hồ sơ: ô «Thuộc về» chọn sẵn Truyện thứ ba.
- [ ] Thêm tên khác hết hạn chờ dù lõi đã ghi, Thử lại: báo đã thêm, không báo «Đã có tên này».
- [ ] Đổi tên, Hoàn tác, bước gỡ lỗi: tên cũ trở lại, câu báo nêu tên còn sót.
- [ ] Lưu trữ khi `db.busy`: có thông báo; Thử lại thì xong.
- [ ] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [ ] Trùng tên: khớp tên chính, khớp tên khác, khớp không dấu; đổi «Thuộc về» thì tra lại; hồ sơ trùng ở Truyện khác không báo.
- [ ] Hết hạn chờ khi tạo rồi gửi lại: một hồ sơ. Enter khi đang ghép Telex không tạo.
- [ ] Đổi tên rồi Hoàn tác: tên và danh sách tên khác như trước, kể cả khi **tên mới** vốn đã là một tên khác.
- [ ] Sửa tên khác thành tên đã có; thêm tên trùng tên chính sau khi bỏ dấu.
- [ ] Hồ sơ Dùng chung; hồ sơ mở qua địa chỉ của hồ sơ đã gộp (ghi vào hồ sơ giữ lại).
- [ ] Wiki tắt ở Truyện, kho chỉ đọc, hồ sơ ở Lưu trữ.
- [ ] Đóng hộp bằng Esc thì focus về ⋯. Không có nút nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** tạo, đổi tên, lưu trữ một hồ sơ trên Windows bằng Unikey. Kho mới cần [P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) gộp để Wiki bật sẵn.

## Không làm

Trang soạn hồ sơ; gộp hồ sơ; số chỗ dùng.

## Bàn giao

**Dừng theo mốc ngữ cảnh (29/12), chưa có mã.** Phiên đọc hết mục lục và phần mã liên quan thì đã tới khoảng 218k token, quá mốc 150k. Chưa có ca thử nào được viết hay chạy. Đã đọc 13/13.

**Điều đã thấy trong mã, để phiên sau khỏi đọc lại**

- `bridge/commands.ts` và cầu mẫu chưa có sáu lệnh `wikiProfileCreate`, `wikiProfileRename`, `wikiProfileTypesSet`, `wikiAliasAdd`, `wikiAliasEdit`, `wikiAliasRemove`; `bridge/gen/commands.ts` đã có.
- Cầu mẫu, `sampleWiki`: dữ liệu khởi đầu không ghi vào `state.wiki`, nên thay đổi mất khi tải lại trang. Cần giữ vào `state.wiki` và gọi `persist`.
- `wikiProfileFind` mẫu nằm ở `sample-terms.ts`, chỉ tra sổ thuật ngữ. `wikiProfileArchive` mẫu ở `sample-archive.ts` trả `conflict.state` với hồ sơ chưa từng vào Lưu trữ. `cfgScopeGet` mẫu không theo `?wiki=off`.
- Giả «lõi đã ghi, hết hạn chờ»: `ipc.fail(<lệnh>, <lần>, "op.timeout", { after: true })`.
- `features/ideas/pending-op.ts` đã giữ `op_id` khi chưa rõ kết quả. `RG-06` cấm import, nên chép.
- `WikiProfileView` xóa `page` mỗi lần đọc, nên đọc lại sau khi ghi sẽ gỡ trang và mất focus. Giữ trang cũ tới khi có bản mới. Ghi theo `id` lõi trả, không theo `id` ở địa chỉ (hồ sơ đã gộp).
- Lõi so tên khi đổi tên bằng đúng chữ, không bỏ dấu; Hoàn tác phải so như vậy.
- `trailTo` ở `App.svelte` đưa `wiki-new` vào đường về, nên chỉ đổi địa chỉ thì Quay lại vẫn về trang trống. Khi địa chỉ mới có sẵn `trail` trong `history.state` thì `trailTo` dùng nó. Hướng dự kiến, chưa thử: `history.replaceState` giữ `trail` rồi phát `hashchange`, không phải sửa `App.svelte`.
- Ba ca ở `wiki-live.spec.js` đòi không có «+ Tạo hồ sơ» và «Lệnh của hồ sơ»; phiếu này đổi điều đó.

**Bước kế:** cầu mẫu và sáu lệnh, ca đỏ, tạo hồ sơ, rồi đổi tên, tên khác, nhãn, Lưu trữ. Không in cả `sample-commands.ts`, `WikiProfile.svelte`, `phien-code.md`; đọc theo tên hàm.

**Môi trường:** `setup_env.sh` cài xong thư viện, Rust, pnpm, rồi thoát 1 vì mạng chặn `cdn.playwright.dev`. Máy có sẵn `/opt/pw-browsers/chromium`; dùng qua `executablePath` ở cấu hình ngoài repo, chưa thử.

**Câu hỏi cho TL:** ngữ cảnh gốc của phiên đã khoảng 47k. Có nên tách phiếu: «Tạo hồ sơ» và «Đổi tên, tên khác, nhãn, Lưu trữ»?

**Tiêu hao:** 1 phiên, ngữ cảnh cao nhất khoảng 218k; không đo được % hạn mức.
