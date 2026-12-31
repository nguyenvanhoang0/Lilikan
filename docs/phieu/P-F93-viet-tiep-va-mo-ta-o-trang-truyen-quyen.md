# P-F93 · Trang Truyện, trang Quyển có «Viết tiếp» và mô tả; Quyển lưu được mô tả

- **Tạo lúc** 2026-12-31 18:15 (UTC+07:00)
- **Ảnh hưởng đến** Trang Truyện, trang Quyển, gói.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 31/12 17:59: hai trang chưa có mô tả và chưa có lối viết tiếp. Tách phần đầu trang từ [P-E82](P-E82-sap-lai-trang-truyen.md), [P-E91](P-E91-sap-lai-trang-quyen.md) để không phải chờ kiểu danh sách mới; phần mô tả Quyển là mới. TL sửa 31/12 theo mô phỏng [#1656](https://github.com/nguyenvanhoang0/Lilikan/pull/1656). TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N1), Schema, Hợp đồng, UI/UX · **Mô phỏng** #1656 đã duyệt 31/12 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E82](P-E82-sap-lai-trang-truyen.md), [P-E91](P-E91-sap-lai-trang-quyen.md)
- **Tạm giữ** (chủ dự án 31/12 18:25: «không cần tách phiếu đâu»): TL nhập lại vào [P-E82](P-E82-sap-lai-trang-truyen.md) rồi mới mở.

## Mục lục đọc

**14 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F93`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/update.rs` | dòng 30–75 | 30–75 | 144 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/update.rs` | dòng 200–290 | 200–290 | 280 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 25–60 | 25–60 | 118 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 215–245 | 215–245 | 72 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 508–535 | 508–535 | 262 |
| 6 | `app/src/lib/features/library/StoryPage.svelte` | dòng 470–594 | 470–594 | 236 |
| 7 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 34–46 | 34–46 | 77 |
| 8 | `app/src/app/App.svelte` | dòng 1485–1510 | 1485–1510 | 102 |
| 9 | `app/src/app/App.svelte` | dòng 2329–2409 | 2329–2409 | 181 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 25–99 | 25–99 | 336 |
| 11 | `app/src/lib/features/library/VolumePage.svelte` | dòng 301–415 | 301–415 | 223 |
| 12 | `app/src/app/LiveResumeCard.svelte` | dòng 1–157 | 1–157 | 558 |
| 13 | `app/src/lib/ui/basic/EditableTitle.svelte` | dòng 1–200 | 1–200 | 865 |
| 14 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 20–125 | 20–125 | 373 |

## Mục tiêu

Mở trang «Mùa gió chướng»: nút chính là «Viết tiếp · Chương 12», bấm là vào đúng con trỏ. Dưới tên có «Thêm mô tả»; bấm, gõ «Hạnh về Bến Gió tìm cha.», Enter là lưu. Trang Quyển 2 cũng vậy, với mô tả riêng của Quyển. Sao lưu rồi phục hồi: cả hai mô tả còn.

## Bất biến

1. Mô tả là dữ liệu của tác giả: đi theo sao lưu, phục hồi, nhập gói, Sao chép Truyện, dựng lại bộ tệp, gỡ Quyển rồi Hoàn tác.
2. Gói và kho tạo trước phiếu này mở được như nay, mô tả Quyển là trống.
3. Truyện, Quyển đã có mô tả thì không bao giờ bị coi là trống để dùng lại hay bỏ qua khi sao lưu.
4. «Viết tiếp» ở hai trang mở bằng cùng đường với thẻ ở Thư viện; không có cách chọn điểm thứ hai. Điểm chung nằm ngoài Truyện, Quyển này thì theo ca 2, mở ở cuối Chương đó.

## Bảng ca

| # | Tình huống | Ngắt ở đâu | Được |
|---|---|---|---|
| 1 | Điểm Viết tiếp thuộc Truyện, Quyển này | — | «Viết tiếp · Chương 12», mở đúng con trỏ |
| 2 | Điểm ở nơi khác, hoặc chưa có | — | nút ghi và mở Chương có chữ sửa gần nhất của Truyện, Quyển này |
| 2a | Có Chương nhưng chưa Chương nào có chữ; đọc giờ sửa bị lỗi | — | «Viết Chương 1»: Chương đầu còn trống theo thứ tự kể; Chương đầu của Truyện, Quyển |
| 2b | Điểm ở một bản thảo của Truyện, hay của Quyển, kể cả khi chưa có Chương nào | — | trang của nơi đó: «Viết tiếp · <tên hoặc dòng đầu>». Ca này đi trước ca 3 |
| 3 | Chưa có Chương nào | — | không có nút «Viết tiếp»; nút chính là «Chương mới» như nay |
| 4 | Mô tả: bấm để sửa, Shift+Enter xuống dòng, Enter lưu, Esc bỏ, đang ghép Telex mà bấm Enter | — | như ô tên; Enter của bộ gõ không lưu |
| 4b | Xóa hết chữ rồi lưu | — | hiện lại «Thêm mô tả»; mở lại app vẫn trống; lõi lưu là trống, không phải chuỗi rỗng |
| 5 | Mô tả bốn đoạn, tên 150 chữ cái | — | hiện ba dòng, «Xem thêm» mở đủ; bìa giữ tỉ lệ 2:3 |
| 6 | Lưu lỗi; gửi lại cùng `op_id`; kho chỉ đọc; Truyện ở Lưu trữ | giữa lượt ghi | chữ còn trong ô kèm «Thử lại»; một lượt; chỉ xem; từ chối theo luật sẵn có |
| 7 | Tạo Quyển, chỉ gõ mô tả, bấm «+ Quyển» lần nữa | — | ra Quyển mới, không mở lại Quyển kia |
| 8 | Gỡ Quyển có mô tả rồi Hoàn tác, kể cả sau khi mở lại app | — | mô tả còn |
| 9 | Sao lưu, phục hồi; nhập gói vào kho trống; Sao chép Truyện; dựng lại bộ tệp | — | mô tả đi theo |
| 9b | Gói tạo trước phiếu này | — | nhập được, mô tả Quyển trống |
| 9c | Nhập gói, hai bên khác mô tả Quyển | — | theo luật sẵn có của tên và bìa Quyển |
| 10 | Kho bản cũ mở lần đầu | giữa migration | mở lại chạy tiếp; không Quyển nào mất gì |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/` (gói, nhập, ứng viên sao lưu, dựng lại: chỉ thêm trường); **một** migration ở `docs/phat-trien/sqlite/workspace/nen/`, số kế tiếp; `docs/phat-trien/sqlite/so_chu_so_huu.toml`, dữ liệu mẫu và `kiem_tra.py` nếu cần; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `lib_volume_update`, `lib_story_update`, `lib_story_get`, phiếu cho phép); `src-tauri/src/library.rs`; `app/src/lib/features/library/` (`StoryPage`, `VolumePage`, `library-adapter`), `app/src/lib/ui/basic/` (một ô sửa nhiều dòng, dùng lại phần bắt phím và ghép Telex của `EditableTitle`; không thêm chế độ vào ô tên), `app/src/lib/samples/workspace.json`, `app/src/app/App.svelte`, `app/src/app/LiveResumeCard.svelte`, `app/src/lib/bridge/sample-commands.ts`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `volumes` thêm cột `description`, trống được. `lib_volume_update` nhận `description` như `lib_story_update`: vắng là giữ, chuỗi rỗng là xóa. `Volume` và `lib_story_get` trả trường này. Ở cả Truyện và Quyển, chuỗi rỗng lưu thành `NULL`, vì phép xét «còn trống» so với `NULL`.
- Tìm mọi chỗ kê cột của `volumes`: ít nhất `volume.rs`, `volume_undo.rs`, `update.rs`, `empty_items.rs`, `package/snapshot.rs`; danh sách đủ ghi ở Bàn giao.
- `resumeFromCard` nay không mở gì khi gọi ngoài Thư viện: đưa thành một hàm chung nhận nơi gọi.
- Chỉ sửa đầu hai trang. Danh sách, tab, menu ⋯ và thứ tự khối là của P-E82, P-E91. #1594 ([P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md)) cũng sửa hai trang: bên gộp sau lấy `main`.
- A21 không vẽ mô tả Quyển: ghi Chỗ lệch, đặt như mô tả Truyện ở B2.
- **Ca 2, 2a đọc giờ sửa bằng `lib_chapter_stages_get` sẵn có:** một lượt cho cả Truyện, để trống giờ ở Chương chưa viết. Không thêm lệnh, không đọc từng Chương.
- `VolumeSnapshot` nhận trường mới với `serde(default)`, để Hoàn tác của lượt gỡ cũ vẫn chạy.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Truyện 520 Chương.
- **Ngoài miền:** thể loại; mô tả ở thẻ trên Kệ, ở trang đọc của Lưu trữ; tìm trong mô tả; mô tả của Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 7 đến 10 qua lõi thật; ca 1, 2 ở cả hai trang.
- [ ] Mở trang không thêm lượt đọc theo số Chương.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sắp lại hai trang.

## Bàn giao

Điền trước khi mở PR.
