# P-E31 · Trang soạn hồ sơ Wiki: mục và trường trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1, 12. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa tiếp theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 2, 3. TL tách 29/12 theo mô phỏng [#1079](https://github.com/nguyenvanhoang0/Lilikan/pull/1079): phần viết bài sang [P-E53](P-E53-viet-bai-o-muc-ho-so.md), để phiếu này không phải chờ [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md). Vòng 2 [#1089](https://github.com/nguyenvanhoang0/Lilikan/pull/1089): TL chốt nốt. TL sửa 30/12 theo [đối chiếu 9:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0910-wiki-soan.md), HD-161 đến HD-163.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1089 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp) ([P-K07](P-K07-bai-viet-cua-muc-wiki.md) đã gộp #1113) ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-K18](P-K18-tom-tat-va-truong-goi-y.md) đã gộp #1345); **Mở khóa** [P-E53](P-E53-viet-bai-o-muc-ho-so.md)

## Mục lục đọc

**10 mục · khoảng 4.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E31`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-edit/ProfileEditor.svelte` | dòng 1–330 | 1–330 | 1.392 |
| 2 | `app/src/lib/features/wiki-edit/SectionCard.svelte` | dòng 60–260 | 60–260 | 482 |
| 3 | `app/src/lib/features/wiki-edit/leave-guard.ts` | dòng 1–32 | 1–32 | 183 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 116–126 | 116–126 | 466 |
| 5 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 125–159 | 125–159 | 1.525 |
| 6 | `app/src/lib/features/wiki-edit/profile.ts` | dòng 21–49 | 21–49 | 119 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 148–204 | 148–204 | 195 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/commands/fields.rs` | dòng 11–41 | 11–41 | 127 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 48–79 | 48–79 | 121 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/commands/fields.rs` | dòng 365–450 | 365–450 | 309 |

## Mục tiêu

Tác giả mở hồ sơ Ông Sáu, thêm mục nhỏ «Bí mật», chọn Giới tính, thêm trường tự đặt «Tên con đò» rồi điền «Mùa Nước», bỏ mục «Tình trạng» rồi thêm lại. Đóng app mở lại đủ cả.

## Phạm vi sửa

