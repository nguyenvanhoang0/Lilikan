# P-K55 · Truyện mới có danh sách «Trước khi viết»: mỗi dòng là một lối tắt tới đúng chỗ đặt

- **Tạo lúc** 2027-01-02 17:30 (UTC+07:00)
- **Ảnh hưởng đến** Trang Truyện.
- **Bản sửa của** Không có. Chủ dự án thêm 2/1 17:16 khi chốt câu 67 ([Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)). Danh sách dòng ở hàng 2, 3 và cách ẩn do TL đề xuất. TL sửa 2/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1730.md), mục 1, 2, 3, 4, 9. TL sửa 2/1 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1930.md), mục 6.

- **Làn** B · **Bước** Đợt 5 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E82](P-E82-sap-lai-trang-truyen.md), [P-F62](P-F62-bo-cong-cu-noi-that.md), [P-U13](P-U13-muc-tieu-viet-dung-truyen.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K55`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 510–640 | 510–640 | 293 |
| 2 | `app/src/lib/features/library/StorySettingsDialog.svelte` | dòng 1–60 | 1–60 | 375 |
| 3 | `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md` | dòng 207–211 | 207–211 | 80 |
| 4 | `docs/phieu/P-G69-hop-cai-dat-cua-truyen.md` | dòng 68–80 | 68–80 | 405 |

## Mục tiêu

Bấm «+ Tạo Truyện»: vào thẳng trang Truyện như nay, nút chính vẫn là «+ Chương 1». Ngay dưới có khối «Trước khi viết»: «Kiểu ngoặc kép · Cong», «Bộ công cụ · Kết hợp, theo mặc định», «Mục tiêu viết · Chưa đặt»… Bấm «Bộ công cụ» là tới đúng màn đó, bấm Quay lại thì về đúng dòng vừa bấm. Không muốn đặt gì thì cứ viết, khối tự thu lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Truyện chưa Chương, bản thảo nào từng có chữ | khối hiện dưới đầu trang, sau nút chính; không chặn, không hỏi, không đòi làm xong. Màn chỉ xét cờ `ever_written` của `lib_chapter_stages_get`: Truyện từng có lượt ghi chữ ở một Chương hay bản thảo nào, kể cả bài ở Lưu trữ (`word_count` của Truyện nay luôn trống) |
| 2 | Nhóm «Cài đặt của Truyện» | mỗi dòng: tên, **giá trị đang dùng**, bấm thì tới đúng chỗ. Tên Truyện (sửa tại chỗ); Ảnh bìa và mô tả; Ngôn ngữ (ca 2b); Kiểu ngoặc kép; Số của Chương đầu tiên; Bộ công cụ (cách viết và gói); Mục tiêu viết |
| 2b | Truyện mới, chưa có bài nào, muốn viết tiếng Anh | hộp «Cài đặt của Truyện» có thêm mục «Ngôn ngữ của Chương, ý tưởng, hồ sơ tạo sau», ghi `lang.default` bằng `cfg_scope_set` sẵn có; dòng Ngôn ngữ mở hộp này. Cùng một giá trị với ô ở hộp «Ngôn ngữ…» của [P-F05](P-F05-menu-tai-lieu-du-lenh.md) |
| 2c | Hành trình viết đang tắt ở Thư viện (kho mới cài, cách viết «Kết hợp») | dòng ghi «Mục tiêu viết · Hành trình viết đang tắt»; bấm thì mở Cài đặt › Công cụ đúng công tắc ([P-F62](P-F62-bo-cong-cu-noi-that.md) hàng 12d), Quay lại về đúng dòng |
| 3 | Nhóm «Chuẩn bị nội dung» | chỉ có dòng của công cụ **đang bật**: «Ghi nhân vật đầu tiên» (Wiki), «Lập dàn ý» (Timeline), «Ghi ý tưởng»; kèm «Nhập bản thảo có sẵn…» khi [P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md) đã gộp, chọn sẵn Truyện này |
| 4 | Dấu xong | tự có khi dữ liệu thật đã có: đã đặt tên, đã có bìa hay mô tả, đã đổi khỏi mặc định, đã có mục tiêu, đã có hồ sơ, cảnh, ý. Dòng đang theo mặc định ghi «theo mặc định», không ghi như một việc còn thiếu |
| 5 | Bấm một dòng rồi Quay lại, đóng hộp, hay Esc | về trang Truyện, con trỏ ở đúng dòng đó, giá trị đã mới |
| 6 | Viết chữ đầu tiên ở một Chương hay bản thảo của Truyện; về sau xóa hết chữ | lần sau mở trang Truyện thì khối không còn, xóa hết chữ cũng không tự hiện lại. Mở từ ⋯ («Trước khi viết…») thì hiện **tới lúc rời trang**, không ghi gì |
| 6a | Cất hết Chương của Truyện đã viết; xóa hết chữ ở một bản thảo | `ever_written` vẫn đúng, khối không hiện lại |
| 7 | Bấm «Ẩn» ở khối khi Truyện chưa có chữ | ẩn với Truyện này, có Hoàn tác; mở lại app vẫn ẩn. Mở từ ⋯ thì bỏ dấu ẩn, từ đó theo luật thường |
| 7b | «Ẩn» ở Truyện còn trống, về Thư viện, bấm «+ Tạo Truyện» | vẫn một Truyện, khối hiện lại; Truyện trống không vào danh sách sao lưu tự động |
| 8 | Nhập gói, nhập bản thảo, Sao chép Truyện đã có chữ | không tự hiện |
| 9 | Một giá trị đọc lỗi | riêng dòng đó ghi «Chưa đọc được», vẫn bấm được; các dòng khác như thường |
| 10 | Kho chỉ đọc; Truyện ở Lưu trữ | không hiện |
| 11 | 1.100 px; cửa sổ cao 620 px; trình đọc màn hình | một cột, không đẩy nút chính ra ngoài khung nhìn; là một danh sách có tên, mỗi dòng đọc cả tên lẫn giá trị |

## Phạm vi sửa

`app/src/lib/features/library/` (một thành phần mới, chỗ gắn ở `StoryPage.svelte`, mục ở ⋯), `app/src/app/App.svelte` (nối lối tới Bộ công cụ, Mục tiêu viết, Wiki, Timeline, Ý tưởng), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json` và `en.json` nếu đã có, `app/tests/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa ẩn khối theo Truyện, phiếu cho phép) và chỗ nhận khóa ở `crates/lilikan-core/src/foundation/n6_framework/configuration/`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh; `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` và một trường `ever_written` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép). Không migration, không lệnh mới.

## Hợp đồng

- **Chỉ là lối tắt:** không dựng lại màn đặt nào trong khối; mọi giá trị đọc bằng lệnh sẵn có. Dòng nào chưa có nơi đặt thật thì không hiện.
- Trạng thái ẩn là thiết lập riêng của Truyện, ghi bằng `cfg_scope_set` vào `scope_settings`. `has_story_overrides` (`configuration/scope.rs`) coi mọi dòng ở đó là chỉnh riêng, nên phải **bỏ qua đúng khóa này**; lúc mở lại Truyện trống, `refresh_story_defaults` xóa dòng ẩn (ca 7b).
- Khối trống của [P-E82](P-E82-sap-lai-trang-truyen.md) hàng 3 giữ nguyên câu và hai nút; khối này đứng ngay dưới.
- Chưa có trong canvas: ghi Chỗ lệch. Câu «Bạn muốn bắt đầu bằng việc gì?» ở Hồ sơ sáng tác mục 7.1 là căn cứ của nhóm ở hàng 3.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** tác giả tự thêm dòng, đổi thứ tự dòng; danh sách cho Quyển; nhắc lại khi đã ẩn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Từ trang Truyện mới, đặt được mọi dòng ở hàng 2 mà không phải tự tìm màn nào.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hộp hỏi khi tạo Truyện (câu 67).

## Bàn giao

Điền trước khi mở PR.
