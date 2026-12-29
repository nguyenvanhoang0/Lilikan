# P-B78 · Cài đặt soạn thảo và mặc định cho Truyện mới

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Cài đặt, trang Truyện
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): khối Bộ công cụ mặc định giao P-B84. Sửa 23/12 (TL) theo mô phỏng #650, chủ dự án đồng ý 14:01: đo ở khe Cài đặt thật, hai màn chung dữ liệu, thêm Ẩn và Hiện lại, gộp mục đang dùng qua xem trước. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: câu ở đầu khối Mặc định cho Truyện mới. Sửa 24/12 (TL) theo mô phỏng #739, chủ dự án đồng ý 14:18: xem trước khi áp bộ của Thư viện cho Truyện có Bản riêng, ẩn mục đang dùng cũng xem trước, trùng với mục đang ẩn, câu danh sách trống, số dòng HTML. TL giữ đổi màu cho Nhãn loại theo chốt 17/12.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #739 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B78`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 96–131 | 96–131 | 196 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 195–204 | 195–204 | 33 |
| 4 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 236–279 | 236–279 | 319 |
| 5 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | Tình huống chung | 294–324 | 449 |
| 6 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | 5 · Nguyên tắc | 325–334 | 206 |
| 7 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 370–415 | 370–415 | 953 |

## Mục tiêu

Trong Cài đặt › Soạn thảo, tác giả thêm thẻ «Bến sông» vào bộ của Thư viện: báo đã có, bốn lựa chọn Gộp, Đổi tên, Giữ cả hai, Hủy. Đổi tên «Nhân vật phụ» thì thấy trước hai Truyện tham chiếu bị ảnh hưởng. Ở Cài đặt của Truyện, áp bộ của Thư viện bằng Tham chiếu rồi chuyển thành bản riêng để sửa.

## Phạm vi sửa

