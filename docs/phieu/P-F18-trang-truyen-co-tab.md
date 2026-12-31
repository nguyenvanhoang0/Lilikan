# P-F18 · Trang Truyện có tab: khung tab, Cần xử lý, Tiến độ

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Wiki, Ý tưởng, Cần xử lý, Tiến độ.
- **Bản sửa của** Không có. Tách 29/12 từ Phần 2 của [P-E82](P-E82-sap-lai-trang-truyen.md) theo mô phỏng [#1266](https://github.com/nguyenvanhoang0/Lilikan/pull/1266): phần này không phụ thuộc kiểu danh sách mới nên không phải chờ P-T25. Nguồn: đối chiếu thiết kế 29/12 18:10; A1.2 #119. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 8. TL sửa và tách 30/12 theo mô phỏng [#1329](https://github.com/nguyenvanhoang0/Lilikan/pull/1329): Wiki và Ý tưởng sang P-F41. TL chốt 30/12 theo mô phỏng vòng 2 [#1339](https://github.com/nguyenvanhoang0/Lilikan/pull/1339).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1339 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235); **Mở khóa** [P-F41](P-F41-tab-wiki-y-tuong-o-trang-truyen.md)

## Mục lục đọc

**12 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F18`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 409–494 | 409–494 | 199 |
| 2 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–97 | 1–97 | 467 |
| 3 | `app/src/lib/shell/registry.ts` | dòng 1–45 | 1–45 | 266 |
| 4 | `app/src/app/router.ts` | dòng 60–125 | 60–125 | 415 |
| 5 | `app/src/app/App.svelte` | dòng 975–989 | 975–989 | 63 |
| 6 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 166–173 | 166–173 | 123 |
| 7 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 129–129 | 129–129 | 132 |
| 8 | `app/src/lib/ui/basic/Tabs.svelte` | dòng 43–80 | 43–80 | 210 |
| 9 | `app/src/app/App.svelte` | dòng 367–395 | 367–395 | 128 |
| 10 | `app/src/app/App.svelte` | dòng 863–902 | 863–902 | 112 |
| 11 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 530–545 | 530–545 | 80 |
| 12 | `app/src/lib/features/review-queue/ReviewQueue.svelte` | dòng 79–182 | 79–182 | 373 |

## Mục tiêu

Ở trang Truyện, bấm tab «Tiến độ» thấy ngay tiến độ của Truyện này, không sang trang khác. Bấm Lùi thì về «Quyển và Chương». Khung tab này để [P-F41](P-F41-tab-wiki-y-tuong-o-trang-truyen.md) cắm Wiki và Ý tưởng vào.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím; mũi tên qua nhiều tab rồi Lùi | như Mục tiêu; focus còn ở tab; không phải Lùi nhiều hơn số tab đã qua |
| 2 | Địa chỉ `#/story/<id>` | luôn mở «Quyển và Chương» |
| 3 | Mở Truyện từ Kệ; quay về từ Soạn thảo hay từ một màn mở ra từ tab | «Quyển và Chương»; về đúng tab cũ, bằng tab ghi sẵn trong liên kết |
| 4 | Địa chỉ cũ của Cần xử lý, Tiến độ; liên kết từ nơi khác trong app | mở đúng tab |
| 4b | Truyện không còn: tới bằng địa chỉ cũ; bằng `#/story/<id>` | về Thư viện; màn lỗi, cả hai như nay |
| 5 | Tiến độ còn chữ hay lượt ghi chưa xong mà đổi tab bằng chuột, bằng Lùi, bằng địa chỉ | qua cổng chờ chung; cổng nói ở lại thì tab đang tô, nội dung và địa chỉ đều không đổi |
| 6 | Tắt công cụ của tab đang đứng | về «Quyển và Chương», không sang tab kề. Còn lượt ghi bị từ chối `module.off` thì **ở lại** với dải «đang tắt» tới khi tác giả bấm «Tiếp tục» hoặc tự rời: ca 5 thắng ca 6 |
| 7 | Tải lại, Lùi, Tiến; địa chỉ trỏ tab của công cụ đang tắt | đúng tab; về «Quyển và Chương» |
| 7b | Cờ công cụ trả về chậm; đọc cờ lỗi | giữ tab mà địa chỉ nêu, không nháy; hiện tab đầu nhưng **không đổi địa chỉ** |
| 8 | Kho chỉ đọc | mọi tab đọc được, nút ghi mờ kèm lý do |
| 9 | Truyện tắt Timeline, một Quyển bật riêng | theo ca 5 của [P-F62](P-F62-bo-cong-cu-noi-that.md): liên kết Timeline vẫn hiện |

## Phạm vi sửa

`app/src/lib/features/library/StoryPage.svelte`, `app/src/app/App.svelte`, `app/src/app/router.ts`, `app/src/lib/shell/`, `app/src/lib/ui/basic/Tabs.svelte` (một prop), `register.ts` và phần đầu trang của `progress`, `review-queue`; `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- **Tab trong trang** (A1.2 #119): «Quyển và Chương», Cần xử lý, Tiến độ; chừa chỗ cho Wiki, Ý tưởng đứng ngay sau tab đầu. Dùng lại dải tab của Thư viện và cách đăng ký của P-B62: trang Truyện không gọi tên mô-đun nào.
- **Địa chỉ quyết định tab,** không phải trí nhớ. Từ Kệ luôn vào «Quyển và Chương» (TL 30/12, như nay).
- **`Tabs` phải chờ cổng:** nay `choose` đổi tab ngay rồi mới gọi `onselect`. Thêm một prop để nơi gọi giữ tab đang chọn, **tắt cả phần tự chọn tab kề**; phím mũi tên chỉ dời focus khi tab đã đổi thật. Mặc định như nay.
- Cờ theo Truyện có ba trạng thái: chưa đọc, bật, tắt. Đổi tab không đặt lại về «chưa đọc» (`App.svelte` nay làm vậy ở mỗi lần đổi địa chỉ).
- Tiến độ đọc Truyện một lần lúc dựng: đổi Truyện thì dựng lại màn.
- Cần xử lý, Tiến độ hết là trang riêng: hiện dưới hàng tab, bỏ tiêu đề lớn và nút «Về <tên Truyện>»; giữ một tiêu đề cấp 2 chỉ cho trình đọc màn hình, vẫn nhận focus sau khi xong việc. Công cụ tắt thì không có tab; đọc lại cờ khi vào trang và khi màn gặp `module.off`.
- **Timeline giữ liên kết và trang riêng như nay**, chờ chủ dự án. Hành trình viết, Thuật ngữ bản dịch là việc của [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md).
- Câu «Đăng và tiến độ ở tab Tiến độ» ở menu nhãn khớp với tên tab. [P-E82](P-E82-sap-lai-trang-truyen.md) sửa đầu trang và danh sách của cùng tệp: không đổi hai phần đó ở đây.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** trang Quyển ([P-F41](P-F41-tab-wiki-y-tuong-o-trang-truyen.md)); nhiều tab cùng lúc.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 5 viết đầu tiên, đỏ trước khi sửa `Tabs`.
- [x] Bộ thử của P-B46, P-E10 đạt; được đổi địa chỉ, tiêu đề, cách mở (liên kết thành tab) và nút «Về Truyện» ở `story-progress.spec.js`, `live-review.spec.js`, `resume.spec.js`, kể tên ở Bàn giao.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1387 đã duyệt Đạt.

## Không làm

Đổi hình của bốn màn ngoài đầu trang.

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm vì phải nối hay sửa: phần còn lại của `StoryPage`, `ProgressPage`, `QueuePanel`; `StoryProgress`, `LiveQueue`, `story-reader`, `scope-features`, `pending-saves`; ca 5 của P-F62; mô phỏng #1329, #1339.
- **Đã xong** Trang Truyện có hàng tab «Quyển và Chương», Cần xử lý, Tiến độ. Địa chỉ `#/story/<id>?tab=<id màn>`; địa chỉ cũ `#/p/<id>?story=` tự đổi sang địa chỉ này. Màn thành tab bằng `storyTab` ở `register.ts`, nên P-F41 chỉ cần khai ở Wiki và Ý tưởng. `Tabs` có prop `controlled`.
- **Ca 6** `StoryProgress` báo cờ thêm một lần khi tác giả bấm «Tiếp tục»; trang Truyện rời tab lúc đó.
- **Ca 9** Trang Truyện hỏi `tl.lin` ở từng Quyển khi Truyện tắt. Trang Quyển và màn Timeline vẫn thuộc P-F62.
- **Bộ thử đã đổi** `story-progress.spec.js`, `live-review.spec.js`, `resume.spec.js`: địa chỉ, liên kết thành tab, khung `data-feature-frame` thành nội dung tab, tiêu đề cấp 2, bỏ nút «Về Truyện». Riêng `live-review` bỏ phép đo tiêu đề 28 px, và chỉ đếm lượt đọc Chương có nêu ngữ cảnh vì trang Truyện bọc ngoài cũng đọc danh sách này. `cover`, `story-volumes`, `live-timeline`: thêm cuộn tới bìa, hai điểm dừng Tab, và tắt Timeline ở cả Quyển (cầu mẫu không cho Quyển theo Truyện như lõi). Màn mẫu giữ đầu trang cũ nên `progress.spec.js`, `review-queue.spec.js` không đổi.
- **Kiểm** 19 ca `story-tabs.spec.js` đỏ trên mã cũ; ca 5 bằng chuột và phím đỏ lần nữa trước khi sửa `Tabs`. Bộ Rust, bộ giao diện, bộ Node, kiểu, lint, `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_*.py` đạt trên Linux; ba ca `p_c13` chỉ đạt bằng tài khoản thường, đỏ bằng root.
- **Sửa vòng 1** Trang Truyện chỉ thay địa chỉ khi địa chỉ lúc đó còn là của chính nó; trước đó nó ghi đè mục lịch sử của màn mở ngay sau, làm `feature-views.spec.js` đỏ. Năm ca «7 · qua…», bốn đỏ trên `8375f507`.
- **Chỗ lệch bản sao** B2 có biểu tượng và số đếm ở tab; mã chưa có, vì dùng lại dải tab của Thư viện. Cỡ tab chép ở `StoryPage`: tách thành phần chung làm `LibraryGroups.svelte` ngắn đi, khiến mục lục của P-E73 và P-E91 trỏ ra ngoài tệp.
- **Còn mở** Người kiểm xem hình trên Windows; [nợ hình](../phat-trien/no-hinh/P-F18.md). Kế: P-F41.
- **Tiêu hao** không đo được hạn mức; hai phiên, phiên đầu ước quá 150k.

**Câu hỏi cho TL** Không còn; TL giữ tên `?tab=` (30/12).

**Đóng phiếu (TL, 30/12):** PR #1387 đã gộp vào `main` qua PR ghép #1500. Không còn câu. Hai ca `navbar.spec.js` đổi kỳ vọng theo địa chỉ tab mới trong đợt gộp.