`app/src/lib/features/wiki-edit/`, `features/wiki-browse/` (lối vào), `app/src/lib/bridge/`, `app/tests/wiki-edit.spec.js`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh: `wiki_profile_get`; `wiki_section_*`; `wiki_attribute_set`; `wiki_definition_list`, `wiki_definition_create` (chỉ có hai); `wiki_option_list`, `wiki_option_add` ([P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md)). ID trường lấy từ lõi, không từ `sample.ts`.
- **Màn thật là `page`** lấy ID gốc; bản mẫu đổi thành `wiki-edit-sample`. A15 mở hồ sơ thành tab của Soạn thảo: ghi Chỗ lệch, [P-E49](P-E49-cong-cu-o-khung-phu.md) đưa vào khung sau. Lối vào là nút «Soạn» ở trang hồ sơ.
- **Ô nhập theo năm kiểu:** chữ, số, ngày, lựa chọn, tham chiếu hồ sơ. Màn mẫu mới có ô chữ, nên prop của phần bị ẩn thành tùy chọn. Ô ngày là ô chữ tự do («mồng 3 Trăng Lá, năm 12»), không phải lịch chọn ngày. Tham chiếu tìm bằng `wiki_profile_list`. Chỗ bấm «+ Mục nhỏ» ở cuối mỗi mục lớn, «+ Trường» ở cuối danh sách trường.
- Trường lưu từng cái khi rời ô; mỗi hàng giữ một `attribute_id` từ lần rời ô đầu, gửi lại không sinh hàng thứ hai. Lỗi hiện dưới ô, giữ chữ vừa gõ. Đọc lại hồ sơ không ghi đè ô còn chữ chưa lưu.
- Rời trang: lưu ô đang gõ rồi đi, như Soạn thảo; chỉ hỏi khi lưu lỗi.
- **Ẩn, không để nút chết, ghi Chỗ lệch:** Trích dẫn, mục viết tại chỗ và Tách thành hồ sơ, Ẩn trường, trường «từ Quan hệ», trường tự tính, và nhóm «Nhãn khác» khi thêm mục. Lõi chưa ghi được những thứ này.
- **«Cách soạn»** mở ở **Điền trường**: ở Bản thảo không có ô nhập nào mà phần bài chưa có. [P-E53](P-E53-viet-bai-o-muc-ho-so.md) đổi lại mặc định. Nhớ trong lần mở app, chưa thêm thiết lập.
- **Trường vừa thêm mà chưa điền:** kho không nhớ nó thuộc mục nào. Ô trống giữ trong lần mở trang đó, qua cả các lượt đọc lại. «+ Trường» liệt kê trường đã có trong phạm vi, rồi mới tới «Tạo trường mới».
- **Mục đã bỏ gộp một dòng:** «2 mục đã bỏ · Tình trạng, Bí mật», mỗi tên một nút Hiện lại, không một dòng cho mỗi mục (HD-162).
- **Tên hồ sơ dài** ở thanh dính bị cắt thì có chú giải tên đầy đủ (HD-161). Tiêu đề mục dùng chung kiểu với trang đọc: 12 px đậm 600, chữ hoa, giãn 0,04 em (HD-163).
- **Dời mục:** ⋯ › Lên trên, Xuống dưới (A15 §3).
- Phần bài viết của mục chỉ hiện chữ «Chưa viết bài ở đây» tới khi có [P-E53](P-E53-viet-bai-o-muc-ho-so.md).
- **Tóm tắt và trường gợi ý** của [P-K18](P-K18-tom-tat-va-truong-goi-y.md): ô «Tóm tắt» một dòng ở đầu trang, không bắt buộc; menu «+ Trường» xếp gợi ý của đúng mục lên đầu, rồi trường đã có, rồi «Tạo trường mới».
- **Tên nhóm Tình trạng** theo cùng luật với trang đọc, ca 11 của [P-F15](P-F15-goi-ho-so-khi-dang-viet.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; hồ sơ 18 mục, 40 trường.
- **Ngoài miền:** đóng cửa sổ khi ô trường còn chữ chưa lưu (P-E53); viết bài ở mục ([P-E53](P-E53-viet-bai-o-muc-ho-so.md)); hai khung cùng một hồ sơ ([P-E49](P-E49-cong-cu-o-khung-phu.md)); trường theo mốc ([P-E44](P-E44-noi-wiki-x-timeline.md)); ảnh trong mục.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Đi hết Mục tiêu; ẩn mục rồi hiện lại còn dữ liệu.
- [x] Lưu một trường lỗi không làm mất trường khác; hai trường ghi liền, một trường lỗi: ô kia giữ chữ.
- [x] Trường số nhận chữ: báo dưới ô, chữ vừa gõ còn.
- [x] Hết hạn chờ rồi gửi lại: một hàng giá trị, một mục nhỏ.
- [x] Dời, bỏ, thêm lại mục lớn có mục nhỏ bên trong.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1398 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Gợi ý trường từ bản văn; đổi tên, bí danh ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md)).

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 mục TS, 10/10 mục phiếu, báo cáo #1079 và #1089. Đọc thêm: `section.rs`, `value.rs`, `definition.rs`, `summary.rs` của M2 (luật ghi cho cầu mẫu và lượt gửi lại); `wiki-browse/` (lối vào, xếp lượt ghi); `pending-saves.ts`.
- **Đã xong** Màn thật `wiki-edit?id=<id>&section=<mã mục>` (`register.ts`), nút «Soạn» ở trang hồ sơ; bản mẫu thành `wiki-edit-sample`. `EditSession` xếp hàng lượt ghi, hiện trước thay đổi của mục; `EditCell` giữ chữ đang gõ tách khỏi bản đã lưu. Rời trang đi qua cổng `registerPendingSave`, chỉ hỏi khi còn ô chưa lưu được. `PendingOp` chuyển từ `wiki-browse/` sang `bridge/` để hai thư mục Wiki dùng chung.
- **Kiểm** Ca mới `app/tests/wiki-edit-live.spec.js`; bảng «ca → bộ thử» và kết quả ở PR #1398. Đổi kỳ vọng `wiki-edit.spec.js` (dòng mục đã bỏ gộp, đường dẫn mẫu).
- **Sửa vòng 1** (báo cáo 30/12 08:48). Bất biến: thứ tự trường trong kho đúng như trên trang.
  - B1: `EditSession.#place` gửi vị trí của ô, đếm cả hàng ẩn và không đọc được; sau lượt thêm hay xóa hàng thì đọc lại trước khi tính. Vì vậy lượt gửi lại cùng `op_id` của trường mới có thể khác lượt đầu ở `position`. Cầu mẫu xếp trường đúng như `edit::reorder`.
  - Nên sửa: đóng hộp tạo trường hay lựa chọn khi chưa lưu thì đọc lại danh sách; hai lựa chọn chỉ khác dấu được nêu tên; mục chỉ có bài tính là có nội dung.
  - Tám ca mới, đều đỏ trên mã cũ. Chưa làm gợi ý về «Hồ sơ đã xóa» (câu 5).
