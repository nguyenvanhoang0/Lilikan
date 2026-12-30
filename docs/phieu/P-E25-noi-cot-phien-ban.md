# P-E25 · Cột Phiên bản, so sánh và khôi phục trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-E35](P-E35-chuan-bi-chuong-va-goi-ngu-canh.md).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 3, 12. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL soát và mở 29/12 08:45: phiếu trước đã gộp, số dòng tính lại; chưa mô phỏng. TL sửa theo mô phỏng [#1117](https://github.com/nguyenvanhoang0/Lilikan/pull/1117). Vòng 2 [#1133](https://github.com/nguyenvanhoang0/Lilikan/pull/1133), [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md) mục 2 đến 4, [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1030.md) mục 5: TL chốt nốt. [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 1, 2 (TL 29/12).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N3) · **Mô phỏng** #1133 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B82](P-B82-cot-phien-ban-va-so-sanh.md), [P-B56](P-B56-lenh-tauri-phien-ban.md), [P-A76](P-A76-so-sanh-hai-moc-bo-qua-id-doan.md) đã gộp) ([P-B48](P-B48-noi-timeline-canh.md) đã gộp #1137); **Mở khóa** —

## Mục lục đọc

**18 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E25`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/versions/VersionsPanel.svelte` | dòng 1–60 | 1–60 | 272 |
| 2 | `app/src/lib/features/versions/compare.ts` | dòng 49–143 | 49–143 | 478 |
| 3 | `src-tauri/src/version.rs` | dòng 1–101 | 1–101 | 318 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 63–67 | 63–67 | 89 |
| 5 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 28–65 | 28–65 | 286 |
| 6 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | dòng 13–24 | 13–24 | 101 |
| 7 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 46–140 | 46–140 | 303 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 46–107 | 46–107 | 224 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 478–559 | 478–559 | 240 |
| 10 | `app/src/lib/workspace/edit-handover.ts` | dòng 1–130 | 1–130 | 665 |
| 11 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 385–400 | 385–400 | 77 |
| 12 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 539–560 | 539–560 | 94 |
| 13 | `app/src/app/DocPane.svelte` | dòng 299–372 | 299–372 | 316 |
| 14 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 245–298 | 245–298 | 171 |
| 15 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 334–368 | 334–368 | 124 |
| 16 | `src-tauri/src/journal.rs` | dòng 195–211 | 195–211 | 81 |
| 17 | `app/src/lib/features/versions/VersionsSample.svelte` | dòng 55–75 | 55–75 | 74 |
| 18 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 435–450 | 435–450 | 72 |

## Mục tiêu

Ở Chương 12, tác giả lưu bản đang viết thành v2, viết lại ba đoạn, so v2 với v1 thấy đúng ba đoạn khác, đặt v2 làm bản chính rồi khôi phục một mốc cũ. Gõ ngay sau mỗi bước thì chữ vào đúng bản vừa chọn. Đóng app mở lại vẫn đúng.

## Bất biến

1. Chữ gõ sau mỗi việc vào đúng phiên bản đang hiện trên màn. Tạo v2 rồi gõ 5 chữ: v2 thêm 5 chữ, v1 không đổi.
2. Không lượt ghi phiên bản nào chạy khi còn phiên viết mở; ghi lỗi thì khung mở lại và gõ được.
3. Mỗi việc một `op_id`; Thử lại không tạo phiên bản hay mốc thứ hai.
4. Khung mốc và khung So sánh không bao giờ nhận quyền sửa, không gọi `ed_doc_save`.
5. Hoàn tác trả lại cả bản chính lẫn chế độ tự động.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bản chính tự động, tạo v2, gõ ngay | chữ ở v2, v1 không đổi |
| 2 | Bản chính đặt tay v1, đang viết v2, khôi phục một mốc, gõ ngay | màn hiện mốc vừa khôi phục, chữ ở v2 |
| 3 | Bản chính v1, đang viết v2, mở Chương từ mục lục, bấm Tạo mà chưa gõ | tạo được từ v1, không `conflict.stale` |
| 4 | Như ca 3, bấm Khôi phục | ghi vào v1 đang hiện, không ghi ngầm vào v2 |
| 5 | Đang viết v2, đặt v1 làm bản chính, gõ ngay | chữ ở v1 |
| 6 | Bản chính tự động, đặt v1, Hoàn tác | tự động trở lại |
| 7 | Gõ rồi bấm Tạo; gõ rồi bấm Khôi phục, đóng app mở lại | không mất chữ; bản trước lúc khôi phục có trong «Các mốc» và khôi phục được |
| 8 | Lệnh ghi lỗi sau khi đã khép phiên | báo lỗi, gõ tiếp được |
| 9 | Mất phản hồi khi tạo: Thử lại ngay; Thử lại sau khi đã gõ vào v2 | một phiên bản cả hai, chữ đã gõ còn |
| 10 | Mở mốc khi khung Chính đang ở chính Doc đó, đóng, mở lại; dời Doc | mở được, không nhảy về khung Chính; dời thì cả hai khung đi theo |
| 11 | Mất phản hồi khi khôi phục, Thử lại | một mốc khôi phục |
| 12 | Tạo v2, đóng app khi chưa gõ, mở lại rồi gõ | chữ ở v2; mở từ mục lục thì v1 kèm dòng «Bạn đang viết v2» |

