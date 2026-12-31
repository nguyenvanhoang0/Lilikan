# P-E68 · Soạn thảo nhớ bố cục tab và khung khi mở lại app

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-E49](P-E49-cong-cu-o-khung-phu.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 8. 09 §Soạn thảo đòi nhớ bố cục theo Doc và ngữ cảnh trên máy. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 8 (TL 29/12). TL sửa 30/12 theo mô phỏng [#1348](https://github.com/nguyenvanhoang0/Lilikan/pull/1348). Cột công cụ tách sang P-E49. Công tắc ở Cài đặt do TL chọn thêm. TL chốt 30/12 theo mô phỏng vòng 2 [#1378](https://github.com/nguyenvanhoang0/Lilikan/pull/1378). TL sửa 30/12 theo [đối chiếu mục đích 19:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1914-viet-hang-ngay.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N3), Hợp đồng · **Mô phỏng** #1378 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1139) ([P-E84](P-E84-mo-chuong-bat-ky-canh-ban-van.md) đã gộp #1261); **Mở khóa** [P-E49](P-E49-cong-cu-o-khung-phu.md)

## Mục lục đọc

**14 mục · khoảng 6.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E68`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 290–297 | 290–297 | 219 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 366–386 | 366–386 | 666 |
| 3 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 1–176 | 1–176 | 939 |
| 4 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 1–90 | 1–90 | 565 |
| 5 | `docs/phieu/P-B95-soan-thao-nhieu-tab-voi-doc-that.md` | dòng 34–95 | 34–95 | 1.444 |
| 6 | `app/src/app/App.svelte` | dòng 1346–1427 | 1346–1427 | 395 |
| 7 | `app/src/app/App.svelte` | dòng 1232–1268 | 1232–1268 | 181 |
| 8 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 459–540 | 459–540 | 394 |
| 9 | `app/src/app/StudioPage.svelte` | dòng 301–324 | 301–324 | 136 |
| 10 | `src-tauri/src/vault.rs` | dòng 443–518 | 443–518 | 365 |
| 11 | `app/src/lib/workspace/writing-session.ts` | dòng 167–193 | 167–193 | 156 |
| 12 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 76–82 | 76–82 | 154 |
| 13 | `app/src/app/App.svelte` | dòng 1336–1445 | 1336–1445 | 554 |
| 14 | `app/src/app/App.svelte` | dòng 1237–1262 | 1237–1262 | 107 |

## Mục tiêu

Tác giả đang mở ba tab; tab giữa chia hai khung, Chương 12 cạnh Chương 3. Đóng app, mở lại: đúng ba tab, đúng hai khung, con trỏ ở Chương 12, và Chương 12 là khung sửa được.

## Bất biến

1. **Mở lại đúng như lúc đóng:** bản chính vẫn là bản chính, đúng một khung có quyền sửa và là khung đang sửa lúc đóng, dù đó là khung Phụ. Mở lại không ghi gì vào Doc, không mất chữ (Bất biến 2 và 5 của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md)).
2. Bố cục hỏng, cũ, hay trỏ Doc không còn thì bỏ **đúng khung đó**, các khung khác vẫn mở; không còn khung nào thì mở như hôm nay.
3. Bố cục là thiết lập **trên máy**, theo kho; không vào gói sao lưu.
4. **Điểm Viết tiếp chỉ cho vị trí con trỏ,** không đổi vai trò khung. Nó trỏ Doc ngoài bố cục (tắt ngang trước lượt ghi) thì mở Doc đó ở tab mới, tab đó được chọn và **giữ quyền sửa** (tác giả vừa viết ở đó), không thay bản chính; đây là ngoại lệ duy nhất của Bất biến 1. Sau khi mở, bấm Viết tiếp hay mở một Chương thì theo điều tác giả vừa bấm.
5. Ghi bố cục không chặn gõ, không tạo lượt lưu nội dung.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 1b | Bản chính là Chương 12, đang sửa Chương 11 ở khung Phụ; đóng, mở lại | giữ nguyên cả hai vai trò (mô phỏng: nay Chương 11 thành bản chính) |
| 2 | Một Chương trong bố cục đã vào Lưu trữ hoặc đã xóa, kể cả ở tab ẩn | tab khác đủ; khung đó bỏ, có một câu |
| 2b | Đọc một Chương bị lỗi tạm thời | giữ khung, có Thử lại; chỉ `notfound.*` mới bỏ khung |
| 3 | Đổi kho; mở lại kho cũ | mỗi kho một bố cục |
| 4 | Tắt ngang ngay sau khi chia khung | mở lại theo lần ghi gần nhất, không lỗi |
| 5 | Khung phụ là bản cũ hay So sánh ([P-E25](P-E25-noi-cot-phien-ban.md)) | mở lại chỉ đọc đúng mốc, hoặc bỏ khung |
| 6 | Dữ liệu bố cục của bản app mới hơn | bỏ qua, mở như hôm nay, không ghi đè |
| 7 | Cửa sổ hẹp hơn lần trước | xếp chồng theo luật 25/12, không mất tab |
| 8 | Đổi bố cục mười lần, không gõ gì, đóng app | không có thế hệ sao lưu mới, mốc kho không đổi |
| 9 | `ed.restore_tabs` tắt | mở như hôm nay, **vẫn ghi** bố cục; bật lại là dùng được ngay |
| 9b | Kho chỉ đọc | nhớ và mở lại được bố cục |
| 10 | Cửa sổ gặp sự cố rồi nạp lại | nạp bố cục, chỉ đọc nội dung khung đang thấy |
| 11 | Tab ẩn chưa mở lần nào | tên tab đúng ngay |
| 12 | Chương 12 ở khung bên đang đọc ở đoạn 11; ra Thư viện, Wiki, Cài đặt rồi về; đóng app mở lại | mỗi khung nhớ đoạn đầu tiên đang thấy (mã đoạn, độ lệch) và về đúng đoạn 11; đoạn không còn thì về đầu bài. Khung đang sửa vẫn theo con trỏ (MD-188) |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/app/StudioPage.svelte`, `app/src/lib/workspace/`, `app/src/lib/bridge/`, `app/tests/`. Chỗ lưu: **một tệp theo máy ở ngoài kho, theo mã kho**. Không dùng `cfg_local_set`: nó ghi vào tệp bản làm việc, làm tăng mốc kho nên bản sao lưu bị coi là cũ và đẩy bớt thế hệ có ích; kho chỉ đọc thì không ghi được. Thêm `app/src/app/App.svelte`, `src-tauri/src/` và bộ thử, `lenh_nen_v0.toml` (hai lệnh `ed_layout_get`, `ed_layout_set`, phiếu cho phép), `tham_so_mac_dinh.toml` (nhịp gộp ghi và cỡ tối đa của bố cục, phiếu cho phép), `app/src/lib/features/settings-general/` (hiện nhóm Soạn thảo với đúng một công tắc), `app/src/lib/i18n/vi.json`, tệp sinh.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** dạng lưu, lúc ghi, thứ tự lúc mở app.
- Mỗi kho một tệp trong vùng dữ liệu của app, khóa theo `vault_id`, ghi tệp tạm rồi thay, theo khuôn sổ kho `vaults.json`. Adapter chỉ thấy một chuỗi JSON có số phiên bản; quá cỡ thì không ghi, giữ bố cục trước, không báo lỗi cho tác giả. `vault_id` lấy từ phiên kho ở adapter, không từ kết quả mở kho (có thể trống); không có mã thì mở như hôm nay. Ghi nốt trong đường đóng cửa sổ; lượt ghi đang chờ không được rơi vào tệp của kho khác.
- Nạp bố cục **trước** khi `StudioPage` dựng, không thì không gian mới một tab ghi đè. Lúc mở đọc `lib_doc_place_get` cho mọi khung.
- Công tắc «Khôi phục tab khi mở lại» ở Cài đặt › Soạn thảo, theo A0. Nhóm này nay đang ẩn; [P-E57](P-E57-cai-dat-soan-thao-that.md) cũng mở nó: phiếu nào gộp trước thì mở nhóm, phiếu sau thêm dòng của mình. Lưu bố cục tác giả chọn, không lưu bố cục hiệu lực khi cửa sổ hẹp.
- Dạng lưu có số phiên bản và **chỗ cho khung không phải Doc** (loại màn, tham số), để P-E49 thêm mà không đổi dạng. Khung lạ ở bản này thì bỏ khung.
- Khóa `ed.restore_tabs` («Khôi phục tab khi mở lại», mặc định bật) đã có trong danh mục: tắt thì mở như hôm nay.
- Sửa ca 22 của P-B95 («mở lại app: một tab, một khung») theo phiếu này, nêu ở PR.
- Dạng lưu chừa chỗ cho **cột công cụ**; phần đó ở [P-E49](P-E49-cong-cu-o-khung-phu.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 20 tab; một cửa sổ.
- **Ngoài miền:** bố cục theo từng Truyện; đồng bộ giữa hai máy.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Phần 1: lệnh, dạng lưu, ghi, mở lại
- [x] Phần 2: chỗ đang đọc (ca 12), công tắc, câu báo (ca 2)
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 3 đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1587 đã duyệt Đạt).
- [ ] Bộ thử của P-B95 đạt, chỉ sửa ca 22.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1587 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1587 đã duyệt Đạt.
- [ ] **Người kiểm:** đóng, mở lại app trên Windows với ba tab.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Mở Wiki, Timeline trong khung (P-E49).

## Bàn giao

**Xong cả hai Phần 31/12** (chia theo Quyết định TL 31/12, #1587). Đã đọc 14/14.

- **Nằm ở:**
  - `workspace/open-layout.ts`: `openLayout` đọc bố cục, chỗ của mọi Doc, chỗ đang đọc và số khung bị bỏ; `reopenStudio` cộng Doc của điểm Viết tiếp.
  - `workspace/frame-reading.ts`: `followReading` nhớ đoạn đầu tiên đang thấy và đưa khung về đó; đầu giấy, dải báo hiện sau thì vẫn giữ, tác giả cuộn thì thôi.
  - `App.svelte`: `rememberLayout` ghi ở mỗi lần đổi bố cục và mỗi lần cuộn, gộp theo nhịp; `readingPlaces` giữ chỗ đọc khi sang màn khác; `openVault` ghi nốt rồi mới đổi kho, và báo số khung không mở lại.
  - `WriteGroup.svelte`: nhóm Cài đặt › Soạn thảo của kho đang mở, đúng một công tắc. [P-E57](P-E57-cai-dat-soan-thao-that.md) thêm dòng ở đây và thêm mã dòng vào `visibleRows`.
- **Chỗ đọc và con trỏ:** chỉ khung không sửa được mới về đoạn đang đọc. Khung đang sửa, lượt Viết tiếp và kết quả Tìm kiếm giữ chỗ riêng.
- **Điểm Viết tiếp:** điểm không đổi từ lượt ghi bố cục thì không mở thêm tab. Ghi hay khôi phục phiên bản cũng dời điểm, nay đã báo vỏ app nên khung đã đóng không mở lại.
- **Bộ thử:** `tests/studio-layout.spec.js` có đủ ca 1–4, 6–12, công tắc, khung tự đóng, tắt ngang; ca 5 ở `saved-layout.test.js`. `docs/phat-trien/hop-dong/mau-bo-cuc/ipc.json` chạy trên cả cầu mẫu và lõi. Ca «đoạn không còn» và «khung đang sửa theo con trỏ» là hồi quy, xanh trên mã cũ. Ở `studio-frames.spec.js` sửa ca 22, 23; ca 14 và ca «startup place» chỉ đổi phần dựng. B10-6 (`writing-flow.spec.js`) chạy với khôi phục tab tắt. `page-scroll.spec.js` chọn nhóm Dữ liệu theo tên, vì Cài đặt có thêm nhóm.
- **Câu hỏi cho TL:**
  1. Mở Chương B chỉ để xem rồi đóng app thì nay mở lại vào B, trước đây vào Chương đang viết. Làm theo Bất biến 1.
  2. Khung bản cũ, So sánh và hồ sơ Wiki mở lại từ đầu, chưa nhớ chỗ đọc; ca 12 chỉ nêu Chương.
- **Môi trường:** Playwright chạy bằng Chromium có sẵn qua cấu hình ngoài repo, không commit.
- **Đọc ngoài mục lục:** `DocPane.svelte`, `caret.ts`, `tool-rail/reading-place.ts` (đường mở và chỗ cuộn), `version-writer.ts` (nơi dời điểm), `SettingsGeneral.svelte`.
- **Tiêu hao:** bốn phiên; ngữ cảnh khoảng 150k token mỗi phiên.

**Đóng phiếu (TL, 1/1):** PR #1587 đã gộp vào `main` qua PR ghép #1680. Soạn thảo nhớ bố cục. Khung bản cũ, So sánh, hồ sơ mở lại từ đầu bài: giữ như PR. Hai mục Nên sửa ở hàng 2 của P-F94.