`app/src/lib/features/settings-writing/` (mới), `app/tests/settings-writing.spec.js` (mới), `docs/phat-trien/no-hinh/P-B78.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html` (mục 2, nhóm Soạn thảo, và mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Câu dải báo trùng tên và hành vi của bản thử ở dòng 425–447, 566–611 (`S_s`); áp bộ và chuyển bản riêng ở 654–672 (`S_b`). Số dòng tính lại 24/12.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `settings-writing` (`settings`); `story-settings` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `settings_writing.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Hai màn đọc và ghi **một chỗ giữ chung** trong bộ nhớ: đặt ở `sample.svelte.ts`, vì `sample.ts` không chứa được `$state`. Có ba danh sách theo bản thử và ba Truyện (hai Tham chiếu, một Bản riêng); số Truyện tham chiếu đếm từ dữ liệu. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Nhóm Soạn thảo** ba khối: Quy ước biên tập (công tắc Tô vai trò, nút mở bộ định dạng gọi hàm truyền vào), Chữ (phông, cỡ), Mặc định cho Truyện mới.
- Phông, cỡ và Tô vai trò **chưa có khóa thiết lập** trong `danh_muc_ma.toml`: chỉ giữ trong bộ nhớ, không tự đặt khóa.
- Trong khối Mặc định cho Truyện mới, phần Bộ công cụ chỉ là nút «Mở danh sách công cụ…» gọi hàm truyền vào; màn ở [P-B84](P-B84-bo-cong-cu-cua-truyen.md).
- **Bộ danh sách của Thư viện:** Thẻ Wiki, Nhãn loại, Loại cảnh; tìm, thêm, «Đổi tên hoặc màu…», «Ẩn…» và «Hiện lại» (có Hoàn tác). Đổi **hoặc ẩn** mục đang dùng thì qua bước xem trước (số Truyện tham chiếu, số hồ sơ hay cảnh) rồi «Áp thay đổi», có Hoàn tác; mục chưa dùng thì đổi, ẩn ngay. Cả ba danh sách đều đổi được màu và ẩn được (chủ dự án chốt 17/12, P-T12 mục 3); màu của Nhãn loại bản sao chỉ ghi «Màu mặc định», dựng như Thẻ, ghi Chỗ lệch. Màu thẻ chưa có token: tạm dùng token `--color-*` có sẵn, không viết mã màu, ghi nợ hình; mã màu lưu vào kho chờ danh mục.
- **Trùng tên** (A1.2 #103): so sau khi bỏ dấu và chữ thường, không tự gộp. «Gộp» giữ ID mục cũ, chuyển mọi chỗ dùng, số chỗ dùng sau gộp là số hồ sơ **khác nhau** (bản sao cộng thẳng hai số, ghi Chỗ lệch); mục đang dùng thì qua bước xem trước nêu số chỗ chuyển và số Truyện tham chiếu (bản sao gộp ngay, ghi Chỗ lệch). «Đổi tên» xóa ô tên, giữ hộp. «Giữ cả hai» thêm «(2)», đã có thì «(3)». «Hủy» bỏ mục mới. Còn trùng thì «Áp dụng» mờ. Trùng với mục **đang ẩn**: dải ghi thêm «đang ẩn», và «Gộp vào mục có sẵn» đồng thời hiện lại mục đó.
- **Cài đặt của Truyện** (`story-settings`, `?story=<story_id>`, mặc định «Mùa gió chướng») chỉ có khối Bộ danh sách; khối Vai trò và menu ⋯ của thẻ trên hồ sơ không dựng. Màn `settings-writing` nhận `?list=tag&focus=<id>` để mở đúng mục. Mỗi bộ ghi «Bản riêng» hoặc «Tham chiếu Thư viện». Màn hiện **chính thành phần danh sách** của Thư viện: Tham chiếu thì chỉ đọc, có «Chuyển thành bản riêng…»; Bản riêng thì sửa được tại chỗ (bản sao chỉ có dòng tóm tắt, ghi Chỗ lệch).
- **Áp bộ của Thư viện khi Truyện đang có Bản riêng** (chọn Tham chiếu hoặc Chép) qua bước xem trước: mục cùng tên nối với mục của Thư viện; mục riêng **đang dùng** ở lại, chỉ đọc khi Tham chiếu, ghi «Chỉ có ở Truyện này»; mục riêng chưa dùng thì bỏ. Có Hoàn tác. Không gỡ thẻ nào khỏi hồ sơ.
- Câu ở đầu khối: «Bộ công cụ chỉ áp cho Truyện tạo sau này. Truyện Tham chiếu theo bộ danh sách của Thư viện ngay khi bộ đó đổi.» Câu này **thay** câu dẫn sẵn có «Điểm bắt đầu cho Truyện tạo từ bây giờ…». Câu của A22 §5 chỉ nói vế đầu, ghi Chỗ lệch.
- **Tình huống** (`?state=`): màn Soạn thảo có `first` (danh sách trống), `read_only`, `locked`, `many` (200 thẻ ở Thẻ Wiki), `no_match`; Cài đặt của Truyện có `read_only`, `locked`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`, `locked`: câu của `ViewStateNotice`, lệnh ghi mờ ở cả hai. `first`: «Chưa có mục trong danh sách này. Chọn Thêm mục để bắt đầu.» (bảng Tình huống chung A22). `no_match`: câu của khối trong bản thử (dòng 431), là ô tìm đã có chữ không khớp.

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. So trùng tên bằng `foldVi` (`app/src/lib/text/fold-vi.ts`).

Kho **chưa có cột** cho màu của Nhãn loại (`wiki_type_catalog`) và cờ ẩn của Loại cảnh (`tl_scene_types`), cũng chưa có chỗ ghi Truyện đang Tham chiếu. Màn mẫu vẫn dựng đủ; phiếu lõi trước khi nối lệnh thêm các cột này. Nêu lại ở Bàn giao.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, đủ bốn lựa chọn khi trùng tên.
- [x] «ben song» trùng với «Bến sông», «do ngang» trùng với «Đò ngang»; «Bến sông 2» không trùng.
- [x] Ẩn một thẻ: rời danh sách chọn, chỗ đang dùng giữ nguyên; Hiện lại thì về như cũ.
- [x] Sửa bộ ở Thư viện: Truyện Tham chiếu đổi theo, Truyện Bản riêng giữ nguyên.
- [x] Áp bộ rồi Hoàn tác: nhãn nguồn và danh sách về như cũ.
- [x] Truyện Bản riêng có một thẻ riêng đang dùng và một thẻ riêng chưa dùng, áp Tham chiếu: xem trước nêu cả hai; thẻ đang dùng ở lại với «Chỉ có ở Truyện này»; Hoàn tác thì cả hai trở lại.
- [x] Thêm tên trùng với mục đang ẩn rồi Gộp: mục đó hiện lại.
- [x] Gộp hai thẻ cùng gắn trên một hồ sơ: hồ sơ đó đếm một lần.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: 200 thẻ cuộn trong khối, đầu khối và ô tìm đứng yên; không cuộn ngang trang ở 1.100 px, và không tràn ngang khi gốc màn rộng 595 px (khe thật của trang Cài đặt ở cửa sổ 1.100 px; `#/p` cho tới 883 px); không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - Duyệt vòng 2 Đạt mã và hình trên `0caa4c5e`, CI xanh; gộp #778 ngày 28/12 theo lệnh chủ dự án 07:18. TL ghép thử bốn PR: Node 410/410, 204 ca Playwright đạt.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Bộ định dạng vai trò (A14, còn chờ chốt mô hình), khối Vai trò ở Cài đặt của Truyện; menu ⋯ của thẻ trên hồ sơ; token màu thẻ; màn Bộ công cụ mặc định (P-B84); nhãn Chương. Nối lệnh thật (phiếu nối dây, dự kiến; lệnh mặc định phạm vi Thư viện còn chờ chốt).

## Bàn giao

- **Đã đọc:** 7/7. Đọc thêm khối mục 2, 3 của A22 bản HTML (cây khối, câu), và `wiki-usage/UsageDialog.svelte` để lấy cách trả focus khi hộp đóng.
- **Đã xong:** hai màn mẫu `#/p/settings-writing` và `#/p/story-settings` chung một chỗ giữ dữ liệu. Có đủ bốn lựa chọn khi trùng tên, xem trước khi đổi, ẩn, gộp mục đang dùng, áp bộ và chuyển bản riêng; mọi thay đổi danh sách đều Hoàn tác được.
- **Kiểm:** `lists.test.js` 8 ca, `settings-writing.spec.js` 28 ca. Màn mới nên vòng 1 chưa có mã cũ để chạy ca đỏ. Kết quả cả bộ ở thân PR.
- **Khác phiếu:** chỗ giữ chung là `sample-store.ts` dùng `createSubscriber` (như P-B66), không phải `sample.svelte.ts`: ESLint của app chưa đọc được `.svelte.ts`, và sửa cấu hình nằm ngoài phạm vi.
- **Còn mở:** Người kiểm xem hình trên Windows. Trước khi nối lệnh, lõi cần cột màu của Nhãn loại (`wiki_type_catalog`), cờ ẩn của Loại cảnh (`tl_scene_types`), chỗ ghi Truyện đang Tham chiếu, và khóa thiết lập cho phông, cỡ, Tô vai trò.
- **Sửa sau vòng 1 (26/12):** theo Quyết định TL 25/12 và mục Nên sửa.
  - Truyện đang Tham chiếu có mục riêng trùng tên với Thư viện: vẫn hiện hai dòng, không tự nối; «Áp bộ của Thư viện…» mở hộp xem trước, mục đó ở nhóm «Nối với mục cùng tên của Thư viện». Không trùng thì «Áp bộ» vẫn mờ.
  - «Giữ cả hai» ra đúng tên và màu đang có thì đóng hộp, không báo; chỉ khác màu thì là đổi màu.
  - Hai ca mới «a following story links a kept item…» và «keeping both closes quietly…» đỏ trên mã `467b2184` đã lấy `main`, xanh sau khi sửa (`playwright test settings-writing`).
  - Ghi bốn chỗ lệch hình của vòng 1 ở bảng dưới, màu Xanh lam ở nợ hình.
- **Tiêu hao:** 2 phiên; phiên tự động không xem được % hạn mức.

**Chỗ lệch bản sao** (A22 `1798042426-8033`)

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Câu dẫn Mặc định cho Truyện mới | «Điểm bắt đầu cho Truyện tạo từ bây giờ…» | Câu mới ở Hợp đồng | Phiếu |
| Bộ công cụ | Ba dòng | Chỉ «Tinh chỉnh từng công cụ», bỏ mã A10 trong câu | P-B84 làm màn |
| Màu của Nhãn loại | Mọi nhãn «Màu mặc định» | Đổi được như Thẻ | Chốt 17/12 |
| Màu | Mã màu riêng | Mượn token, thêm viền | Chưa có token màu thẻ |
| Gộp mục đang dùng | Gộp ngay, cộng hai số | Xem trước, hồ sơ trùng đếm một lần | Phiếu |
| Ẩn mục đang dùng | Ẩn ngay | Xem trước | Phiếu |
| Danh sách của Truyện | Một dòng tóm tắt, «Theo bộ của Thư viện» | Hiện chính bộ danh sách, «Tham chiếu Thư viện» | Phiếu |
| Áp bộ khi có Bản riêng | Áp ngay | Xem trước ba nhóm mục | Phiếu |
| Thẻ trên hồ sơ, Vai trò | Có | Không dựng | Phiếu |
| Áp lại bộ khi đang Tham chiếu | Không có ca này | Có mục riêng trùng tên với Thư viện thì qua xem trước rồi nối | Quyết định TL 25/12 |
| Thông báo sau «Áp thay đổi» | «Đã cập nhật … ở Thư viện và 2 Truyện tham chiếu.» | «Đã sửa ….» | Số Truyện đã nêu ở bước xem trước; câu dùng chung cho mục chưa dùng và Bản riêng |
| Công tắc Tô vai trò | Có chữ «Tắt» hoặc «Bật» bên cạnh | Không có chữ | Dùng công tắc chung của app; để lô duyệt hình quyết |
| Các hộp | Dòng đường dẫn trên tiêu đề, rộng 520 px | Dưới tiêu đề, rộng 480 px | Dùng khung `Dialog` chung, cỡ vừa; để lô duyệt hình quyết |
| Thông báo sau khi gộp | «3 chỗ dùng chuyển sang» | «3 hồ sơ chuyển sang» (Loại cảnh: «cảnh») | Cùng đơn vị với danh sách và bước xem trước |

**Câu hỏi cho TL** (đã trả lời 25/12: giữ câu chữ, đồng ý câu danh sách trống):

1. Các câu mới ở hộp xem trước áp bộ (ba nhóm «Nối với mục cùng tên của Thư viện», «Ở lại Truyện này…», «Bỏ, vì chưa dùng ở đâu») và câu gộp do tôi viết, bản sao chưa có. TL duyệt câu chữ.
2. Truyện Tham chiếu mà danh sách của Thư viện trống thì không có nút Thêm mục, nên tôi không dùng câu «Chọn Thêm mục để bắt đầu» mà ghi «Thư viện chưa có mục trong danh sách này.» Có đúng ý không?
