# P-K54 · Lõi: bỏ đáp án, khôi phục Chương rồi Hoàn tác thì mọi thứ đúng như cũ; ý đưa vào hồ sơ nhớ mục đã nhận

- **Tạo lúc** 2027-01-02 15:35 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề, Lưu trữ, Ý tưởng, Wiki.
- **Bản sửa của** Không có. TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md). Mục 3, 4. Câu cho TL ở [#1878](https://github.com/nguyenvanhoang0/Lilikan/pull/1878) (P-E42) và [#2005](https://github.com/nguyenvanhoang0/Lilikan/pull/2005) (P-F77 hàng 6). TL sửa 2/1 theo mô phỏng [#2015](https://github.com/nguyenvanhoang0/Lilikan/pull/2015). TL sửa 2/1 theo mô phỏng vòng hai [#2020](https://github.com/nguyenvanhoang0/Lilikan/pull/2020) và [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1630.md), mục 1, 2.

- **Làn** D · **Bước** Đợt 4 (lõi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Mô phỏng** #2020 đã duyệt 2/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K54`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 80–113 | 80–113 | 101 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 212–342 | 212–342 | 342 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 148–213 | 148–213 | 173 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 543–570 | 543–570 | 116 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/turn_removal.rs` | dòng 10–155 | 10–155 | 525 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/commands/adoption.rs` | dòng 60–95 | 60–95 | 142 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/commands/adoption.rs` | dòng 240–306 | 240–306 | 247 |
| 8 | `docs/phieu/P-E41-lenh-tauri-menh-de.md` | dòng 36–40 | 36–40 | 299 |

## Mục tiêu

Bỏ nhầm đáp án «Dì Tư» rồi bấm Hoàn tác: đáp án về đúng chỗ cũ, vẫn gắn hồ sơ, và mệnh đề đã đóng theo nó không báo «Cần mở lại».

Cất Chương 9 có bốn lượt và chọn ẩn lượt, khôi phục, rồi Hoàn tác lượt khôi phục: Chương về Lưu trữ và bốn lượt lại ẩn, như trước khi khôi phục.

## Bất biến

1. Hoàn tác một lượt trả đúng trạng thái ngay trước lượt đó: cùng mã, cùng thứ tự, cùng chỗ nối, cùng dấu ẩn.
2. Không trả lại được đúng như cũ thì từ chối và nói vì sao; không trả một phần.
3. Kho và gói từ bản trước mở được, thiếu dữ liệu để Hoàn tác thì như nay.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Bỏ đáp án là đáp án cuối của một mệnh đề đã đóng, rồi Hoàn tác | giữa lượt ghi | cùng mã, mọi phiên bản chữ, hồ sơ gắn, cờ đáp án cuối, thứ tự, giờ tạo; không «Cần mở lại» |
| 1b | Bỏ đáp án xong mà mất phản hồi, màn gửi lại cùng `op_id`, rồi Hoàn tác | — | lần gửi lại trả đúng đáp án đã bỏ, không trả trống; Hoàn tác như ca 1 |
| 2 | Như ca 1, nhưng trước khi Hoàn tác, mã đáp án đó đã có nội dung khác | — | `conflict.state`, không ghi gì |
| 2b | Như ca 1, hồ sơ gắn ở đáp án đã vào Lưu trữ, đã gộp, hay đã xóa vĩnh viễn | — | đáp án về, chỗ gắn theo đúng khuôn `restore_turn` (`wiki.resolve`). Đáp án trùng chữ vẫn được phép như nay |
| 2c | Bỏ «Dì Tư» đang là đáp án cuối, chọn «Hạnh» làm đáp án cuối, rồi Hoàn tác ở thông báo cũ | — | `conflict.state` («Bạn đã chọn đáp án cuối khác»), không ghi gì: không tự tạo ra hai đáp án cuối |
| 3 | Cất **Chương** có bốn lượt, chọn ẩn; khôi phục; Hoàn tác lượt khôi phục | giữa lượt ghi | bốn lượt ẩn lại |
| 4 | Như ca 3 với **Quyển**; một Chương trong đó trước đây không ẩn lượt, sau đó Truyện đổi sang «ẩn lượt khi cất» | — | từng Chương về đúng như cũ, Chương kia không bị ẩn |
| 5 | Sau khi khôi phục, tác giả thêm một lượt mới ở Chương đó rồi mới Hoàn tác | — | lượt mới theo thiết lập của Truyện như nay; bốn lượt cũ ẩn |
| 6 | Sự kiện của lượt khôi phục không còn (đã dọn, kho từ bản trước) | — | như nay, không lỗi |
| 7 | Ý đưa vào mục «Ngoại hình» của hồ sơ; rồi mục bị bỏ, hay mục cha bị bỏ; hồ sơ bị gộp | — | `wiki_idea_adoption_list` trả thêm mục đã nhận; mục không còn hay đang ẩn (kể cả vì mục cha) ở hồ sơ hiện hành thì `null` |
| 8 | Lượt đưa ý có từ trước phiếu này | — | `null`, màn mở đầu hồ sơ như nay; không suy đoán từ trường đã ghi |
| 9 | Sao lưu, phục hồi, nhập gói; gói cũ vắng trường ở ca 7 | — | còn đủ; gói cũ thì `null` |
| 10 | Gửi lại cùng `op_id`; kho chỉ đọc | — | một kết quả; `vault.read_only` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/`, `crates/lilikan-core/src/modules/m02_wiki/` (lượt đưa ý, gói), `crates/lilikan-core/src/foundation/n2_library/` (`narrative.rs`, `chapter.rs`, `chapter_moves.rs`; `archive_commands.rs` nếu cần) và bộ thử; `crates/lilikan-core/src/modules/m05_cal/tests/scene_times.rs`, `crates/lilikan-core/tests/` (`fact_package/archived.rs`, `idea_adoption.rs`, `wiki_placed_package.rs`; chỉ thêm trường mới của `NarrativeChange`, `AdoptIdea`); `src-tauri/src/` (lệnh mới, điểm nối, bộ thử); `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `docs/phat-trien/sqlite/danh_muc_ma.toml` (hai mã sự kiện); **một** migration ở `docs/phat-trien/sqlite/workspace/m02_wiki/` (ca 7); các tệp `docs/` này phiếu cho phép; `app/src/lib/bridge/sample-propositions.ts` (khớp kiểu trả về mới); tệp sinh. Không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Ca 1, 2:** theo khuôn `remove_turn`, `restore_turn` (`turn_removal.rs`) của [P-E41](P-E41-lenh-tauri-menh-de.md): `prop_answer_remove` trả trọn đáp án vừa bỏ, gồm **mọi** phiên bản chữ với `created_utc_ms`, `group_key`, hồ sơ gắn, cờ đáp án cuối; lệnh mới `prop_answer_restore` đặt lại nguyên hàng. Thứ tự xếp theo giờ của phiên bản sau cùng, nên giờ phải về đúng.
- **Ca 1b, 2c:** lượt bỏ ghi sự kiện `prop.answer_removed` (mã mới, phiếu cho phép) vào `core_events`, giữ trọn đáp án và tập đáp án cuối còn lại sau khi bỏ; gửi lại thì đọc từ đó, tìm bằng hàm chung của [P-C49](P-C49-tim-luot-gui-lai-va-dem-cau-lenh.md) nếu đã gộp. Ghi rõ `answer_version`, `answer_profile_kind`, không để giá trị mặc định của bảng.
- **Ca 3 đến 6:** `NarrativeChange` mang thêm mã lượt đang được hoàn tác. Lúc khôi phục, M6 ghi một sự kiện `prop.turns_restored` (mã mới, phiếu cho phép) vào `core_events` của lượt đó, `items` là `{ turn_id, hidden }` của **mọi** lượt rời trạng thái `chapter_archived`, kể cả lượt vốn không ẩn. Lúc Hoàn tác: lượt có trong sự kiện theo sự kiện, lượt khác theo `hide_turns`, rồi tới thiết lập của Truyện. Không có sự kiện thì như nay. Ghi sự kiện cả khi Mệnh đề đang tắt; lượt đã `scene_deleted` và đang ẩn thì giữ ẩn. N2 không biết gì về lượt của mệnh đề.
- **Ca 7, 8:** `wiki_adoptions` thêm cột mục nhận, trống được; `WikiIdeaAdoptReq` thêm `section_code` tùy chọn để màn nói rõ mục, lõi không tự suy từ `fields`. Trường vắng được ở cả JSON cũ lẫn kiểu TS. Mục kiểm bằng `ensure_section` như `adopt_field`: có sẵn thì dùng, có trong danh mục thì thêm, lạ thì `input.invalid`; so cả trường này khi gửi lại `op_id`. Chỉ `wiki_idea_adoption_list` trả trường này; hợp đồng đọc `wiki.v1` không đổi.
- Số migration của `m02_wiki`: [P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md) (#1966) giữ `0008`, [P-K50](P-K50-go-luot-dua-y-vao-wiki.md) (#1999) giữ `0009`; bên gộp sau lấy số kế, sửa `LATEST` ở `tests/migration.rs`. [P-C49](P-C49-tim-luot-gui-lai-va-dem-cau-lenh.md), [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md) sửa `archive_commands.rs`, [P-K22](P-K22-gop-ho-so-giu-du-truong.md) sửa gói của Wiki: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-08.
- **Ngoài miền:** khôi phục một **cảnh** rồi Hoàn tác ([P-K56](P-K56-xoa-canh-giu-luot-menh-de.md) ca 7); Hoàn tác qua lần mở app khác với dữ liệu đã dọn; màn mở đúng mục ([P-F77](P-F77-don-sau-dot-1500.md), [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) nối sau).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 so trọn trạng thái trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thêm, sửa đáp án ở màn ([P-F34](P-F34-menh-de-sua-sau-khi-tao.md)).

## Bàn giao

Điền trước khi mở PR.
