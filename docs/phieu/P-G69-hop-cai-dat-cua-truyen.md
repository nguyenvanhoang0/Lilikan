# P-G69 · Cài đặt của Truyện: kiểu ngoặc kép và số của Chương đầu tiên theo từng Truyện

- **Tạo lúc** 2026-12-31 16:20 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Soạn thảo, mọi nơi hiện số Chương, xuất.
- **Bản sửa của** Không có. chủ dự án chốt 31/12 16:06, câu 42, 43 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md); MD-265, MD-270. TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md). TL sửa 31/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2130.md). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). TL sửa 31/12 theo mô phỏng [#1774](https://github.com/nguyenvanhoang0/Lilikan/pull/1774). TL sửa 31/12 theo mô phỏng [#1781](https://github.com/nguyenvanhoang0/Lilikan/pull/1781). TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6, N2), Hợp đồng, UI/UX · **Mô phỏng** #1781 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E57](P-E57-cai-dat-soan-thao-that.md) đã gộp #1605); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G69`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/setting.rs` | dòng 1–136 | 1–136 | 572 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 93–99 | 93–99 | 43 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 620–662 | 620–662 | 218 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 470–500 | 470–500 | 132 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 105–138 | 105–138 | 158 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/use_targets.rs` | dòng 20–50 | 20–50 | 216 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/citations/reader.rs` | dòng 75–104 | 75–104 | 202 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 160–182 | 160–182 | 77 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/received.rs` | dòng 60–211 | 60–211 | 549 |
| 10 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 170–210 | 170–210 | 90 |
| 11 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 286–326 | 286–326 | 156 |
| 12 | `app/src/lib/features/structure/renumber.ts` | dòng 20–45 | 20–45 | 136 |
| 13 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 112–126 | 112–126 | 83 |
| 14 | `app/src/lib/features/library/draft-moves.ts` | dòng 86–112 | 86–112 | 175 |

## Mục tiêu

⋯ của Truyện có «Cài đặt của Truyện…». Truyện A gõ ngoặc cong “ ”, Truyện B gõ ngoặc thẳng " ": đổi Truyện là phím ngoặc đổi theo. Truyện B viết tiếp một bộ đã đăng nơi khác, nên đặt Chương đầu tiên là 41: trang Truyện, tab, Mở nhanh, Tiến độ, tệp xuất đều ghi Chương 41, 42, 43.

## Bất biến

1. Số Chương vẫn tính từ thứ tự, không lưu theo từng Chương; đổi số đầu chỉ cộng thêm vào dãy chính.
2. Dãy ngoại truyện vẫn từ 1. «Thứ tự kể» dùng để so sánh, xếp hàng không đổi.
3. Đổi hai thiết lập này không sửa một chữ nào trong bài.
4. Truyện chưa đặt gì thì mọi thứ y như trước phiếu này.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | Tạo Truyện mới | nhận kiểu ngoặc mặc định của máy lúc tạo; đổi mặc định của máy sau đó không đổi Truyện này |
| 2a | Máy đặt ngoặc thẳng, bấm tạo Truyện hai lần liền; sao lưu tự động khi Truyện còn trống | một Truyện trống, ngoặc thẳng; Truyện trống không vào danh sách sao lưu |
| 2b | Truyện có từ trước phiếu này | theo mặc định của máy cho tới khi đặt riêng |
| 2c | Bản thảo ở Thư viện, không thuộc Truyện nào | theo mặc định của máy |
| 3 | Hai khung mở hai Truyện khác kiểu ngoặc | mỗi khung theo Truyện của nó; đổi thiết lập thì khung đang mở theo ngay, không phải mở lại |
| 4 | Đổi số đầu từ 1 thành 41 ở Truyện 20 Chương có hai ngoại truyện | hộp ghi trước «Chương 1–20 thành 41–60»; xong có Hoàn tác (gọi lại `cfg_scope_set` với giá trị cũ, `op_id` mới; không lệnh mới); ngoại truyện vẫn 1, 2 |
| 5 | Gõ «45» ở Mở nhanh; kết quả ở Tìm kiếm | ra Chương ghi số 45; Tìm kiếm nay chỉ hiện tên Chương, không thêm số ở phiếu này; chỗ nào của nó đã hiện số (bên gộp sau) thì theo số mới |
| 5b | Số đầu 41: xem trước lượt dời, gom Chương; nhãn Chương đọc lỗi; tạo Chương từ bản thảo ở đầu Truyện; chân trang Soạn thảo | xem trước khớp số sau khi dời; không khóa lượt dời vì «số không bắt đầu từ 1»; báo «Chương 41»; chân trang theo thứ tự kể, «1 / 20» |
| 6 | Lần đăng đã ghi từ trước khi đổi số | giữ số lúc ghi, như khi dời Chương |
| 7 | Số 0; số âm, chữ, trên 99.999 | 0 được (bộ có Chương 0); còn lại báo ngay ở ô, không ghi |
| 7b | Nhập tệp Chương 41 đến 60 vào Truyện mới với số đầu 41 ([P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)) | Truyện có số đầu 41, ghi trong cùng giao dịch nhập; phiếu nào gộp sau thì nối |
| 8 | Quyển, Truyện ở Lưu trữ; kho chỉ đọc; gửi lại cùng `op_id` | hai khóa này chỉ nhận phạm vi Truyện; từ chối theo luật sẵn có; một lượt |
| 9 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đi theo Truyện |
| 10 | Truyện 3.000 Chương | thời gian đọc danh sách không quá 1,1 lần nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/`, `crates/lilikan-core/src/foundation/n2_library/`, và mọi nơi khác đang tự tính số Chương (sáu chỗ có `main_seq`: `n2_library/chapter.rs`, `story.rs`, `archive_list.rs`, `m01_idea/use_targets.rs`, `m02_wiki/citations/reader.rs`, `n1_vault/import/items.rs`), kèm bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml` (hai khóa ở `[setting.scope]`, phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `cfg_scope_set`, `lib_chapter_list`, phiếu cho phép); `src-tauri/src/configuration.rs`; khi P-G35 đã gộp: trường số Chương đầu của `vault_file_import`, `src-tauri/src/import_export.rs`, `n1_vault/manuscript/`; `app/src/lib/features/library/` (mục ⋯ và hộp, `draft-moves.ts`), `app/src/lib/features/structure/` (`renumber.ts`, `LiveChapters.svelte`), `app/src/lib/editor/`, `app/src/app/StudioPage.svelte`, `app/src/lib/features/settings-writing/` (một câu), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` (§3.3, thêm «bắt đầu từ số của Truyện, mặc định 1»), `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` (dòng «Kiểu ngoặc kép…»: Truyện, mặc định theo máy); tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `cfg_scope_set` mở thêm hai khóa: `ed.quote_style` (cùng tập giá trị với khóa của máy) và `lib.first_chapter_no` (số nguyên, mặc định 1). Tác giả tự đặt thì lưu ở `scope_settings` như `lang.default`. **Lúc tạo Truyện** thì kiểu ngoặc của máy ghi vào bộ mặc định đã nhận (`story_received_defaults`), không vào `scope_settings`, nếu không Truyện trống bị coi là đã chỉnh riêng (ca 2a). Phép so và làm mới Truyện trống dùng cùng giá trị đó. Truyện không có dòng nào thì theo máy (ca 2b).
- **Thứ tự đọc `ed.quote_style`:** `scope_settings` của Truyện, rồi `story_received_defaults`, rồi `local_settings` của máy, rồi mặc định danh mục. Khóa vẫn còn ở `[setting.local]` và thêm ở `[setting.scope]`. `Selections::defaults` nay rơi thẳng về danh mục, `StoryDefaults::current` không đọc `local_settings`: sửa cả hai, chỉ cho khóa này. `validate` chỉ nhận phạm vi Truyện cho hai khóa; `lang.default` giữ như nay. Lấy từ máy thì nguồn trả về là `ScopeSource::Local`, không phải `Catalog`. `archive_list.rs` đọc số đầu bằng `read_scope_setting_including_archived`, vì Truyện có thể ở Lưu trữ.
- Số đầu cộng ở **một** hàm của N2; nơi khác gọi hàm đó hoặc đọc số đã tính, không viết phép cộng lần hai. Giao diện đang tự đánh số ở `numberChapters`: `LibChapterListRes` thêm `first_chapter_no`, hàm đó nhận số này. Có một ca so số ở mọi lệnh trả số Chương trên cùng một Truyện.
- Hợp đồng đọc `*.v1` không đổi: số ở đó là thứ tự kể.
- Ô «Kiểu ngoặc kép» ở Cài đặt soạn thảo **thay** câu «Áp cho mọi Truyện trên máy này.» bằng «Dùng cho Truyện mới, bản thảo ở Thư viện và Truyện chưa đặt riêng. Đổi riêng ở ⋯ › Cài đặt của Truyện.»
- Hộp dựng theo «Cài đặt của Truyện» ở A0, chỉ hai mục này, và chỉ hai kiểu ngoặc cong, thẳng (A0 vẽ thêm « »); các mục khác của A0 để đợt 6, ghi Chỗ lệch. Ngôn ngữ của Truyện vẫn ở hộp «Ngôn ngữ…» của [P-F05](P-F05-menu-tai-lieu-du-lenh.md).
- [P-F13](P-F13-ngoai-truyen-so-rieng.md) sửa cùng chỗ đánh số: bên gộp sau lấy `main`. Tên tệp xuất theo số này ([P-G29](P-G29-tep-xuat-mang-so-chuong.md)).
- Số Chương dùng đoạn SQL chung ở ca 11 của [P-G66](P-G66-bon-cho-nho-o-loi.md); phiếu đó chưa gộp thì bên gộp sau nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** số đầu riêng cho từng Quyển; đổi dấu ngoặc đã có trong bài.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Lõi: hai khóa, đánh số
- [x] Hộp Cài đặt của Truyện, vùng viết
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 qua lệnh thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1816 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1816 đã duyệt Đạt.

## Không làm

Các mục khác của Cài đặt của Truyện.

## Bàn giao

**Trạng thái (1/1):** xong lõi và giao diện, trừ ca 7b. Đã đọc 14/14. Đọc thêm: `local.rs`, phần còn lại của `scope.rs` (nối khóa của máy).

**Đã làm**

- `cfg_scope_set` nhận `ed.quote_style`, `lib.first_chapter_no`, chỉ ở Truyện. Kiểu ngoặc nối một chỗ ở `selections_at`, nên bản chụp lúc tạo Truyện cũng theo máy.
- Một đoạn SQL đánh số ở `n2_library/numbering.rs`, năm câu chép nhau nay dùng nó (trùng ca 11 của P-G66).
- Trang Truyện có nút ⋯ với «Cài đặt của Truyện…». Kiểu ngoặc ghi ngay khi chọn; số đầu có xem trước, ghi xong hộp đóng và có Hoàn tác. Hoàn tác gửi `null` khi trước đó Truyện chưa đặt riêng.
- Soạn thảo đọc kiểu ngoặc theo Truyện của từng khung, đọc lại sau mỗi lượt đổi. Chân trang dùng `position_no`.

**Ca → bộ thử:** 2, 2a, 2b, 7, 8: `story_settings.rs` (lõi), `src-tauri/.../story_settings.rs`. 4, Lưu trữ, 10: `first_number.rs`. 9: `import_package/config.rs`. Số giống nhau ở mọi lệnh và cầu mẫu so với lõi: `src-tauri/.../story_settings.rs`, `sample-story-settings.test.js`, cùng tệp `p-g69/story-settings.json`. 1, 2b, 2c, 3, 4, 5, 5b, 7, 8: `story-settings.spec.js`; 5b còn ở `renumber.test.js`.

**Ca 10, đo 3.000 Chương** (bản gỡ lỗi, trung vị 60 lượt): câu cũ 13,0 ms; câu ở danh sách Chương 12,4 ms; câu ở Kệ, Ý tưởng, nguồn 14,0 ms, tức 1,08 lần.

**Chưa có**

- Ca 7b chờ P-G35 (#1797).
- Ca 6: kho chưa có chỗ ghi số lúc đăng, [P-G88](P-G88-lan-dang-giu-so-chuong.md) thêm và nối ở ca 6 của phiếu đó.

**Khác phiếu:** trang Lưu trữ cộng số đầu trong SQL, không gọi `read_scope_setting_including_archived`, để không đọc thiết lập theo từng Truyện.

**Ngoài Phạm vi sửa:** `app/src/app/DocPane.svelte` (truyền kiểu ngoặc tới trình soạn), `tools/ci_scope.sh` (một dòng tệp mẫu).

**Bộ thử cũ đổi kỳ vọng:** `scope_set.rs` ca 4; `rebuild/tests/restore/library.rs` (50 thành 54 dòng); `live-writing-settings.spec.js` (Truyện tạo trước khi đổi máy nay giữ kiểu đã nhận, đúng ca 2).

**Chỗ lệch hình:** `no-hinh/P-G69.md`.

**Đã chốt:** giới hạn 99.999 giữ là hằng ở `setting.rs` (và `story-settings.ts`), TL chuyển vào `tham_so_mac_dinh.toml` sau khi gộp (TL 1/1 17:48).

**Câu hỏi cho TL:** bài hồ sơ Wiki của Truyện vẫn theo kiểu ngoặc của máy, vì `wiki-edit/` ngoài Phạm vi sửa. Có cần theo Truyện không?

**Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 2/1):** PR #1816 đã gộp vào `main` qua PR ghép #1935. Kiểu ngoặc và số Chương đầu theo từng Truyện. Ba mục Nên sửa ở P-C50 hàng 12.
