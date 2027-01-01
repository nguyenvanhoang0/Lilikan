# P-F46 · Bản cũ: mở lại đúng bản đã đăng, viết bản mới từ đây, so một mốc, đóng thì về Chương, đổi tên

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** Phiên bản, Tiến độ, Soạn thảo.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-100, MD-102, MD-105, MD-106 và phần màn của MD-104. TL gom vào một phiếu để chạy CI một lần. TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 1, 6. TL sửa 30/12 theo [đối chiếu giao diện 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1610-phien-ban.md). TL sửa 31/12 theo [đối chiếu mục đích 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0712-phien-ban.md). Chủ dự án chốt 31/12 08:03, câu 39 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 31/12 theo mô phỏng [#1646](https://github.com/nguyenvanhoang0/Lilikan/pull/1646). TL sửa 31/12 theo mô phỏng [#1655](https://github.com/nguyenvanhoang0/Lilikan/pull/1655).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N4), UI/UX · **Mô phỏng** #1655 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md) đã gộp #1262) ([P-G19](P-G19-doi-ten-va-bo-phien-ban-vua-tao.md) đã gộp #1401) ([P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md) đã gộp #1558); **Mở khóa** [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md)

## Mục lục đọc

**16 mục · khoảng 6.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F46`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-E25-noi-cot-phien-ban.md` | dòng 24–90 | 24–90 | 1.303 |
| 2 | `app/src/lib/features/versions/VersionPane.svelte` | dòng 1–230 | 1–230 | 648 |
| 3 | `app/src/lib/features/versions/CreateVersionDialog.svelte` | dòng 1–93 | 1–93 | 391 |
| 4 | `app/src/lib/features/versions/VersionCompare.svelte` | dòng 1–154 | 1–154 | 614 |
| 5 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 398–468 | 398–468 | 210 |
| 6 | `app/src/lib/features/progress/ProgressRow.svelte` | dòng 25–40 | 25–40 | 36 |
| 7 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 190–215 | 190–215 | 353 |
| 8 | `app/src/lib/features/versions/version-book.ts` | dòng 150–170 | 150–170 | 80 |
| 9 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 1–140 | 1–140 | 517 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 150–200 | 150–200 | 262 |
| 11 | `app/src/lib/features/versions/version-writer.ts` | dòng 118–294 | 118–294 | 626 |
| 12 | `app/src/lib/features/versions/version-writer.test.js` | dòng 165–295 | 165–295 | 506 |
| 13 | `app/src/lib/features/versions/live-versions.svelte.ts` | dòng 220–250 | 220–250 | 82 |
| 14 | `src-tauri/src/tests/version.rs` | dòng 800–985 | 800–985 | 757 |
| 15 | `src-tauri/src/tests/version.rs` | dòng 1195–1210 | 1195–1210 | 82 |
| 16 | `crates/lilikan-core/src/foundation/n4_versions/tests/rename_undo.rs` | dòng 400–420 | 400–420 | 87 |

## Mục tiêu

Độc giả báo Chương 12 trên blog có câu sai. Ở Tiến độ bấm «Mở bản v1»: khung chỉ đọc hiện đúng chữ đã đăng, tên khung «v1 · đã đăng 01/12». Bấm «So sánh với bản đang viết» để thấy đã sửa chưa; đóng lại thì về đúng Chương đang viết. Nay «Mở bản v1» chỉ bung ra câu «Mở bản v1 để đọc lại…» và nút «Quay lại».

## Bất biến

1. Đổi bản chính không dời chỗ viết, không đổi chữ của bản nào.
2. Mở, đọc, so sánh bản cũ không ghi gì vào bản đó.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; «Mở bản đã lưu» ở Kho sẵn sàng | mở đúng `revision_id` của lần đăng hay mục đó; bỏ câu cũ |
| 2 | Bản đã đăng nay ở Lưu trữ, không còn đọc được; ngôn ngữ khác | nói rõ, không mở nhầm bản khác |
| 3 | Cột Phiên bản: phiên bản có lần đăng | dòng «Đã đăng 01/12», bấm thì mở như ca 1; nhiều lần đăng thì hiện lần gần nhất và số lần, đủ mọi nơi đăng |
| 3b | Bài đã gỡ | «Đã đăng 01/12, đã gỡ», vẫn mở được |
| 3c | Đăng kỳ tắt, nhãn «Đã đăng» không có nơi đăng | cũng có «Mở bản v1» theo `revision_id` của nhãn |
| 4 | Đang đọc v1 hay một mốc | có «Viết bản mới từ đây…», mở hộp Tạo với nguồn là bản đang đọc; bản chính không bị ghim |
| 5 | Đang đọc một mốc | có «So sánh với bản đang viết» |
| 6 | 1.440 px, cột Phiên bản đang mở, vùng viết không đủ hai khung | bản cũ và So sánh mở ở tab mới, không hỏi trước; đóng khung thì đóng luôn tab, về Chương, focus ở hàng phiên bản |
| 7 | 1.920 px | So sánh theo hàng 1 của [P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md); bản cũ ở khung phụ |
| 8 | Đoạn «Sửa» dài 150 tiếng đổi một chữ | tô đậm đúng phần chữ khác ở hai bên; vẫn «một chỗ là một đoạn»; trình đọc màn hình đọc được chữ bớt, chữ thêm; đoạn khác gần hết thì không tô vụn |
| 9 | F2 hay ⋯ › «Đổi tên…» ở hàng phiên bản, cả v1 | sửa tại chỗ; vừa tạo xong có Hoàn tác, gõ chữ rồi thì thôi |
| 10 | Kho chỉ đọc | đọc, so sánh được; nút ghi mờ kèm lý do |
| 11 | Gửi Chương đi, bấm tạo phiên bản, đặt tên «Bản gửi chị Lam», viết tiếp: nay tên dính vào v2 là bản đang sửa (MD-243) | hộp ghi «Tạo phiên bản», «v1 giữ nguyên như bây giờ. Bạn viết tiếp ở v2.», ô «Tên cho v2 (bản sẽ viết)» và ô không bắt buộc «Tên cho v1 (bản giữ lại)» gửi bằng `ver_rename`. Câu trống của cột: «Tạo phiên bản mới để giữ nguyên bản này rồi viết tiếp ở bản chép.» |
| 12 | Đang viết v2, đặt v1 làm bản chính: nay chữ gõ tiếp vào v1 mà không báo (MD-244) | **chỗ viết ở yên v2**, con trỏ, chữ chưa lưu và Hoàn tác còn nguyên; thông báo «Bản chính là v1. Bạn vẫn đang viết v2.» Gõ tiếp, đóng app, mở lại, bấm Viết tiếp: vẫn v2; v1 vẫn là bản chính |
| 12b | Đặt v1 làm bản chính, **không gõ gì**, rồi Khôi phục một mốc của v2; Tạo v3; Hoàn tác lượt tạo | chạy cả ba, không `conflict.stale`; cột vẫn ghi «Đang viết» ở v2 |
| 13 | Muốn viết v1 | hàng của bản không đang viết có «Viết bản này»: chỉ dời chỗ viết, bản chính giữ nguyên |
| 14 | Khôi phục mốc tạo lúc chia hay chuyển đoạn (MD-246) | hộp thêm «Mốc này có cả phần nay nằm ở Chương 15. Khôi phục thì phần đó có ở hai nơi.» |

## Phạm vi sửa

`app/src/lib/features/versions/`, `app/src/lib/features/progress/`, `app/src/app/` (mở khung chỉ đọc, đóng tab), `app/src/lib/features/studio-tabs/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Rust (ca 12, 13): `crates/lilikan-core/src/foundation/n4_versions/` và bộ thử; `src-tauri/src/version.rs`, `main.rs`, `src-tauri/src/tests/version.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh ở Hợp đồng, phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- Dùng khung chỉ đọc và lệnh so sánh của [P-E25](P-E25-noi-cot-phien-ban.md); `ver_create` đã nhận `source_revision_id`; đổi tên, hoàn tác tạo dùng lệnh của [P-G19](P-G19-doi-ten-va-bo-phien-ban-vua-tao.md).
- Cột đọc lần đăng từ `pub_story_progress_get`, không từ `pub_record_list` (bỏ lần gỡ, đọc từng nơi một).
- Ca 4: màn đọc bản **đang viết** trước khi `ver_set_main` có thể dời chỗ viết, rồi gửi vào `return_revision_id` của `ver_create_undo` (P-G19).
- Chữ khác nhau tính ở giao diện từ `before`, `after`; theo tiếng, không theo ký tự.
- Mô-đun không import nhau: Tiến độ mở bản cũ qua đường mở chung của app, không gọi `versions/`.
- Ca 12 đổi luật ở lõi: `ver_set_main` (`n4_versions/main_version.rs`) thôi gọi `retarget_resume_points` **và giữ nguyên `working_revision_id`**, phiếu cho phép sửa hàm này và bộ thử của nó. Chỉ bỏ lời gọi thì cột ghi sai «đang viết v1», và Khôi phục hay Tạo phiên bản từ v2 báo `conflict.stale`. Đặc tả 03, 09, 10, 11 và thiết kế lưu trữ đã sửa theo. Đặt bản chính bằng tay thì ghim, nên gõ ở v2 không giành lại bản chính: có ca chứng minh. Ca 4 (`return_revision_id`) kiểm lại vì chỗ viết nay không dời.
- **Lệnh mới `ver_set_working`** { `op_id`, Doc như `ver_set_main`, `expected_rev`, `version_id` }: dời `working_revision_id` và điểm Viết tiếp sang phiên bản đó, không đổi bản chính. Ca 13 dùng lệnh này. `#align()` ở `version-writer.ts` nay mượn `ver_set_main` để dời chỗ viết; sau ca 12 cách đó luôn ra `conflict.stale`, nên đổi sang lệnh mới. `ed_resume_set` không thay được vì chỉ ghi điểm Viết tiếp.
- `ver_set_working`: `version_id` bắt buộc, trả { `version_id`, `working_revision_id` }. Khóa quyền sửa và báo đã lưu như `ver_set_main` ở `src-tauri/src/version.rs`; không thêm mã sự kiện; `expected_rev` cũ mà chỗ viết đã đúng bản đó thì thành công, khác thì `conflict.stale`.
- `ver_set_main` với `expected_rev` cũ: chỉ so bản chính, bỏ phần so chỗ viết ở `main_version.rs`. `landed()` ở `version-writer.ts` cũng bỏ điều kiện «chỗ viết trùng bản chính», không thì lượt mất phản hồi bị báo lỗi oan. Câu «Bản chính là…» ở `live-versions.svelte.ts` đổi theo.
- Các ca thử cũ khẳng định `ver_set_main` dời chỗ viết đổi kỳ vọng, kể tên ở Bàn giao: `tests/version.rs` (khoảng dòng 880, 975, 1200), `n4_versions/tests/resume.rs`, `rename_undo.rs`, `version-writer.test.js`.
- Ca 14 cần nhãn mốc của [P-A99](P-A99-chia-chuong-loi.md): chưa gộp thì để bên gộp sau nối. A24 mục 2, A3 F12: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhánh; phiên bản của bản dịch.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính (ca 14 chờ P-A99)
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 6 qua lệnh thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1678 đã duyệt Đạt).
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1678 đã duyệt Đạt.

