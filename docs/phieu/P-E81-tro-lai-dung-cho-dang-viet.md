# P-E81 · «Trở lại vùng viết» về đúng Chương đang viết

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, thanh điều hướng, Soạn thảo.
- **Bản sửa của** Không có. Gộp P-E86 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), MD-05, MD-06, MD-10 và nửa sau MD-09. P-B10 để việc này cho «phiếu sau», chưa ai nhận. TL thêm ca 11 ngày 30/12 theo [đối chiếu giao diện 0:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0010-khung-app.md), HD-78. TL sửa và tách 30/12 theo mô phỏng [#1328](https://github.com/nguyenvanhoang0/Lilikan/pull/1328): phần mở kết quả cạnh Chương sang P-F39.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX · **Mô phỏng** #1328 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md)

## Mục lục đọc

**13 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E81`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 352–367 | 352–367 | 36 |
| 2 | `app/src/app/App.svelte` | dòng 397–418 | 397–418 | 117 |
| 3 | `app/src/app/App.svelte` | dòng 1802–1817 | 1802–1817 | 38 |
| 4 | `app/src/lib/workspace/caret.ts` | dòng 28–58 | 28–58 | 146 |
| 5 | `docs/thiet-ke/van-ban/M06-Tim-kiem.md` | dòng 22–27 | 22–27 | 84 |
| 6 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 56–66 | 56–66 | 286 |
| 7 | `app/src/app/App.svelte` | dòng 922–949 | 922–949 | 109 |
| 8 | `app/src/app/Navbar.svelte` | dòng 46–80 | 46–80 | 51 |
| 9 | `app/src/app/Navbar.svelte` | dòng 127–133 | 127–133 | 32 |
| 10 | `app/src/app/App.svelte` | dòng 857–880 | 857–880 | 103 |
| 11 | `app/src/app/DocPane.svelte` | dòng 628–642 | 628–642 | 48 |
| 12 | `app/src/lib/workspace/writing-session.ts` | dòng 404–412 | 404–412 | 64 |
| 13 | `crates/lilikan-core/src/foundation/n2_library/update.rs` | dòng 335–341 | 335–341 | 21 |

## Mục tiêu

Đang viết Chương 80, tác giả tìm màu mắt của Hạnh, mở đoạn khớp ở Chương 12, rồi bấm «Trở lại vùng viết»: về Chương 80, đúng con trỏ. Nay về Chương 12. Sang trang Truyện hay Cài đặt thì nút này mờ và ghi «Chưa mở tài liệu nào», dù Chương 80 vẫn đang mở.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng nút ở thanh điều hướng, nút ở Tìm kiếm và Esc | cả ba về Chương 80, đúng con trỏ |
| 2 | Mở kết quả ở Chương 12 **và sửa** ở đó | nơi đang viết thành Chương 12 |
| 3 | Chỉ mở để đọc nhiều Chương liên tiếp | vẫn về Chương 80 |
| 4 | Ở Thư viện, trang Truyện, Quyển, Cài đặt, một màn mô-đun | nút bật, chú giải ghi tên Chương |
| 5 | Vừa mở app, chưa mở tài liệu nào | nút mờ, câu như nay |
| 6 | Chương 80 đã vào Lưu trữ hoặc tác giả tự đóng khung, đóng tab chứa nó (bị thay khỏi khung thì vẫn nhớ) | về tài liệu đang mở gần nhất; không còn thì mờ |
| 7 | Chưa sửa gì và chưa mở gì bằng Viết tiếp trong lần mở app này | về tài liệu mở sau cùng, như nay |
| 8 | Soạn thảo mở từ Tìm kiếm khi có Chương 80 đang viết | có lối «← Về Chương 80 đang viết» |
| 9 | Mở lại app vào thẳng một Chương thuộc Truyện | nút quay lại ghi và về Truyện, không về Thư viện |
| 10 | Mở lại app khi con trỏ ở giữa một Chương dài | dòng đang viết nằm khoảng giữa vùng viết, không bị cắt; Chương ngắn thì không cuộn |
| 11 | Đang ở Soạn thảo, đang gõ | mục này là **mục đang ở** (`aria-current`), chú giải ghi tên Chương; bấm vào thì focus về vùng viết, gõ tiếp vào đúng chỗ. Nay nút mờ, ghi «Chưa mở tài liệu nào», bấm thì chữ gõ tiếp mất |
| 12 | Mở Chương 80 bằng Viết tiếp (mở lại app, thẻ ở Thư viện, ô trống hay dòng đầu của Mở nhanh ở Soạn thảo), **chưa gõ chữ nào**, rồi tìm và mở Chương 12 để tra | về Chương 80, có lối của ca 8; sửa ở Chương 12 thì theo ca 2; Viết tiếp mở ở khung phụ chỉ để đọc thì không tính |

## Phạm vi sửa

`app/src/app/App.svelte`, `Navbar.svelte`, `StudioPage.svelte` (lối về), `DocPane.svelte` (báo có lượt lưu tạo revision mới), `app/src/lib/workspace/caret.ts`, `app/src/lib/features/search/`, `app/src/lib/i18n/vi.json`, bộ thử tương ứng. Không Rust.

## Hợp đồng

- Nhớ riêng **tài liệu sửa hoặc mở bằng Viết tiếp gần nhất** trong lần mở app, tách khỏi tài liệu mở sau cùng. Mốc sửa lấy từ lượt lưu bền của phiên viết, cùng điều kiện với điểm Viết tiếp. Mở bằng Viết tiếp là đang viết kể cả khi chưa gõ (Quyết định TL 30/12 trên [#1410](https://github.com/nguyenvanhoang0/Lilikan/pull/1410)).
- Lưu lỗi thì nơi đang viết chưa đổi. Lưu trữ nhận ra bằng `lib_doc_place_get` trả `notfound.*`, hỏi khi đổi sang trang khác và sau mỗi lượt `storyVersion`; lỗi khác giữ nguyên.
- Bấm liên kết trùng địa chỉ không phát `hashchange`: ca 11 phải xử lý cú bấm. Đoạn khớp của Tìm kiếm cũng đặt ở giữa vùng viết như ca 10.
- **Hoàn tác và chỗ cuộn qua trang khác không giữ được:** sang trang khác là Soạn thảo bị gỡ. Phiếu chỉ hứa con trỏ, chữ, quyền sửa; giữ Hoàn tác là của [P-F19](P-F19-trang-ung-dung-thanh-tab.md).
- Con trỏ khi trở lại lấy từ phiên hoặc điểm đã lưu như nay.
- Bất biến giữ: rời Soạn thảo vẫn qua cổng kết phiên; Tìm kiếm giữ câu tìm và kết quả.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** lưu vị trí cuộn.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4, 8, 9, 10, 11, 12 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1410 đã duyệt Đạt.

## Không làm

Chương trước, Chương sau ([P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md)).

## Bàn giao

- **Đã đọc** 13/13. Đọc thêm: báo cáo mô phỏng #1328, `tabs.ts`, `edit-handover.ts`, `StudioTabs.svelte`, `reading-place.ts`.
- **Đã xong** 12 ca của Bảng ca, ca thử ở `app/tests/writing-place.spec.js`:
  - Nơi đang viết nằm ở tệp mới `app/src/app/writing-place.svelte.ts`, để `App.svelte` chỉ nối dây. Mốc sửa lấy khi lượt lưu tạo revision mới.
  - Ca 6: số khung giảm là tác giả tự đóng; bị thay thì số khung giữ nguyên. Hỏi lại `lib_doc_place_get` cả ngay sau khi lưu trữ và hoàn tác ở trang Truyện, Quyển, vì hai việc đó không tăng `storyVersion`.
  - Ca 9: áp dụng khi app không biết nơi đã mở Doc, gồm cả Doc mở từ Tìm kiếm.
  - Ca 10: đầu giấy hiện sau và đẩy chữ xuống, nên đặt giữa lần nữa nếu tác giả chưa cuộn, chưa dời con trỏ.
  - Ca 11: bấm chuột không lấy focus khỏi vùng viết; khung đang sửa ở tab khác thì tới tab đó.
  - Ca 8, sửa theo báo cáo duyệt vòng 1: Chương đang viết nằm ở khung sửa cạnh kết quả thì lối về trùng địa chỉ, nên cú bấm đưa focus về vùng viết như ca 11.
  - Vòng 2 (B2) chỉ sửa bộ thử: bốn ca hai khung chờ lệnh focus của Tiptap xong rồi mới bấm Ctrl+End. Trước đó đỏ 2/32 lượt, nay xanh 64/64.
- **Kiểm** 35 ca mới, 27 đỏ trên mã cũ, tám hồi quy. Sau khi lấy `main` lần hai (có P-F15): Playwright 2.623 ca xanh, 52 ca phải chạy lại vì máy chủ thử và đường dẫn trình duyệt của phiên; Node xanh; Rust xanh, trừ ba ca `p_c13_*` chỉ đỏ khi chạy bằng root.
- **Đổi kỳ vọng ca cũ** F6 (`studio-frames`, `studio-selection`) dừng ở mục đang ở, nay là «Trở lại vùng viết»; mở thẳng vào Chương thì nút quay lại là «← Truyện» (`drafts` B59-8, `incident` 2d, `writing-flow` P-C10).
- **Ngoài Phạm vi sửa** tệp mới nói trên, tệp [nợ hình](../phat-trien/no-hinh/P-E81.md), và `StudioPalette.svelte` (Mở nhanh báo riêng khi chọn dòng Viết tiếp, cho ca 12).
- **Còn mở** phần hình. Bộ thử chạy app qua cầu Tauri giả nối vào bộ lệnh mẫu, vì màn Tìm kiếm mẫu không mở được kết quả; chưa thử trên Windows.
- **Tiêu hao** bốn phiên; không đo được hạn mức.
- **Câu hỏi cho TL** Không còn. TL đã chốt 30/12: Chương mở bằng Viết tiếp là đang viết (ca 7 sửa, ca 12 mới).

**Đóng phiếu (TL, 30/12):** PR #1410 đã gộp vào `main` qua PR ghép #1572. Không còn mục nào.