- **Sửa vòng 2** (báo cáo 30/12 12:34), chỉ sửa bộ thử. B2: hộp mất trước khi focus tới ô mới, ca thử gõ hay mở menu sớm thì đỏ ngẫu nhiên. `newField` giờ chờ ô mới nhận focus; ca `a subsection that times out…` chờ tiêu đề mục nhỏ. Tạm kéo chậm focus 400 ms thì ba ca đỏ, sau sửa đều xanh.
- **Chỗ lệch bản sao** (A15, A23, canvas `1798520565-0dc5`)
  - Là một trang riêng, chưa phải tab của Soạn thảo (P-E49).
  - Ẩn: Trích dẫn, mục viết tại chỗ và Tách, Ẩn trường, trường «từ Quan hệ», trường tự tính, «Nhãn khác».
  - «Thêm hoặc bỏ mục» là một danh sách, không chia «Dùng chung» và «Theo nhãn»: `wiki_profile_get` không trả mục thuộc nhóm nào.
  - Dời mục chỉ có ở ⋯, chưa có kéo ⠿ và Alt+↑ ↓.
  - Dòng mục đã bỏ ở cuối trang, không ở chỗ cũ của mục.
- **Nợ hình** `no-hinh/P-E31.md`; ảnh ở `app/screenshots/P-E31/`.
- **Điểm nối** P-E53: đổi cách soạn mặc định ở `edit-session.svelte.ts` (`projectProfile(…, "fields")`), vẽ bài thay câu `wiki_edit.live.no_body` ở `LiveSection.svelte`.
- **Tiêu hao** Một phiên. Không có số đo hạn mức và ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
- **Câu hỏi cho TL**
  1. Muốn chia nhóm mục như A15 thì `wiki_profile_get` cần trả thêm mục nào dùng chung. Làm ở phiếu lõi nào?
  2. Số gõ kiểu «1.500» bị từ chối vì có thể là 1500 hoặc 1,5. Giữ không?
  3. Trường đã có ở một mục thì «+ Trường» của mục khác không liệt kê nữa, để một hồ sơ không có hai giá trị cho cùng trường. Đúng ý không?
  4. Trang đọc còn ghi cứng «Tình trạng tại mốc», trang soạn đã theo cờ `wiki.time`; hai trang khớp nhau khi P-F15 gộp.
  5. Trường «Hồ sơ khác» còn giữ một hồ sơ đã xóa thì thêm hồ sơ mới bị lõi từ chối, câu báo chưa bảo bỏ «Hồ sơ đã xóa» trước. Thêm câu báo riêng, hay để lõi nhận lại đích cũ?

**Đóng phiếu (TL, 30/12):** PR #1398 đã gộp vào `main` qua PR ghép #1543. Bốn câu ở Bàn giao đã trả lời ở PR.
