# P-F69 · Phiên bản và So sánh đủ rộng để đọc, phím chạy ngay; «bản chính» chỉ còn một nghĩa

- **Tạo lúc** 2026-12-30 17:00 (UTC+07:00)
- **Ảnh hưởng đến** Cột Phiên bản, So sánh, khung bản cũ.
- **Bản sửa của** Không có. Gộp P-F47 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu giao diện 30/12 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1610-phien-ban.md), HD-215 đến HD-223. TL chốt 30/12 theo mô phỏng vòng 2 [#1456](https://github.com/nguyenvanhoang0/Lilikan/pull/1456). TL sửa 30/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1456 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md), [P-B82](P-B82-cot-phien-ban-va-so-sanh.md) đã gộp); **Mở khóa** [P-F46](P-F46-cot-phien-ban-luot-hai.md)

## Mục lục đọc

**18 mục · khoảng 8.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F69`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/versions/VersionCompare.svelte` | dòng 1–120 | 1–120 | 509 |
| 2 | `app/src/lib/features/versions/VersionsPanel.svelte` | dòng 27–260 | 27–260 | 684 |
| 3 | `app/src/lib/features/versions/RevisionFrame.svelte` | dòng 1–134 | 1–134 | 502 |
| 4 | `app/src/lib/features/versions/labels.ts` | dòng 1–42 | 1–42 | 192 |
| 5 | `app/src/lib/features/versions/return-focus.ts` | dòng 1–23 | 1–23 | 114 |
| 6 | `app/src/lib/features/versions/SetMainDialog.svelte` | dòng 1–123 | 1–123 | 325 |
| 7 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 615–686 | 615–686 | 350 |
| 8 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 201–236 | 201–236 | 144 |
| 9 | `app/src/app/StudioPage.svelte` | dòng 997–1057 | 997–1057 | 216 |
| 10 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 170–260 | 170–260 | 1.358 |
| 11 | `app/src/lib/features/resume/vi.json` | dòng 1–99 | 1–99 | 689 |
| 12 | `app/src/lib/features/studio-tabs/vi.json` | dòng 1–85 | 1–85 | 489 |
| 13 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 36–50 | 36–50 | 252 |
| 14 | `docs/phieu/P-E25-noi-cot-phien-ban.md` | dòng 24–90 | 24–90 | 1.303 |
| 15 | `app/src/lib/features/versions/vi.json` | dòng 1–64 | 1–64 | 370 |
| 16 | `app/src/lib/features/versions/version-writer.ts` | dòng 247–267 | 247–267 | 136 |
| 17 | `app/src/lib/features/versions/live-versions.svelte.ts` | dòng 220–276 | 220–276 | 271 |
| 18 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 48–56 | 48–56 | 110 |

## Mục tiêu

Màn hình 1.900 px, Chương 12 có v1 và v2. Bấm So sánh: hai bản đứng cạnh nhau, mỗi dòng đủ chữ để đọc, bấm → là sang chỗ khác kế tiếp. Nay mỗi bản còn chừng ba tiếng một dòng, và → không chạy cho tới khi bấm Tab.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Từ 1.600 đến 1.900 px, So sánh chen vào khung Phụ, mỗi bản 90 đến 150 px chữ | mỗi bản sẽ còn dưới 320 px chữ thì mở ở tab mới; đủ thì ở khung Phụ. Tính theo **hai cột trong một khung**, trước khi mở |
| 2 | 1.100 px đã là tab mới mà mỗi bản khoảng 160 px | thu cột công cụ khi vào So sánh, trả lại khi rời |
| 3 | Mở So sánh rồi bấm ← → không chạy ở Soạn thảo thật | chạy ngay, cả khi mở bằng phím |
| 4 | Khung bản cũ có hai dòng đầu, hai nút đóng, hai tên («Tài liệu», «Khung Phụ») | một dòng đầu: tên bản, «Chỉ đọc», các lệnh, một nút đóng. Vai là Phụ; đứng một mình trong tab thì không gọi là «Khung Phụ» |
| 5 | Một phiên bản, có ba mốc: «Chưa có mốc để so sánh» nằm trên «Các mốc (3)» | «Mới có một phiên bản. Mở «Các mốc» để đọc lại bản trước.»; kho chỉ đọc thì không khuyên lưu |
| 6 | Mỗi hàng chỉ có giờ tạo | thêm «Sửa lần cuối 14:35», lấy từ mốc cuối mà `ver_list` đã trả; bản chưa sửa gì thì không thêm |
| 7 | Đóng So sánh hay khung bản cũ thì focus rơi về `body` | về đúng nút của hàng đã mở, ở mọi bề rộng |
| 8 | Ba nút của một hàng xếp thành ba dòng ở bề rộng mặc định | «Mở ở khung Phụ» và «So sánh» chung một dòng; 676 px thấy ít nhất ba phiên bản |
| 9 | Hộp Đặt làm bản chính mở với focus ở ×, Enter là đóng | focus ở nút chính, Enter là đặt; hộp Khôi phục focus ở «Hủy» |
| 10 | Mốc chỉ có ngày giờ tới phút, ba lượt trong một phút giống hệt; mở ra thì đầu khung ghi như mở cả v1 | gọi bằng giờ: «v1 · 09:08», khác hôm nay thì thêm ngày: «v1 · 29/12 09:08», trùng phút thì thêm giây: «v1 · 09:08:21»; cùng một tên ở danh sách, tên tab và đầu khung |
| 11 | 60 phiên bản; kho chỉ đọc; lỗi so sánh | như nay |

## Phạm vi sửa

`app/src/lib/features/versions/`, `app/src/lib/features/studio-tabs/` (chỗ quyết định mở ở đâu, chỗ trả focus), `app/src/app/StudioPage.svelte` (vai của khung, thu cột), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Ngưỡng 320 px tính trên **bề rộng chữ** của mỗi bản (đã trừ lề và khe giữa), hằng `COMPARE_PANE_TEXT_MIN` cạnh `SMALL_MIN` ở `layout.ts`; không dùng thẳng `SMALL_MIN`, vì số đó là của cả ô khung.
- Hàng 3: Soạn thảo đưa focus về thân khung sau khi trang tự nhận focus. Để khung có mốc nhận focus ở phần So sánh; ca thử chạy trên Soạn thảo thật (`versions-live.spec.js`).
- Hàng 9 sửa ở hai hộp này, không sửa `Dialog.svelte` (#1384 đang sửa).
- Hàng 10: **không đánh số mốc**: app tự dọn mốc cũ, số sẽ trỏ sang bản khác.
- Hàng 6: «mốc cuối» là lần lưu cuối có đổi chữ trong `revisions` mà `ver_list` trả, không phải mốc cuối phiên.
- Số tiếng của từng phiên bản (A13) cần lõi trả thêm: để ngoài.
- #1384, #1410, #1413, #1424, #1425, #1433, #1434, #1435 đang sửa Soạn thảo hay `versions/`: bên gộp sau lấy `main`.
- Hàng 4: khung có `snapshot` đổi vai từ `doc` sang `side`, **vẫn không bao giờ có quyền sửa** («Sửa ở đây» ẩn); sửa chú thích ở `tabs.ts` dòng 41.
- Phần 2 hàng 5: `ver_set_main` đã nhận `version_id` trống, chỉ cần mở rộng `onsetmain` ở `VersionsPanel.svelte`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100, 1.440, 1.600, 1.900 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** bản đồ phiên bản, nhánh; ngày đăng, đổi tên ([P-F46](P-F46-cot-phien-ban-luot-hai.md)).

## Phần 2 · «Bản chính» chỉ còn một nghĩa: phiên bản được đọc, xuất, đăng (từ P-F47 cũ)

### Mục tiêu

v1 là bản chính, đang viết v2, mở thêm một tab: thanh trạng thái ghi «Khung Chính ở: Chương 12» và «v2 · bản chính là v1». Nay ghi «★ Bản chính: Chương 12» rồi «v2», nên tác giả tin v2 là bản sẽ xuất, trong khi bản xuất lấy v1.

### Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | «★ Bản chính: <tab>» ở thanh trạng thái; «Tab đang chứa bản chính» | «Khung Chính ở: <tab>»; «Tab có khung Chính». Không nói «đang viết», vì quyền sửa có thể ở khung Phụ của tab khác |
| 2 | Hộp đóng tab, hộp đổi khung: «giữ bản chính “…”», «đặt “…” làm bản chính» | «đang có khung Chính “…”»; «đưa “…” vào khung Chính», nút «Đưa vào khung Chính» |
| 3 | «v2», không nói gì thêm khi bản chính là v1 | «v2 · bản chính là v1»; bấm mở cột Phiên bản. Thanh hẹp thì mục này gấp vào ⋯ **sau cùng**: đây là chỗ duy nhất cho biết đang viết bản nào (HD-224) |
| 4 | Bản đang viết đúng là bản chính | «v2 · bản chính», như nay |
| 5 | Đã tự chọn bản chính thì không về tự động được | ⋯ của phiên bản có «Để bản chính tự theo bản viết gần nhất», có Hoàn tác. Lệnh này dời luôn chỗ viết: đi qua hàm chung của P-E25 (khép phiên, gọi lệnh, mở lại), câu báo luôn nêu bản đang viết: «Bản chính là v1. Bạn đang viết v1» |
| 5a | Vừa tạo v3 chưa gõ rồi bật tự động; đang viết v2, bật rồi Hoàn tác | như câu báo nói; Hoàn tác trả bản chính, không hứa trả chỗ viết |
| 5d | Quyền sửa ở tab khác tab có khung Chính | hai câu trên thanh không trái nhau |
| 5b | Đang xem v1, đang viết v2: hộp Khôi phục nói «v2 trở về…» rồi ghi vào **v1**; hộp Tạo nói «Nguồn: v2» rồi chép **v1** ([#1262](https://github.com/nguyenvanhoang0/Lilikan/pull/1262)) | hai hộp gọi đúng phiên bản sẽ bị ghi, sẽ được chép; ca thử đọc chữ trong hộp |
| 5c | Lượt đọc `verList` trước khi khôi phục không có hạn chờ, khung khóa mãi | có hạn như mọi lượt khác, hết hạn thì báo và Thử lại |
| 6 | Tên cho trình đọc màn hình, bảng lệnh, phím | cùng chữ mới |

### Phạm vi sửa

`app/src/lib/features/resume/`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/versions/`, `app/src/lib/features/settings-general/` (tên ô «Bản chính» và câu của mục này), `app/src/app/StudioStatus.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust; hàng 5 cần lệnh thì dùng `ver_set_main` sẵn có, thiếu thì dừng và nêu ở PR.

### Hợp đồng

- Chữ «bản chính» ở `resume.card`, `resume.toc`, `search.target`, `studio.export` nói đúng về phiên bản: giữ.
- L3 dòng 42, A0: ghi Chỗ lệch bản sao để sửa thiết kế.
- [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md), [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md) đang sửa thanh trạng thái: bên gộp sau lấy `main`.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi luật chọn bản chính (chờ chủ dự án).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Phần 2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi hàng của Bảng ca; hàng 1, 3, 7 có ca Playwright đỏ trước khi sửa.
- [x] Phần 2: Hàng 5b **làm trước nhất**. Thêm ca trên màn cho ca 11 của P-E25.
- [x] Phần 2: Mọi hàng đạt; tìm trong `app/src` không còn «bản chính» nói về tab, khung. Ngoại lệ: năm chú thích ngoài Phạm vi sửa vẫn gọi khung Chính như vậy (`App.svelte`, `command-palette/live.ts`, `command-palette/profiles.ts`, `studio-context.ts`, `edit-handover.ts`); không có chữ nào tác giả thấy (câu hỏi 3).
- [ ] Phần 2: **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1558 đã duyệt Đạt.

## Không làm

So sánh ba bản.

## Bàn giao

Đã đọc 18/18. Khung tạm, bản sao canvas `1798614438-7b78`; nợ hình ở [P-F69](../phat-trien/no-hinh/P-F69.md).

**Cách làm**

- So sánh ở khung Phụ chỉ khi mỗi bản đủ 320 px chữ (`COMPARE_PANE_TEXT_MIN`), không thì sang tab mới. Hàng 2 nhờ P-F14: mỗi tab nhớ cột riêng, nên tab So sánh mở với cột đã thu, rời thì cột trở lại. Lề khung So sánh còn 16 px, lề hai bản và lề đoạn 8 px, nhờ đó 1.100 px vẫn đủ 320 px khi thanh cuộn chiếm chỗ và phông rộng.
- Khung mốc là `side` nhưng `isWritable` chặn quyền sửa và khung Chính ở mọi lối, cả phím và Bảng lệnh.
- Hộp Tạo, Khôi phục đọc `writesTo`: bản đang hiện ở khung, tức bản sẽ được chép hay ghi.

**Chạm ngoài Phạm vi**

- `command-palette/vi.json`: tên lệnh theo hàng 6 của Phần 2.

**Chỗ lệch bản sao**

- A0, L3 dòng 42: «★ Bản chính: <tab>» và «Đặt làm chính» nay là «Khung Chính ở: <tab>» và «Đưa vào khung Chính».
- A24 `.vcol`: nhãn đứng cùng dòng tên; bản chính tự chọn có thêm nút ⋯.
- A24 «Chưa có mốc»: thêm câu cho lúc có một phiên bản đã có mốc, và cho kho chỉ đọc.

**Bộ thử và chỗ còn lại**

- Đầu khung giữ trọn số bản và mốc; tên tài liệu và tên tác giả gõ co lại, có «…» (`splitSnapshot`).
- `versions-live.spec.js` đo khi có thanh cuộn; ca 1.100 px và ca 676 px chạy thêm với phông rộng như phông của CI.
- Phiên bản tạo và sửa hôm khác thì dòng giờ vẫn xuống hai dòng, hai lệnh của hàng thứ ba phải cuộn.

**Câu hỏi cho TL**

1. Tab mở riêng cho So sánh hay bản cũ nay đóng theo khung và về tab có bài, trừ tab đã đặt tên. Giữ vậy được không?
2. Dải So sánh giữ «Đóng so sánh» theo A24, nên khung So sánh còn hai nút đóng (nút kia là × của khung). Hàng 4 chỉ nói khung bản cũ. Có bỏ một nút không?
3. Vài chú thích ngoài Phạm vi (`App.svelte`, `edit-handover.ts`, `studio-context.ts`, `command-palette/`) vẫn gọi khung Chính là «bản chính». Để phiếu dọn sau?

**Đóng phiếu (TL, 31/12):** PR #1558 đã gộp vào `main` qua PR ghép #1612.