## Phạm vi sửa

`app/src/lib/features/versions/`, chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/versions.spec.js`; `app/src/app/StudioPage.svelte`, `DocPane.svelte`, `features/studio-tabs/`, `lib/workspace/` cho khung chỉ đọc và lượt mở lại; một lệnh **đọc** nội dung một mốc ở `src-tauri/src/version.rs` gọi `revision_content` có sẵn, `main.rs`, `src-tauri/src/tests/version.rs`, `lenh_nen_v0.toml`, tệp sinh (phiếu cho phép). Không sửa luật ở lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props đã có và bộ thử trên dữ liệu mẫu. Bản mẫu đổi `id` thành `versions-sample`, `version-compare-sample`, vì trùng `id` thì bộ thử sổ đăng ký báo lỗi. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh: `ver_list`, `ver_create`, `ver_set_main`, `ver_restore`, `ver_compare`. Lõi đã bỏ qua việc cấp ID và trả vị trí đoạn không đổi ([P-A76](P-A76-so-sanh-hai-moc-bo-qua-id-doan.md)): màn thật chỉ dùng `ver_compare` và `buildPlaces`; `compareContents` chuyển sang tệp riêng của bản mẫu.
- So sánh là một khung chỉ đọc hai cột (`VersionCompare`), khung hẹp thì mở ở tab mới; khung Chính vẫn gõ được. Khung theo [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md). Mở phiên bản hay mốc khác là một loại khung **chỉ đọc**, khóa bằng Doc cộng mốc (So sánh: Doc cộng cặp mốc), không có «Sửa ở đây», «Đặt làm chính», không giữ quyền sửa và không tính vào Bất biến 5 của P-B95 («một Doc một khung»). Nội dung đọc bằng `ver_revision_get`.
- **Tạo, đặt bản chính, khôi phục và Hoàn tác đi chung một hàm, một thứ tự:**
  1. Khép phiên viết bằng `endActiveSession()`, không dùng `flush()`: chỉ khép phiên mới ghi `session_end`, tức mới có mốc, để bản ngay trước lúc khôi phục nằm trong «Các mốc». Lưu lỗi thì dừng.
  2. Đọc `ver_list`, lấy `working_revision_id` làm `expected_rev`. Phiên bản trên màn khác bản đang viết thì trước đó gọi `ver_set_main` với đúng thiết lập bản chính hiện có (tự động thì `null`): lệnh này chỉ đưa bản đang viết về bản trên màn.
  3. Gọi lệnh ghi.
  4. Mở lại bằng `ed_doc_open` với **`workspace_key: null`**, `is_main_pane: true`, dựng phiên mới, đặt lại con trỏ cũ. `DocPane.read()` luôn gửi khóa, mà có khóa thì lõi trả **bản chính**: chữ gõ sau khi tạo v2 sẽ vào v1.
  5. Lệnh ghi lỗi cũng mở lại, để khung không bị khóa mãi.

  **Thử lại gửi đúng yêu cầu đầu,** không đi lại cả năm bước, không tính lại `expected_rev`. Mất phản hồi thì đọc `ver_list` trước khi mở lại: đã có phiên bản mang ID bằng `op_id` thì coi là xong; khôi phục thì revision đang viết bằng `op_id` là xong.

  **Tạo xong, đặt chính hay khôi phục xong** thì ghi điểm Viết tiếp của Doc và của không gian sang revision mới bằng `ed_resume_set`: `ver_create` không dời điểm này, nên đóng app khi chưa gõ thì lần sau mở lại v1. Mở từ mục lục vẫn theo bản chính ([P-A61](P-A61-diem-viet-tiep-theo-ban-chinh.md)); bản đang viết là bản khác thì có một dòng «Bạn đang viết v2» kèm nút mở.

  Sau khi tạo vẫn gọi `ed_doc_open` để nhật ký nhận phiên bản mới; nội dung giống hệt thì giữ trình soạn. `EditHandover.request()` bỏ qua khi khung và Doc không đổi, nên dùng `resume()`. Bản đang ở khung khác giữ quyền thì báo, không ép.
- **Chọn mốc:** cột hiện phiên bản lớn (09, Phiên bản và lịch sử); mỗi phiên bản có dòng «Các mốc» đóng sẵn, mở ra là mốc cuối phiên, mới trước, không kê lần tự lưu. Chọn mốc thì mở khung chỉ đọc; nút «Khôi phục…» nằm ở khung đó, để luôn xem trước (PB-03).
- **Hộp Đặt làm bản chính** ở màn thật bỏ hàng «Dò lại»: lõi chưa có lệnh đếm, số ở bản mẫu là số giả. Neo cảnh giữ theo [P-B56](P-B56-lenh-tauri-phien-ban.md).
- Hoàn tác: đặt bản chính thì gọi lại với bản chính cũ, **trước đó tự động thì gửi `version_id: null`**, gửi ID sẽ tắt chế độ tự động. Trước đó đang viết bản khác bản chính thì lõi đưa chỗ viết về bản chính (09: đổi bản chính thì điểm Viết tiếp chuyển theo): câu báo ghi «Bản chính là v1. Bạn đang viết v1»; khôi phục thì khôi phục về revision trước đó; tạo phiên bản không có Hoàn tác.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Doc 20.000 tiếng, 200 mốc.
- **Ngoài miền:** nhánh; bản đồ phiên bản; trộn hai bản.

## Tiến độ

- [x] Kế hoạch: bỏ, theo [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4
- [x] Lệnh đọc một mốc `ver_revision_get`
- [x] Hàm chung khép, ghi, mở lại, Thử lại, Hoàn tác (`version-writer.ts`), thử trên kho giả
- [x] Nối vào màn: cầu lệnh, cột ở ray, khung mốc và khung So sánh
- [x] Ca theo Bảng ca trên màn, phá thử bốn chỗ
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [x] Đi hết Mục tiêu qua lệnh thật. So hai mốc giống nhau; chỉ có một phiên bản.
- [x] Mốc đã bị dọn (dựng bằng cách sửa kho trong bộ thử, vì chưa có lệnh xóa): `notfound.object` thì đọc lại danh sách.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1262 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi thuật toán so sánh; nhánh.

## Bàn giao

- **Đã đọc:** 18/18. Đọc thêm trọn `DocPane.svelte`, `StudioPage.svelte`, `StudioTabs.svelte`, `ToolRail.svelte`, `autosave.ts`: phần nối nằm ở đó.
- **Kết quả:** cột Phiên bản, khung mốc và khung So sánh chạy trên lệnh thật; dòng «Bạn đang viết v2» có nút mở; mục phiên bản trên thanh trạng thái mở cột (lời TL 29/12).
- **Điểm nối:** `live-versions.svelte.ts` giữ danh sách và lượt ghi; `StudioPage.runExclusive` giữ mọi thao tác xin quyền sửa tới khi ghi xong; `DocPane.claim` mở bản đang viết sau khi ghi; `Frame.snapshot` là khóa mốc của khung.
- **Lỗi tìm ra khi thử trên màn:** chữ tự lưu xong rồi mới Khôi phục thì phiên khép không gửi `session_end`, nên bản cũ không có trong «Các mốc». Đã sửa: Khôi phục thêm mốc cho bản đó trước (`DocPane.markSaved`).
- **Ca:** `versions-live.spec.js` (1–5, 6, 7, 8, 9, 10, 12, chỉ đọc, 1.440 và 1.100 px), `version-writer.test.js` (1–9, 11, 12), `tabs.test.js` (10, dời Doc), `tests/version.rs` (Mục tiêu qua lệnh thật). Màn cũ chưa có cột nên độ đỏ kiểm bằng phá thử: mở lại bằng khóa không gian, bỏ thêm mốc, bỏ giữ trình soạn, bỏ `runExclusive`; bốn lần đều đỏ đúng ca.
- **Ngoài phạm vi:** `live-scenes.spec.js` đếm hai nút trên ray thay một, vì ray có thêm cột này.
- **Kiểm:** xem thân PR. Bộ Playwright chạy trên bộ lệnh mẫu, chưa chạy trong cửa sổ Tauri.
- **Chỗ lệch bản sao:** khung một mốc có thêm nút «Khôi phục…» và hộp hỏi (Hợp đồng); cột có thêm dòng «Các mốc». Hộp bản chính bỏ hàng «Dò lại» (Hợp đồng).
- **Chưa làm:** trạng thái «công cụ tắt», vì `ver.core` là tính năng lõi, không tắt được. Lệnh «Phiên bản» ở Bảng lệnh vẫn mờ, ngoài phạm vi.
- **Tiêu hao:** phiên thứ hai, ngữ cảnh vượt mốc 150k token; không đọc được % hạn mức.

**Câu hỏi cho TL:**

1. Phiên bản trên màn không còn là bản chính, cũng không phải bản đang viết: đã chọn không ghi, báo `conflict.stale`, mở lại bản đang viết. Giữ?
2. Mọi phiên đã tự lưu xong trước khi khép đều không có mốc cuối phiên (`Autosave.flush` không gửi gì khi hết chữ mới), trái A13 «cuối mỗi phiên có sửa». Phiếu này chỉ sửa ở Khôi phục. Mở phiếu sửa cho mọi lượt khép phiên?

**Đóng phiếu (TL, 30/12):** PR #1262 đã gộp vào `main` qua PR ghép #1355. TL trả lời: (1) giữ; (2) giao [P-F44](P-F44-khep-phien-luon-co-moc.md). Ba mục Nên sửa giao [P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md).
