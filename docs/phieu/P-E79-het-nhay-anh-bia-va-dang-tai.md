# P-E79 · Hết nháy: ảnh bìa đứng yên, «Đang tải…» không chớp, mở màn nào cũng một nhịp

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** mọi màn dùng `LoadingState`, ảnh bìa.
- **Bản sửa của** Không có. Gộp P-E80 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án báo 29/12 18:28: «app bị nháy ở nhiều nơi». TL đo từng khung hình trên `main` ngày 29/12, Chromium 1.440 × 900, dữ liệu mẫu, mỗi lệnh trễ 25 ms; chưa đo trên Windows. **Làm sớm.** TL sửa 30/12 theo [đối chiếu giao diện 11:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1111-timeline.md). TL sửa 30/12 theo [đối chiếu giao diện 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1710-hanh-trinh.md). TL sửa 30/12 theo [đối chiếu giao diện 18:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1812-tien-do.md). TL sửa 30/12 theo [đối chiếu giao diện 19:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1909-can-xu-ly.md). TL sửa 30/12 theo [đối chiếu giao diện 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2112-nhap-xuat.md). TL sửa 30/12 theo [đối chiếu giao diện 22:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2210-bo-cong-cu.md). TL sửa 31/12 theo mô phỏng [#1532](https://github.com/nguyenvanhoang0/Lilikan/pull/1532). TL chốt 31/12 theo mô phỏng vòng 2 [#1555](https://github.com/nguyenvanhoang0/Lilikan/pull/1555). TL sửa 31/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0530.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** UI/UX · **Mô phỏng** #1555 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E79`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoredImage.svelte` | dòng 1–107 | 1–107 | 518 |
| 2 | `app/src/lib/features/library/CoverField.svelte` | dòng 30–96 | 30–96 | 213 |
| 3 | `app/src/lib/ui/basic/LoadingState.svelte` | dòng 1–31 | 1–31 | 135 |
| 4 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 287–329 | 287–329 | 180 |
| 5 | `app/src/lib/features/library/story-reader.svelte.ts` | dòng 40–120 | 40–120 | 339 |
| 6 | `app/src/lib/features/library/DraftSection.svelte` | dòng 1–117 | 1–117 | 434 |
| 7 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 30–80 | 30–80 | 359 |
| 8 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–60 | 1–60 | 279 |
| 9 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–73 | 1–73 | 401 |
| 10 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 163–175 | 163–175 | 252 |
| 11 | `app/src/lib/features/wiki-browse/live.ts` | dòng 53–74 | 53–74 | 109 |
| 12 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 77–84 | 77–84 | 248 |

## Mục tiêu

Truyện có ảnh bìa. Đổi trạng thái Chương 3 sang «Đã xong»: chỉ chữ trên nhãn đổi, bìa đứng yên. Bấm tab Wiki: nội dung hiện ra mà không chớp chữ «Đang tải…». Nay mỗi lần đổi trạng thái, tạo Quyển hay dời Chương, bìa biến mất chừng 30 ms rồi hiện lại; mở màn nào cũng thấy «Đang tải…» lóe lên 20 đến 130 ms.

## Nguyên nhân đã tìm ra

1. **Ảnh bìa:** `StoredImage` đọc ảnh trong một `$effect` phụ thuộc trực tiếp vào `assetId`. Đọc lại Truyện thì cả đối tượng `loaded` là mới, effect chạy lại dù ID ảnh vẫn thế: thu hồi ảnh, đọc lại từ kho, giải mã lại. TL thử bọc `assetId`, `mime` bằng `$derived`: ảnh đứng yên, số lượt đọc lại từ 1 xuống 0. Đổi ảnh (ca 3, 4) còn cần giữ ảnh cũ tới khi ảnh mới giải mã xong, và đổi hàm `read` không được làm đọc lại.
2. **«Đang tải…»:** `LoadingState` hiện ngay khi gắn, trong khi lệnh trả lời sau vài chục ms.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Truyện có bìa: đổi trạng thái Chương, tạo Quyển, dời Chương, Hoàn tác | ảnh bìa có mặt ở **mọi** khung hình; 0 lượt đọc lại ảnh |
| 2 | Bìa Quyển ở kiểu Cột và Lưới, làm như ca 1 | như ca 1 |
| 3 | Đổi sang ảnh khác | ảnh cũ ở lại tới khi ảnh mới giải mã xong, rồi thay một lượt |
| 4 | Bỏ bìa; đọc ảnh mới lỗi | về bìa mặc định, không giữ ảnh cũ |
| 5 | Thẻ Kệ ra khỏi tầm nhìn rồi vào lại | như nay: thu hồi rồi đọc lại, không rò URL đối tượng |
| 6 | Lệnh trả sau 25 ms, 150 ms | không khung hình nào thấy «Đang tải…» |
| 7 | Lệnh trả sau 400 ms, 3 giây | «Đang tải…» hiện sau khoảng 200 ms, không đẩy nội dung quanh nó |
| 8 | Đổi trạng thái Chương | menu đóng là nhãn mới hiện ngay; ghi lỗi thì nhãn cũ trở lại kèm báo lỗi như nay |

## Phạm vi sửa

`app/src/lib/features/library/StoredImage.svelte`, `app/src/lib/ui/basic/LoadingState.svelte`, `app/src/lib/features/structure/` (chỉ phần hiện nhãn), `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` và tệp sinh, `app/src/lib/features/library/StoryPage.svelte`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; bộ thử ở `app/tests/`, kèm một tệp dùng chung `app/tests/support/` để ghi từng khung hình. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Độ trễ của `LoadingState` là tham số mới `[cua_so] hien_dang_tai = 200` ms, `thu`, ở `tham_so_mac_dinh.toml` (phiếu cho phép), đọc ở **một chỗ**, dùng cho mọi màn, không thêm tham số ở nơi gọi. Trong lúc chờ, vỏ ngoài vẫn giữ chỗ, để lúc hiện không đẩy trang.
- Trình đọc màn hình: phần có `role="status"` chỉ dựng khi chữ thật sự hiện. Vùng có `aria-busy` giữ như nay.
- Nút bấm đang bận, `Spinner` trong nút và thẻ việc nền không thuộc phiếu này.
- Nhãn hiện trước là **hình**, không phải kết quả: trong lúc chờ, nút khóa như nay; đọc lại xong thì lấy theo lõi.
- Giữ thanh công cụ, khung và tiêu đề ở sáu màn khi đang tải hay đọc lỗi (Timeline, Hành trình viết, Tiến độ, Cần xử lý, Xuất Markdown, Bộ công cụ) đã tách sang [P-F78](P-F78-sau-man-giu-khung-khi-dang-tai.md), làm song song được.
- #1398, #1425, #1497, #1521, #1522 chạm cùng vùng: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- Gom nhiều lượt đọc của một trang làm ở Phần 2.

## Phần 2 · Mở màn nào cũng hiện một nhịp, không giật từng phần (từ P-E80 cũ)

### Mục tiêu

Từ Soạn thảo bấm về Thư viện: trang hiện ra một lần, đủ kệ, thẻ Viết tiếp và danh sách. Bấm qua lại Wiki, Timeline, Ý tưởng: tab đã xem hiện lại ngay như lúc rời. Nay về Thư viện trang đổi chiều cao bốn lần, vào Soạn thảo sáu lần.

### Số đo hôm nay

| Thao tác | Số lần đổi hình | Vì sao |
|---|---|---|
| Soạn thảo → Thư viện | 4 (cao 864 → 1.823 → 1.845 → 1.959 px) | kệ, bản thảo, thẻ Viết tiếp, tab về riêng từng lượt |
| Truyện → Soạn thảo | 6 trong 100 ms | tên hiện «Đang viết» rồi mới thành tên Chương; thanh công cụ, thanh trạng thái hiện dần |
| Vào trang Truyện | 3 | cả trang trống, rồi hiện, rồi khối Bản thảo hiện sau |
| Tab Timeline, mọi lần; Ý tưởng; Lưu trữ | 2 đến 3 | đổi tab là dựng lại màn và đọc từ đầu; chỉ Wiki có bộ nhớ trong phiên |

### Bất biến

1. **Màn đã xem trong phiên thì hiện ngay** dữ liệu lần trước, rồi đọc lại ngầm; giữ chỗ cuộn, bộ lọc, mục đang chọn.
2. **Lần đầu thì hiện một lượt:** các phần nhìn thấy ngay trong khung đầu chờ nhau. Phần nào quá `hien_dang_tai` thì phần còn lại hiện trước và phần đó giữ chỗ đúng chiều cao dự kiến.
3. **Không ghi trên dữ liệu cũ.** Trong lúc đọc ngầm, lượt ghi vẫn đi với mốc đang hiện; lõi trả `conflict.stale` thì xử lý như nay.
4. Đọc ngầm ra dữ liệu khác thì thay tại chỗ: focus, ô đang gõ, menu đang mở không mất.
5. Đổi kho thì bỏ hết bộ nhớ. Kết quả của lượt cũ không đè lượt mới.
6. Không giữ nội dung Doc hay ô đang gõ dở. Phần chữ mà lệnh danh sách đã trả (tên, đoạn đầu của ý, tóm tắt hồ sơ) thì giữ được. Ảnh bìa đã giải mã giữ trong phiên, tối đa 60 bìa, quá thì thu hồi bìa lâu không dùng; đổi kho thì bỏ hết.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mỗi hàng ở Số đo, lệnh trễ 25 ms | tối đa **một** lần đổi hình sau khi màn cũ rời, không tính nhịp thay màn; kể cả Kệ có 12 Truyện có bìa: lần về thứ hai không thoáng bìa mặc định |
| 2 | Timeline → Wiki → Timeline | lần hai không trống khung nào, chỗ cuộn như lúc rời |
| 3 | Tạo hồ sơ ở nơi khác rồi về tab Wiki | hiện danh sách cũ, có hồ sơ mới khi đọc xong, không nhảy cuộn |
| 4 | Một lượt đọc chậm 3 giây | phần kia dùng được ngay; phần chậm có «Đang tải…» tại chỗ |
| 5 | Một lượt đọc lỗi | báo lỗi riêng phần đó, có Thử lại, không mất phần đang hiện |
| 6 | Đang gõ tên Quyển thì đọc ngầm về | chữ và focus còn nguyên |
| 7 | Đổi sang kho khác | không thoáng thấy dữ liệu kho cũ |
| 8 | Mở Chương từ trang Truyện | tên Chương đúng ngay từ khung hình đầu có đầu trang |

### Phạm vi sửa

`app/src/lib/features/library/`, `scene-forms/`, `ideas/`, `archive/`, `wiki-browse/` (chỉ phần đọc và giữ dữ liệu), `app/src/lib/shell/LibraryGroups.svelte`, `app/src/app/App.svelte`, `StudioPage.svelte` (chỉ thứ tự hiện), một tệp dùng chung cho bộ nhớ phiên ở `app/src/lib/shell/`; `app/tests/`. Không Rust, không lệnh mới.

### Hợp đồng

- Một cách giữ dữ liệu chung, rút từ `session(commands)` của Wiki; khóa theo kho và tham số màn. Không chép riêng ở từng mô-đun.
- Trang Truyện bắt đầu đọc Truyện, bản thảo và công cụ **cùng lúc**, không đợi nhau rồi mới đọc.
- Thân PR có bảng: màn nào giữ gì, đọc lại khi nào, bao nhiêu lượt lệnh trước và sau. Số lượt lệnh không được tăng.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** giữ qua lần mở app; hai cửa sổ; hiệu ứng chuyển cảnh.

## Tiến độ

- [x] Phần 1: ca đỏ, mã
- [x] Phần 2: ca đỏ còn lại (1, 3, 4, 6, 7, 8), Kệ, trang Truyện, Bản thảo, Viết tiếp, Ý tưởng, Lưu trữ, tên Chương ở Soạn thảo
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, ca 1, 2, 3, 6, 8 đỏ trước khi sửa. Ca 1, 6 đếm bằng `requestAnimationFrame`, không bằng ảnh chụp đầu và cuối.
- [x] Bộ thử sẵn có đợi chữ «Đang tải…»: sửa cách đợi, giữ điều được kiểm; kể tên từng ca ở Bàn giao.
- [ ] **Người kiểm:** trên Windows với kho thật, làm ca 1 và mở lần lượt sáu tab của Thư viện.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [x] Phần 2: Mọi ca của Bảng ca; ca 1, 2, 8 đỏ trước khi sửa; đếm bằng bộ ghi khung hình của Phần 1.
- [x] Phần 2: Bảng «trước và sau» theo bốn hàng ở Số đo.
- [ ] Phần 2: **Người kiểm:** trên Windows với kho thật, đi hết bốn hàng ở Số đo.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1594 đã duyệt Đạt.

## Không làm

Hiệu ứng chuyển cảnh; đổi hình của «Đang tải…».

## Bàn giao

- **Đã đọc:** 12/12. Đọc thêm `VaultIdeas`, `VaultArchive`, `LiveResumeCard`, `StudioStatus`, `StudioPage` vì phiếu sửa thứ tự hiện của chúng.
- **Phần 1:** chữ chờ chỉ hiện sau `[cua_so] hien_dang_tai` và giữ sẵn chỗ; bìa đứng yên; nhãn Chương hiện ngay.
- **Phần 2:** `shell/session-memory.ts` giữ dữ liệu theo kho và màn. `shell/first-paint.svelte.ts` cho các phần của một màn đợi nhau tới `hien_dang_tai` rồi thay kết quả đọc ngầm cùng một lúc. `library/place-memory.ts` cho Soạn thảo tên Chương từ khung đầu.
- **Số lần đổi hình** (lệnh trễ 25 ms, kể cả nhịp thay màn; «trước» là sau Phần 1, đo trước khi có P-E73): Soạn thảo → Thư viện 2 → 1; Truyện → Soạn thảo 6 → 2; vào trang Truyện lần đầu 3 → 2, về lại 3 → 1; về lại Timeline, Ý tưởng, Lưu trữ 1, 2, 3 → 1.
- **Sửa theo duyệt vòng 1:** đổi tên, đổi bìa ở trang Truyện và Quyển đi qua `StoryReader.write`, nên lượt đọc cũ không đè điều vừa lưu (12 ca). Lưu trữ trống đọc lại lỗi giữ câu «chưa có mục nào». Ca 5 thêm Ý tưởng, Lưu trữ, dòng Viết tiếp.
- **Gộp `main` có P-E73:** giữ đầu trang, thẻ và cách tìm của P-E73; bộ nhớ của Kệ thêm chữ tìm, cách sắp và số trên tab. Kệ hiện trước khi bản thảo đọc xong (ca 4), trừ khi không có Truyện nào.
- **Gộp `main` có P-F20, P-E68, P-G02, P-E57 (Quyết định TL 31/12 19:44):**
  - Dòng Viết tiếp nhớ cả trạng thái «đã vào Lưu trữ»; đọc lại lỗi thì dòng và nút ở lại, lỗi đứng dưới. Bấm Thử lại ở đó xong thì focus về nút của dòng.
  - Ý tưởng: lượt đọc ngầm lúc về tab và lượt hẹn đọc lại khi chỉ mục đang cập nhật là một `load`, một số lượt. Bộ nhớ giữ cả trạng thái «đang cập nhật», nên về tab không thoáng «Không có mục khớp». Dòng đó nay nằm dưới danh sách.
  - Soạn thảo: chỗ của Doc từ bố cục P-E68 thắng bộ nhớ và được ghi vào bộ nhớ; bỏ lượt đọc riêng của độ dài Chương.
  - Ca `the four rows…` (Nên sửa, vòng 2): khoảng chờ chung không hết trong ca này, và cuộn sẵn tới tab trước khi đếm. Lặp 32/32 với 4 luồng lúc máy đang biên dịch.
- **Ngoài Phạm vi sửa:** `shell/first-paint.svelte.ts`, `shell/FirstPaintPanel.svelte`, `ui/basic/loading-delay.ts`, `app/LiveResumeCard.svelte`, `app/StudioStatus.svelte`, `structure/LiveChapters.svelte`.
- **Kiểm:** fmt, clippy, bộ kiểm Python, svelte-check, eslint, prettier đạt; `node --test` 716 ca. Playwright 3.521 ca trên bản đã có #1761: 3.514 xanh ngay; `feature-views` (móc dựng) và `idea-capture:768` hết giờ 30 giây lúc máy chạy cùng `cargo test`, chạy lại cả hai tệp thì xanh đủ. Bốn ca của phần ghép lặp 10/10. `cargo test`: chỉ ba ca chỉ đọc của `rebuild_faults` đỏ khi chạy bằng `root`, xanh với người dùng thường; phiếu không đổi mã Rust.
- **Tiêu hao:** không đo được % hạn mức; 5 phiên.

**Câu hỏi cho TL:**

1. Bản thảo cần mã ngữ cảnh từ lượt đọc Truyện, nên lần đầu vẫn đọc sau Truyện; về lại thì cùng lúc. Chấp nhận?
2. Về lại Ý tưởng khi đang mở một ý thì đọc lại ý đó, thêm ba lượt lệnh: Bất biến 1 đòi giữ mục đang chọn, Bất biến 6 cấm giữ nội dung. Giữ vậy?

**Đóng phiếu (TL, 1/1):** PR #1594 đã gộp vào `main` qua PR ghép #1819. Hết nháy khi mở màn, đổi trạng thái, tải ảnh bìa.