## Không làm

Ghi đã gửi cho ai (P-F48).

## Bàn giao

**Trạng thái:** đủ các ca, trừ ca 14. Đã đọc 16/16. Hai Quyết định TL 31/12 và bốn mục HD-411…414 đã làm.

- **Ca 14 chưa làm:** [P-A99](P-A99-chia-chuong-loi.md) chưa gộp nên chưa có nhãn mốc; bên gộp sau nối, đúng mục Hợp đồng.
- **Ca 12c:** khung chính đọc thêm bản đang viết lúc nhận quyền; khác bản trên màn thì chỉ đọc, không dựng phiên viết. «Mở v2» về điểm Viết tiếp của v2. Áp cho mọi đường mở Chương. Tạo, Khôi phục từ khung đó theo bản trên màn.
- **Số kế tiếp:** `ver_list` trả thêm `next_version_no` (không bắt buộc), tính cả phiên bản đã bỏ.
- **Ca 8:** so theo tiếng ở `changedWords` (`compare.ts`). «Khác gần hết» hiểu là chung chưa tới nửa số tiếng.
- **Cầu mẫu và lõi:** cùng chạy `hop-dong/mau-ke/version_commands.json`, cả mã lỗi.
- **Ca thử cũ đổi kỳ vọng:** `n4_versions/tests/resume.rs` (3 ca), `rename_undo.rs` (2 ca), `src-tauri/src/tests/version.rs` (`case_7`, `case_9`, `case_10`, `realigning…`, ca gửi lại `ver_restore`, `undoing_a_version…`), `version-writer.test.js`, `versions.test.js`, `versions.spec.js`, `versions-live.spec.js` (`case 12`: bản chính mở ra chỉ đọc), `writing-session.test.js`, các ca đếm lượt mở Doc (`isWorkingProbe`), `progress.spec.js`.
- **Ngoài Phạm vi sửa:** bộ thử `n5_search/tests.rs`, `n5_search/tests/workflows.rs`, `workflows/rebuild.rs`, `n1_vault/import/tests/removed_versions.rs`; tệp ca `version_commands.json`.
- **Chỗ lệch bản sao:** A24 mục 2, A3 F12: hộp Tạo có hai ô tên; hai lệnh của bản cũ nằm ở hàng riêng dưới đầu khung.
- **Gặp Tập trung (P-E87):** dải báo của ca 12c cất theo các dải khác; ra khỏi Tập trung thì hai nút còn nguyên (có ca thử).
- **TL đã trả lời 1/1 10:37:** ngưỡng «nửa số tiếng» ở ca 8 đúng ý; dải báo khi Tập trung và cổng chờ lưu của ô đổi tên do P-F95 nhận (ca 4d, 4c).
- **Sửa theo duyệt vòng 1:** khung mở từ Tìm kiếm nay rời kết quả khi tác giả chọn bản để viết hay ghi phiên bản (`leaveSearch`). Ca đỏ trên mã cũ ở `search-b29.spec.js`: «Mở v2», tạo khi đang viết v2, tạo khi đang viết v1, đổi bản chính rồi nhận lại quyền sửa; «Viết bản này» là hồi quy. Hoàn tác lượt tạo trả cả tên cũ khi tên chỉ ghi được ở «Thử lại» (ca đỏ ở `versions-live.spec.js`). Thêm ca cho Kho sẵn sàng, Lưu trữ, ngôn ngữ khác.
- **Gặp P-F25, P-E95 (lấy `main`):** hộp «Tạo phiên bản» hỏi khi rời màn nếu một trong hai ô tên có chữ mới. Ô đổi tên tại hàng (ca 9) tự lưu khi rời ô, chưa nối cổng chờ lưu (P-F95).
- **Sửa theo Quyết định TL 1/1 13:35:** «Mở ở khung Phụ» và «So sánh» chung một dòng cả khi cột có thanh cuộn. `.actions` ở `VersionsPanel.svelte`: khe ngang 8 → 4 px, lấn 8 px đệm phải của hàng. Phần dư đo ở 1.440 × 676: phông thường 7 → 19 px, DejaVu Sans 1 → 13 px. Ca «three versions fit…» đo cả ba hàng, đòi có thanh cuộn và dư từ 8 px; đỏ trên mã cũ ở cả hai phông.
- **Hộp «Tạo phiên bản» không giật con trỏ:** ca 11 đỏ lúc có lúc không. Hộp tự đưa con trỏ vào ô đầu thêm lần nữa ở khung hình sau khi mở, nên chữ điền ô thứ hai có thể rơi sang ô đầu. Bỏ lượt thừa, vì `Dialog` đã lo (P-F11). Ca «leaves the cursor…» ở `versions-live.spec.js` đỏ trên mã cũ.
- **Gặp P-F78 (lấy `main` 1/1):** trang Tiến độ nay giữ khung khi chưa đọc được; «Mở bản v1» vẫn nối như cũ. `commands.ts` sinh lại.
- **Tiêu hao:** 6 phiên.

**Đóng phiếu (TL, 2/1):** PR #1678 đã gộp vào `main` qua PR ghép #1935. Mở lại đúng bản đã đăng, viết bản mới từ đây, so một mốc.
