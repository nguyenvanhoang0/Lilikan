# P-F46 · Bản cũ: mở lại đúng bản đã đăng, viết bản mới từ đây, so một mốc, đóng thì về Chương, đổi tên

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** Phiên bản, Tiến độ, Soạn thảo.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-100, MD-102, MD-105, MD-106 và phần màn của MD-104. TL gom vào một phiếu để chạy CI một lần. TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 1, 6. TL sửa 30/12 theo [đối chiếu giao diện 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1610-phien-ban.md). TL sửa 31/12 theo [đối chiếu mục đích 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0712-phien-ban.md). Chủ dự án chốt 31/12 08:03, câu 39 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 31/12 theo mô phỏng [#1646](https://github.com/nguyenvanhoang0/Lilikan/pull/1646). TL sửa 31/12 theo mô phỏng [#1655](https://github.com/nguyenvanhoang0/Lilikan/pull/1655).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N4), UI/UX · **Mô phỏng** #1655 đã duyệt 31/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md) đã gộp #1262) ([P-G19](P-G19-doi-ten-va-bo-phien-ban-vua-tao.md) đã gộp #1401) ([P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md) đã gộp #1558); **Mở khóa** [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md)

## Mục lục đọc

**16 mục · khoảng 6.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F46`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-E25-noi-cot-phien-ban.md` | dòng 24–90 | 24–90 | 1.303 |
| 2 | `app/src/lib/features/versions/VersionPane.svelte` | dòng 1–230 | 1–230 | 602 |
| 3 | `app/src/lib/features/versions/CreateVersionDialog.svelte` | dòng 1–93 | 1–93 | 280 |
| 4 | `app/src/lib/features/versions/VersionCompare.svelte` | dòng 1–154 | 1–154 | 583 |
| 5 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 398–468 | 398–468 | 194 |
| 6 | `app/src/lib/features/progress/ProgressRow.svelte` | dòng 25–40 | 25–40 | 34 |
| 7 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 190–215 | 190–215 | 353 |
| 8 | `app/src/lib/features/versions/version-book.ts` | dòng 150–170 | 150–170 | 55 |
| 9 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 1–140 | 1–140 | 560 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 150–200 | 150–200 | 233 |
| 11 | `app/src/lib/features/versions/version-writer.ts` | dòng 118–294 | 118–294 | 654 |
| 12 | `app/src/lib/features/versions/version-writer.test.js` | dòng 165–295 | 165–295 | 525 |
| 13 | `app/src/lib/features/versions/live-versions.svelte.ts` | dòng 220–250 | 220–250 | 145 |
| 14 | `src-tauri/src/tests/version.rs` | dòng 800–985 | 800–985 | 728 |
| 15 | `src-tauri/src/tests/version.rs` | dòng 1195–1210 | 1195–1210 | 54 |
| 16 | `crates/lilikan-core/src/foundation/n4_versions/tests/rename_undo.rs` | dòng 400–420 | 400–420 | 107 |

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

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 6 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ghi đã gửi cho ai (P-F48).

## Bàn giao

**Trạng thái:** làm dở ở PR nháp #1678, dừng lần hai vì chạm mốc ngữ cảnh. Đã đọc 16/16. Phần đã làm có bộ thử xanh.

- **Xong:** ca 1, 2, 3, 3b, 3c, 4, 5, 6, 7, 9, 11, 12, 12b, 13; lệnh `ver_set_working`; `ver_set_main` không dời chỗ viết.
- **Chưa làm:** ca 8, 14; ca 10 mới có ở hai lệnh của khung bản cũ, chưa có bộ thử riêng; **hai Quyết định TL 31/12 22:08 ở PR**: ca 12c (mở Chương từ mục lục khi đang viết bản khác thì khung chỉ đọc) và lõi trả số phiên bản kế tiếp cho hộp Tạo; ca so cầu mẫu với lõi thật; tệp nợ hình; ảnh chụp.
- **Cách làm, lượt hai:** Tiến độ mở bản cũ bằng địa chỉ Soạn thảo có `?revision=&version=&published=`; vỏ bỏ phần đó sau khi nhận. Cột tính lần đăng ở `versions/published.ts` từ `pub_story_progress_get`. `planMark` (trước là `planComparison`): mọi khung mốc thiếu chỗ thì sang tab mới, không hỏi.
- **Kho sẵn sàng:** nút hàng mở thẳng bản đã lưu, nên «Ghi lần đăng…» chuyển vào ⋯. Lần đăng của Chương ở Lưu trữ nay có hàng, kèm lý do chưa mở được.
- **Cách làm, lượt một:** đặt bản chính không khép phiên viết. Tự lưu chen giữa thì thử lại tối đa 3 lượt. Tạo từ bản trên màn gửi thẳng `source_revision_id`; Hoàn tác về đúng mốc đang viết lúc trước.
- **Điểm nối:** ca 12c dùng `otherWorking`, `openWorking` ở `StudioPage.svelte` và `ver_set_working`. Ca 8 nối vào `buildPlaces` (`compare.ts`) và `VersionPane.svelte`.
- **Ca thử cũ đổi kỳ vọng:** `n4_versions/tests/resume.rs` (3 ca), `rename_undo.rs` (`undo_after_leaving…`), `src-tauri/src/tests/version.rs` (`case_7`, `case_9`, `case_10`, `realigning…`, ca gửi lại `ver_restore`), `version-writer.test.js`, `versions.test.js`, `versions.spec.js`, `versions-live.spec.js`; `progress.spec.js` (Kho sẵn sàng, «Mở bản v2»).
- **Ngoài Phạm vi sửa, chỉ bộ thử:** `n5_search/tests.rs`, `n5_search/tests/workflows.rs`, `workflows/rebuild.rs`, `n1_vault/import/tests/removed_versions.rs`.
- **Chỗ lệch bản sao:** A24 mục 2, A3 F12: hộp Tạo có hai ô tên. Hai lệnh của bản cũ nằm ở hàng riêng dưới đầu khung.
- **Câu hỏi cho TL:** Ca 6 ghi 1.440 px, nhưng ở 1.440 px với cột Phiên bản mở, vùng viết vẫn đủ hai khung (từ 950 px) nên bản cũ mở cạnh Chương; hẹp hơn mới sang tab mới (ca thử chạy ở 1.240 px). Có đúng ý không?
- **Tiêu hao:** 2 phiên; ngữ cảnh ước lượng trên 150k; không đo được % hạn mức.
