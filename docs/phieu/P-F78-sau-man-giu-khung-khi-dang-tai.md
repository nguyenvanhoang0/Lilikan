# P-F78 · Sáu màn giữ khung khi đang tải hay đọc lỗi; thanh điều hướng không đẩy lệch cửa sổ

- **Tạo lúc** 2026-12-31 01:00 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Hành trình viết, Tiến độ, Cần xử lý, Xuất Markdown, Bộ công cụ; [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md).
- **Bản sửa của** Không có. Gộp P-F86 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Không có. Tách 31/12 từ [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md) theo mô phỏng [#1532](https://github.com/nguyenvanhoang0/Lilikan/pull/1532): HD-172, [HD-232](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1710-hanh-trinh.md), [HD-235](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1812-tien-do.md), [HD-244](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1909-can-xu-ly.md), [HD-262](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2112-nhap-xuat.md), [HD-271](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2210-bo-cong-cu.md). TL sửa 31/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0130.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F78`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 360–440 | 360–440 | 298 |
| 2 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 225–260 | 225–260 | 106 |
| 3 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 400–425 | 400–425 | 52 |
| 4 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 715–745 | 715–745 | 77 |
| 5 | `app/src/lib/features/review-queue/QueuePanel.svelte` | dòng 100–165 | 100–165 | 130 |
| 6 | `app/src/lib/features/transfer/ExportMarkdown.svelte` | dòng 165–250 | 165–250 | 296 |
| 7 | `app/src/lib/features/toolset/ToolsetPage.svelte` | dòng 205–240 | 205–240 | 91 |
| 8 | `app/src/lib/ui/basic/LoadingState.svelte` | dòng 1–31 | 1–31 | 135 |
| 9 | `app/src/app/Navbar.svelte` | dòng 70–110 | 70–110 | 119 |
| 10 | `app/src/app/Navbar.svelte` | dòng 275–345 | 275–345 | 171 |

## Mục tiêu

Mở Tiến độ của «Mùa gió chướng» khi máy đang bận: hàng tab, ô lọc và tiêu đề đứng sẵn, chỉ phần danh sách ghi «Đang tải…». Đọc lỗi thì khung còn nguyên, có câu «Chưa có gì bị đổi.» và «Thử lại». Nay cả trang trống rồi mới hiện, lỗi thì mất cả lối đổi tab.

## Bảng ca

| # | Màn | Đang tải | Đọc lỗi |
|---|---|---|---|
| 1 | Timeline của Truyện | thanh công cụ mờ và ba hàng chờ, kể cả lần tải đầu | thanh còn; «Thử lại» tại chỗ danh sách |
| 2 | Hành trình viết | tab và bộ lọc đứng sẵn | như trên |
| 3 | Tiến độ | hàng tab, bộ lọc đứng sẵn | giữ hàng tab, thêm «Chưa có gì bị đổi.» |
| 4 | Cần xử lý | giữ ô lọc, ẩn số việc | như trên |
| 5 | Xuất Markdown | giữ khung và tiêu đề | hộp lỗi ở cột phải, cách 12 px; «Thử lại» xong focus về ô Truyện |
| 6 | Bộ công cụ | giữ nút về và tiêu đề, kể cả khi Truyện đã mất | «Thử lại» xong focus về tiêu đề |
| 7 | Mọi màn trên | vùng đang tải có `aria-busy`; các nút mờ, không bấm được vào dữ liệu chưa có | đổi tab, đổi bộ lọc trong lúc lỗi vẫn được |
| 8 | Mọi màn trên, lệnh trả sau 25 ms và 400 ms | chiều cao đầu trang không đổi giữa hai lúc | — |

## Phạm vi sửa

`app/src/lib/features/` (`timeline/`, `journey/`, `progress/`, `review-queue/`, `transfer/`, `toolset/`, cả `vi.json` của chúng), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust, không sửa `LoadingState`. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Độ trễ 200 ms của «Đang tải…» là việc của [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md); phiếu này chỉ đổi chỗ đặt nó. Hai phiếu làm song song được.
- Màn bị **ẩn hẳn** khi tắt công cụ thì chưa biết bật hay tắt là chưa vẽ thanh. Timeline tắt vẫn đọc được nên luôn vẽ thanh (ca 1); Bản đồ Chương đang mở thì giữ sẵn chỗ.
- Cần xử lý lỗi khi đổi bộ lọc: focus ở lại ô lọc. Ca P-E56 số 8 ở `live-review.spec.js` đổi kỳ vọng, kể ở Bàn giao.
- #1410, #1425, #1477, #1523, #1534 chạm một trong sáu thư mục: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** nhớ dữ liệu giữa các lần mở màn ([P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md) Phần 2).

## Phần 2 · Thanh điều hướng: tên Chương dài không đẩy lệch cửa sổ, thanh không nhích, trình đọc màn hình nghe được đang về đâu (từ P-F86 cũ)

### Mục tiêu

Chương có tên dài cả câu, cửa sổ thu còn 820 px: trang đứng yên, nút Đóng ở đúng góc. Nay nhãn nổi đang ẩn đẩy trang rộng thêm 332 px, có hai thanh cuộn và nút Đóng trôi khỏi mép.

### Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Dưới 840 px, nhãn nổi «Trở lại vùng viết» dài bằng tên Chương, ẩn mà vẫn chiếm chỗ (HD-335) | nhãn rộng tối đa bằng phần cửa sổ còn lại, cắt bằng «…»; lúc ẩn không chiếm chỗ. Tên 62, 101, 154 ký tự ở 600, 700, 820 px: `scrollWidth` bằng bề rộng cửa sổ, ở mọi trang |
| 2 | Vào Soạn thảo thì thanh rộng từ 158 lên 160 px, cả trang nhích (HD-336) | bề rộng thanh như nhau ở mọi trang, năm chủ đề |
| 3 | Cỡ Gọn: trình đọc màn hình không biết nút dẫn về Chương nào (HD-337) | có phần mô tả «Chương 1 · Cầu Bến Gió», như ở cỡ rộng |
| 4 | Tương phản cao: rê chuột lên mục của thanh không đổi gì (HD-338) | viền `Highlight` 1 px trong ô, như ba nút khung |
| 5 | Tiêu đề cửa sổ ở Soạn thảo | P-F63 (đã gộp #1521) làm rồi, theo «Truyện · Quyển · Chương 12 · tên», bản thảo ghi tên bản thảo. Phiếu này chỉ thêm ca thử: đổi tab thì tiêu đề trên thanh tác vụ đổi theo |

### Phạm vi sửa

`app/src/app/Navbar.svelte`, `app/src/app/App.svelte`, `app/src/lib/ui/tokens.css`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Ca 5: [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md) hàng 11 lo tiêu đề của màn mô-đun; phiếu này chỉ lo Soạn thảo.
- Ca 4 tách khỏi [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md) vì cùng tệp với ca 1.

### Miền hỗ trợ

- Trong miền: 600 đến 1.920 px; sáu chủ đề; chuột, bàn phím, trình đọc màn hình.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, mỗi màn hai ca: đang tải và đọc lỗi; đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [x] Phần 2: Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1716 đã duyệt Đạt.

## Không làm

Đổi hình của các màn khi đã đọc xong.

## Bàn giao

- **PR** #1716. Đã đọc: 10/10. Đọc thêm phần nối lệnh của sáu màn (`Journal`, `DailyGoal`, `LiveTimeline`, `StoryProgress`, `LiveQueue`, `ExportMarkdownView`, `StoryToolset`): khung mất ở đó, không phải ở thành phần vẽ.
- **Kết quả:** sáu màn vẽ khung ngay khi mở; đọc lỗi thì câu lỗi và «Thử lại» đứng ở chỗ danh sách. Thanh điều hướng đủ năm ca.
- **Ca thử:** chạy lặp 10/10 (350 lượt). `loading-frames.spec.js`, năm nhóm «P-F78 row» ở `navbar.spec.js`. 32 ca đỏ trên mã cũ; ca 5 của Phần 2 (tiêu đề cửa sổ) là hồi quy.
- **Ca cũ đổi kỳ vọng:** P-E56 số 8 ở `live-review.spec.js`: focus ở lại ô lọc. «a failed first read can be retried» ở `live-timeline.spec.js`: khung còn khi lỗi.
- **Chọn cách hẹp:**
  - «Chưa có gì bị đổi.» chỉ hiện khi trước đó không ghi gì. Cần xử lý vừa ghi xong thì không nói câu này cho tới khi đọc lại xong, dù lỗi bao nhiêu lần.
  - Bảng Timeline đã đọc được mà đọc lại lỗi thì giữ bảng cũ và dải báo ở trên, như trước.
  - Chỗ của Bản đồ Chương lấy theo chiều cao lúc rời màn (`map_height` trong địa chỉ); đọc lỗi thì bỏ chỗ này.
  - Khóa chữ mới: `journey.scope.story`, `progress.unchanged`, `toolset.page.back`.
- **Chạm phiếu khác:** `ExportMarkdownView.svelte` dài đúng 153 dòng; Mục lục đọc của P-A90 trỏ tới dòng 153, ngắn hơn thì `check_phieu_doc.py` đỏ.

- **Kiểm tại máy:** cargo fmt, clippy, test; các bộ kiểm Python; svelte-check, lint, format, `node --test`. Playwright: 42 bộ chạm vùng sửa đạt; phần còn lại do CI.

- **Sửa vòng 1:** ca cuộn ở Tìm kiếm đo ở 1.100 × 620 (cỡ thấp nhất app cho kéo) thay 500; khung Xem nhanh hết tràn ở cỡ đó nên ca đệm thêm. Bốn ca mới, hai ca đỏ trên mã cũ («a write keeps…», «a failed read drops…»). Lặp 10/10; Playwright vùng sửa 483 ca đạt.
- **Sửa vòng 2:** ca «every target is at least 24 px…» ở `translation.spec.js` đặt vùng khung đúng 928 px. Trước đó ca đo theo cửa sổ 1.100 px; với phông DejaVu Sans, chỗ giữ cho chữ đậm ở thanh điều hướng làm vùng khung còn 923 px nên màn xếp thành tab. Không sửa mã.

**Câu hỏi cho TL**

1. Tiến độ của Truyện **chưa có nơi đăng**: khung lúc tải có nút «Ghi lần đăng…», đọc xong nút mất nên hàng tab nhích lên. Hết nhích thì phải đổi hình khi đã đọc xong, là điều phiếu cấm. Giữ như vậy được không? Ca 8 đo trên Truyện đã có nơi đăng.

**Còn mở:** hình trên Windows ([nợ hình](../phat-trien/no-hinh/P-F78.md)).

- Tiêu hao: một phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 1/1):** PR #1716 đã gộp vào `main` qua PR ghép #1819. Sáu màn giữ khung khi tải hay đọc lỗi. Truyện chưa có nơi đăng: hàng tab nhích một lần, TL chấp nhận.
