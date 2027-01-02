# P-G68 · Timeline độc lập: dời, xóa cảnh chạy được; đổi tên, cất và lấy lại cả Timeline

- **Tạo lúc** 2026-12-31 14:50 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Lưu trữ.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 14:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1414-luu-tru-xoa.md), MD-273; lỗi lõi do người làm và người duyệt [#1557](https://github.com/nguyenvanhoang0/Lilikan/pull/1557) (P-F27) tìm ra và chạy lại trên kho thật. TL sửa 31/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1530.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/2112-timeline.md), HD-398, HD-399. TL sửa 1/1 theo mô phỏng [#1730](https://github.com/nguyenvanhoang0/Lilikan/pull/1730). TL sửa 1/1 theo mô phỏng [#1741](https://github.com/nguyenvanhoang0/Lilikan/pull/1741). TL sửa 1/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1330.md). [đối chiếu giao diện 2/1 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0310-timeline.md), HD-523, HD-524. [đối chiếu mục đích 2/1 5:26](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0526-timeline.md), MD-401. TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md). [đối chiếu giao diện 2/1 12:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1212-kiem-tra.md), HD-555.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng, UI/UX · **Mô phỏng** #1741 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md) đã gộp #1557); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G68`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 1–215 | 1–215 | 783 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/timeline.rs` | dòng 100–230 | 100–230 | 431 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 857–891 | 857–891 | 124 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 55–164 | 55–164 | 744 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 215–252 | 215–252 | 106 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 404–425 | 404–425 | 95 |

## Mục tiêu

Tạo «Biên nien Bến Gió» ở Thư viện, ghi năm sự kiện, xóa một, dời một, đổi tên thành «Biên niên Bến Gió», rồi cất cả Timeline và lấy lại. Nay xóa và dời đều báo lỗi, không có lối đổi tên hay cất.

## Bất biến

1. Cất một Timeline không mất mục nào; lấy lại thì đủ như cũ, đúng thứ tự.
2. Timeline của Truyện không cất riêng được: nó đi theo Truyện.
3. Mục đã cất riêng từ trước vẫn ở Lưu trữ sau khi lấy lại Timeline.
4. Truyện: mọi hành vi như nay.
5. Timeline ở Lưu trữ thì mọi lượt ghi lên nó và lên mục của nó trả `notfound.archived`, không ghi (như Bất biến 3 của P-M49 cho Arc).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | **Trên kho thật:** `tl_scene_move`, `tl_scene_archive`, lấy lại, ở Timeline độc lập | chạy như ở Truyện; nay `input.invalid` vì `FactsShift` coi ID Thư viện là ID một Truyện |
| 1b | Mọi điểm nối nghe cảnh đổi (Dữ kiện theo mốc, Mệnh đề, Lịch) với ngữ cảnh Thư viện | bỏ qua khi mô-đun không có dữ liệu ở ngữ cảnh đó; lỗi khác vẫn quay lui cả lượt |
| 2 | ⋯ của Timeline độc lập: «Đổi tên…» | bôi sẵn tên cũ, có Hoàn tác; ⋯ của Timeline ở Truyện cũng có |
| 3 | ⋯: «Lưu trữ» | hộp ghi «12 mục, trong đó 5 mục thuộc 2 Arc. Arc vẫn còn ở các Timeline khác.»; cất cả Timeline trong một lượt, có Hoàn tác; danh sách hết hàng đó |
| 3b | Hai Timeline độc lập dùng chung một Arc, cất một | Arc còn ở Timeline kia, số thành viên không đếm mục của Timeline đã cất; lấy lại thì đủ thành viên như cũ |
| 4 | Trang Lưu trữ | có hàng Timeline: tên, số mục; «Khôi phục» về đúng chỗ |
| 4b | Một mục đã cất riêng, nay Timeline của nó cũng ở Lưu trữ | vẫn có hàng, ghi «Timeline đang ở Lưu trữ»; Khôi phục mờ kèm lý do, lõi từ chối và nêu Timeline |
| 5 | Timeline đang mở ở Soạn thảo hay ở tab khác thì bị cất | màn đó nói Timeline đã vào Lưu trữ, có lối mở Lưu trữ |
| 6 | Hồ sơ Wiki, ý nối tới mục trong Timeline đã cất | nối còn, ghi «đang ở Lưu trữ» như mục cất riêng |
| 5b | Tab cũ còn mở, hay lượt gửi chậm: thêm, sửa, dời, đổi tên, gắn Arc, nối ý vào mục trong Timeline đã cất | lõi từ chối `notfound.archived`; chữ đang nhập ở hộp còn nguyên. Nay hàm ghi chỉ xét trạng thái của **cảnh** nên vẫn ghi được |
| 7 | Gửi lại cùng `op_id`; kho chỉ đọc; sao lưu, phục hồi, nhập gói khi Timeline đang cất | một kết quả; từ chối; đi theo, vẫn cất |
| 8 | Hộp xóa Arc ở Timeline độc lập | nêu số thành viên như ở Truyện (câu người làm để lại ở #1557) |
| 9 | Bộ lệnh mẫu | cho phép và từ chối đúng như lõi; có một chuỗi lệnh chạy ở cả hai bên |
| 10 | Mở danh sách Timeline lần đầu: chưa chọn mục nào, nửa phải trống (HD-398) | chọn sẵn mục đầu, con trỏ không đổi chỗ; là một lựa chọn của khung danh sách để màn khác dùng lại |
| 11 | Tạo Timeline xong (HD-399) | con trỏ vào tên Timeline mới |
| 12 | Kho đang bị chương trình khác giữ: Timeline, danh sách và cột Kiểm tra (HD-555) chỉ có «Thử lại» (HD-523) | có «Mở lại kho»: dời `features/library/LoadError.svelte` xuống `app/src/lib/ui/` rồi ba màn cùng dùng (từ P-C43, tính năng nhập tính năng khác thì CI đỏ) |
| 13 | Danh sách đọc lại bị lỗi: thẻ báo chạm tiêu đề, đẩy cả danh sách xuống 92 px (HD-524) | một hàng ở đúng chỗ của dải «chỉ đọc», cùng khoảng cách |
| 14 | Kho chưa có Truyện, bấm «+ Timeline» để lập dàn ý: hộp chọn sẵn «Độc lập», ghi 30 cảnh xong mới biết không đưa vào Truyện được (MD-401) | hộp có dòng «Lập dàn ý cho một Truyện? Tạo Truyện trước», kèm nút tạo Truyện rồi mở Timeline của nó; Timeline độc lập vẫn tạo được. Tên đã gõ ở hộp là tên **Timeline**, Truyện để chưa đặt tên |
| 14b | Ca 14, Truyện tạo xong mà Timeline lỗi; «Thử lại» | chỉ tạo Timeline trong Truyện vừa tạo, không thêm Truyện thứ hai |

## Phạm vi sửa

`app/src/lib/features/writing-checks/` (chỉ ca 12); `crates/lilikan-core/src/modules/m07_facts/shift.rs` và điểm nối cảnh cùng loại ở mô-đun khác khi ca 1b cần; `app/src/lib/ui/` (ca 10, 12), `app/src/lib/features/scene-forms/` (ca 11), `app/src/lib/features/library/`, `app/src/app/` (ca 12, 14), `crates/lilikan-core/src/modules/m04_tl/`, `crates/lilikan-core/src/foundation/n2_library/archive_list.rs`, `src-tauri/src/library.rs` (danh sách Lưu trữ, tên do vỏ ghép), `crates/lilikan-core/src/contracts/timeline.rs`, `crates/lilikan-core/src/modules/m01_idea/uses.rs`, `m02_wiki/` (chỉ chỗ đọc trạng thái mục nối, ca 6) và bộ thử; một loại ở `[kind]` và một mã ở `[event_kind]` của `danh_muc_ma.toml` (phiếu cho phép); không migration; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh mới ở Hợp đồng, `tl_timeline_rename`, mô tả `vault_archive_list`, phiếu cho phép), `docs/phat-trien/hop-dong/doc/timeline.v1.toml` cùng schema, bản giả (cờ ở ca 6, phiếu cho phép); `src-tauri/src/`; `app/src/lib/features/timeline/`, `app/src/lib/features/archive/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Ca 1 làm trước, một commit riêng.
- Theo cách [P-M49](P-M49-luu-tru-arc.md) đã làm với Arc: Timeline độc lập là một loại `tl_timeline` ở `objects`, đăng ký lúc tạo; Timeline cũ đăng ký ở lượt cất đầu tiên. Cất và lấy lại đi qua `archive::archive`, `archive::restore` với đúng một mục, nên danh sách Lưu trữ và luật gửi lại dùng chung. Từng mục bên trong không đổi trạng thái; nơi đọc cảnh lọc theo Timeline.
- Gói cũ không có dòng đối tượng của Timeline thì coi như đang dùng.
- Lệnh mới `tl_timeline_archive` { `op_id`, `context_id`, `timeline_id` } và `tl_timeline_restore`; đổi tên dùng lệnh P-F27 đã thêm, nay phải **nhận lại lượt gửi trùng** theo `op_id` (đang bỏ qua). `op_id` và tên cũ ghi ở `core_events` bằng loại sự kiện mới `tl.timeline_renamed`, theo mẫu `version.renamed`. Req thêm `expected_name?`, khác tên hiện tại thì `conflict.state`; Res trả `previous_name`. Hoàn tác là gọi lại với tên cũ kèm `expected_name`.
- Lệnh đọc mới `tl_timeline_archive_preview` { `context_id`, `timeline_id` } trả { `scene_count`, `arc_count`, `arc_scene_count` } cho hộp ở ca 3.
- Cất Timeline **của Truyện**: `input.invalid`. Khôi phục một cảnh khi Timeline của nó đang ở Lưu trữ: `conflict.state`, `fields` nêu ID Timeline.
- Ca 6: hợp đồng đọc Timeline trả thêm «Timeline đang ở Lưu trữ» cho mục nối; Ý tưởng, Wiki chỉ đọc cờ đó.
- A25 mục 3 chưa vẽ hai lệnh này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** xóa vĩnh viễn; chép Timeline sang Truyện ([P-K52](P-K52-dua-timeline-doc-lap-vao-truyen.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần 1: ca 1, 1b
- [ ] Phần 2: đổi tên, cất, lấy lại
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua IPC trên kho thật, đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Kéo cảnh giữa hai Timeline.

## Bàn giao

Điền trước khi mở PR.
