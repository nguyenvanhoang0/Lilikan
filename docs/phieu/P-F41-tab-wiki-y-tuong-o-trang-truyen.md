# P-F41 · Wiki và Ý tưởng của đúng Truyện ở trang Truyện, Wiki của đúng Quyển ở trang Quyển

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Wiki, Ý tưởng.
- **Bản sửa của** Không có. Gộp P-E32 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Tách 30/12 từ [P-F18](P-F18-trang-truyen-co-tab.md) theo mô phỏng [#1329](https://github.com/nguyenvanhoang0/Lilikan/pull/1329). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md). TL sửa 31/12 theo mô phỏng [#1696](https://github.com/nguyenvanhoang0/Lilikan/pull/1696). TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 0:24](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0024-ho-so-wiki.md). TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1696 đã duyệt 31/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) đã gộp #1313) ([P-F18](P-F18-trang-truyen-co-tab.md) đã gộp #1387); **Mở khóa** —

## Mục lục đọc

**17 mục · khoảng 5.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F41`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–89 | 1–89 | 439 |
| 2 | `app/src/lib/features/wiki-browse/live.ts` | dòng 66–155 | 66–155 | 382 |
| 3 | `app/src/lib/features/ideas/CaptureDialog.svelte` | dòng 59–134 | 59–134 | 281 |
| 4 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 406–469 | 406–469 | 215 |
| 5 | `app/src/lib/features/ideas/leave.ts` | dòng 1–40 | 1–40 | 171 |
| 6 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 166–173 | 166–173 | 123 |
| 7 | `docs/phieu/P-M87-ho-so-wiki-theo-quyen.md` | dòng 28–60 | 28–60 | 493 |
| 8 | `app/src/lib/features/wiki-browse/WikiBrowse.svelte` | dòng 1–90 | 1–90 | 382 |
| 9 | `app/src/lib/features/library/VolumePage.svelte` | dòng 1–69 | 1–69 | 423 |
| 10 | `docs/thiet-ke/van-ban/B3-Chi-tiet-quyen.md` | dòng 1–37 | 1–37 | 169 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 160–246 | 160–246 | 400 |
| 12 | `app/src/lib/features/wiki-browse/live.ts` | dòng 55–155 | 55–155 | 450 |
| 13 | `app/src/lib/shell/registry.ts` | dòng 10–129 | 10–129 | 620 |
| 14 | `app/src/app/router.ts` | dòng 94–110 | 94–110 | 107 |
| 15 | `app/src/app/App.svelte` | dòng 573–638 | 573–638 | 295 |
| 16 | `app/src/lib/features/wiki-browse/new-profile.ts` | dòng 50–82 | 50–82 | 108 |
| 17 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–60 | 1–60 | 434 |

## Mục tiêu

Ở trang Truyện, bấm tab «Wiki» thấy ngay hồ sơ của Truyện này, không phải ra Thư viện rồi lọc lại; «Ý tưởng» cũng vậy. Nay trang Truyện không có lối nào tới Wiki hay Ý tưởng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | Mở Wiki ở Truyện A, sang Truyện B; lượt đọc của A về trễ | không nháy, không lẫn danh sách của A |
| 3 | Hai Truyện cùng dùng một hồ sơ Dùng chung | cả hai thấy, có nhãn Dùng chung; hồ sơ riêng thì không thấy của nhau |
| 4 | Tạo ý, tạo hồ sơ từ tab, kể cả sau khi bấm «Xóa bộ lọc» | thuộc đúng Truyện này; danh sách vẫn chỉ của Truyện này |
| 5 | Mở hồ sơ, mở ý từ tab rồi quay lại | đúng tab, đúng chỗ cuộn, câu tìm còn; danh sách ở Thư viện không cuộn theo |
| 6 | Còn chữ chưa lưu ở Ý tưởng mà đổi tab | qua `leave.ts` và cổng chung, một câu hỏi |
| 7 | Tắt Wiki, tắt Ý tưởng khi đang đứng ở tab đó | tab mất, về «Quyển và Chương» |
| 8 | Truyện chưa có ý nào, chưa có hồ sơ nào | câu lần đầu, không phải «không khớp» |
| 8b | Bộ hai: Truyện mới chưa có hồ sơ, Dùng chung có 20 (MD-310) | tab có «Thêm từ Dùng chung…»: hộp danh sách có ô tìm, đánh dấu nhiều hồ sơ, bấm một lần. Tab trống thì câu lần đầu nêu số và kèm nút này. Gọi `wiki_profile_share` lần lượt; lỗi giữa chừng thì nói đã thêm mấy, còn mấy, có Thử lại |
| 8c | Trong hộp đó: hồ sơ Truyện đang dùng; hồ sơ Truyện đã có **bản riêng** ([P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md)) | mờ, ghi «Đang dùng», «Truyện đã có bản riêng»; không để một Truyện có hai Ông Sáu. Danh sách của lõi trả thêm một dấu (phiếu cho phép sửa `m02_wiki/` đúng chỗ này) |
| 8d | Thêm nhầm 20 hồ sơ | thông báo «Đã thêm 20 hồ sơ» có Hoàn tác, chỉ gỡ hồ sơ của lượt đó; hồ sơ đã có chỗ nối thì giữ và nêu tên |
| 10 | Ở cột Ý tưởng của Soạn thảo, mở một ý ra trang đầy đủ (`#/p/ideas?id=…`) | trang Ý tưởng của Thư viện, đúng ý đó: địa chỉ không có `story` thì giữ trang riêng và mọi tham số; có `story` thì mở tab của Truyện |
| 11 | «Xem cả Thư viện» rồi Lùi | về đúng tab |
| 9 | Kho chỉ đọc | đọc được, nút ghi mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/wiki-browse/`, `app/src/lib/features/ideas/`, `app/src/lib/shell/`, `app/src/app/router.ts`, `app/src/app/App.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Lõi: chỉ dấu của ca 8c ở `crates/lilikan-core/src/modules/m02_wiki/`, kèm `app/src/lib/bridge/` và tệp sinh. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- **Đúng màn của Thư viện với phạm vi khóa**, không dựng màn thứ hai; bộ lọc Truyện ẩn đi, có «Xem cả Thư viện».
- Bộ nhớ của Wiki tách theo phạm vi. Ý tưởng chưa có bộ nhớ: thêm mức tối thiểu là câu tìm và bộ lọc, không nhớ ý đang mở.
- `place` ở `registry.ts` giữ một giá trị; thêm `alsoPlaces` (không bắt buộc) cho màn có ở cả Thư viện và Truyện, để bốn nơi đang so `place` không phải sửa. Màn nhận phạm vi khóa qua `params` (chuyển từ P-F18). [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) cũng sửa sổ này: bên gộp sau lấy `main`.
- Khai cờ `wiki.prof`, `idea.quick`, chỉ xét ở trang Truyện; lệnh đọc của Wiki chạy cả khi tắt nên màn tự hỏi cờ.
- Nút tạo hồ sơ mở `wiki-new` với Truyện chọn sẵn (thêm tham số). Không ghi số cạnh tên tab.
- Phạm vi khóa nhận được cả Truyện lẫn **một Quyển** của Truyện; Phần 1 dùng mức Truyện, Phần 2 dùng mức Quyển. Mức Quyển **chỉ cho Wiki**: `idea_list` không nhận Quyển, và Ý tưởng theo Quyển ngoài miền. Có một ca đơn vị cho mức Quyển.
- Luật «thiếu Truyện thì về Thư viện» của P-F18 giữ cho Cần xử lý và Tiến độ; Wiki và Ý tưởng vừa ở Thư viện vừa ở trang Truyện nên không theo luật đó.
- `VaultIdeas.svelte` đã 890 dòng: bộ nhớ câu tìm, bộ lọc đặt ở tệp riêng. Ca 3: thử trước xem đọc theo Truyện có trả hồ sơ Dùng chung không; không có thì báo TL, không tự nối ở giao diện.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đặt Ý tưởng theo Quyển.

## Phần 2 · Wiki ở trang Quyển và chọn Quyển khi tạo hồ sơ (từ P-E32 cũ)

### Mục tiêu

Ở trang Quyển 2, tác giả mở Wiki và thấy hồ sơ của Quyển 2 cùng hồ sơ chung của Truyện, có nhãn nguồn. Tạo hồ sơ «Người gác đèn» ở Quyển 2; danh sách của Quyển 1 không có hồ sơ đó.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở Wiki từ trang Quyển 2 | hồ sơ của Quyển 2 và hồ sơ chung của Truyện, có nhãn nguồn; hồ sơ của Quyển 1 không có |
| 2 | Tạo hồ sơ từ đó | thuộc Quyển 2 |
| 3 | «Đổi Quyển…» rồi Hoàn tác; mất phản hồi, gửi lại rồi Hoàn tác | về đúng Quyển cũ ở cả hai |
| 4 | Quyển 2 tắt Wiki | không có lối vào, ô chọn Quyển không có Quyển 2 |
| 4b | Truyện tắt Wiki, Quyển 2 bật riêng | có lối vào, đọc được; nút tạo và «Đổi Quyển…» mờ, kèm «Bật Wiki cho cả Truyện để tạo và sửa hồ sơ», như hàng 5 của [P-F62](P-F62-bo-cong-cu-noi-that.md). Không đổi lõi: hồ sơ thuộc Truyện |
| 5 | Hồ sơ mở bằng địa chỉ | biết đang ở Quyển nào, «Đổi Quyển…» chọn sẵn |
| 6 | Mở hồ sơ rồi «Quay lại» | đúng danh sách của Quyển 2, đúng chỗ cuộn |

### Phạm vi sửa

`app/src/lib/features/wiki-browse/` (danh sách, ô chọn Quyển ở trang `wiki-new` của [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md)), `features/library/VolumePage.svelte` (một lối vào), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `crates/lilikan-core/src/modules/m02_wiki/commands.rs` (một trường, phiếu cho phép), `m02_wiki/tests/` và tệp sinh.

### Hợp đồng

- Dùng đúng cách khóa phạm vi và tách bộ nhớ đã dựng ở Phần 1 cho trang Truyện, với phạm vi là Quyển; không dựng cách thứ hai. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Danh sách theo Quyển và nhãn nguồn theo đúng hợp đồng của [P-M87](P-M87-ho-so-wiki-theo-quyen.md); không tự lọc ở giao diện.
- Ô chọn Quyển mặc định theo nơi mở. ⋯ ở **trang hồ sơ** có «Đổi Quyển…» gọi `wiki_profile_volume_set` (danh sách không có ⋯ ở từng hàng); Hoàn tác bằng `previous_volume_id` mà lệnh trả (lượt đầu; gửi lại thì dùng chỗ cũ màn tự giữ, theo dòng dưới).
- Quyển tắt Wiki: ẩn lối vào ở trang Quyển, không cho chọn Quyển đó; lõi trả `module.off` thì báo.
- Quyển vào Lưu trữ thì hồ sơ về Truyện ([P-M87](P-M87-ho-so-wiki-theo-quyen.md)); câu báo ở hộp Lưu trữ Quyển là của [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md).
- **Tên Quyển** ở nhãn: đọc từ `libStoryGet`, lõi chỉ trả ID.
- `WikiProfileGetRes` thêm `volume_id` không bắt buộc, như ở hàng danh sách; thiếu nó thì trang hồ sơ mở bằng địa chỉ không biết Quyển hiện tại.
- Gửi lại `wiki_profile_volume_set` trả `previous_volume_id` là chỗ **mới**: màn tự giữ chỗ cũ, nếu không nút Hoàn tác sau lượt gửi lại không làm gì (duyệt [#1197](https://github.com/nguyenvanhoang0/Lilikan/pull/1197)).

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 300 hồ sơ, 10 Quyển.
- **Ngoài miền:** quyền xem theo Quyển.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 2, 4, 5 có ca đỏ khi bỏ riêng phần đó.
- [ ] Bộ thử của P-B47, P-E06, P-E05 đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Phần 2: Đổi Quyển rồi Hoàn tác. Quyển 2 tắt Wiki: không có lối vào, không chọn được.
- [ ] Phần 2: Đi hết Mục tiêu qua lệnh thật.
- [ ] Phần 2: Mọi ca của Bảng ca. Ở tab Wiki của trang Truyện: thấy đủ hồ sơ mọi Quyển, có nhãn.
- [ ] Phần 2: **Người kiểm:** thử trên Windows với kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi màn Wiki, Ý tưởng ở Thư viện.

## Bàn giao

Điền trước khi mở PR.
