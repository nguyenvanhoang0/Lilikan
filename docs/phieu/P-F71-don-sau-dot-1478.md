# P-F71 · Dọn lỗi nhỏ sau đợt gộp 30/12: nơi sao lưu, về Timeline, chỗ tô kẹt, mốc «Đã đăng» sót

- **Tạo lúc** 2026-12-30 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, Timeline, Tiến độ, bộ thử.
- **Bản sửa của** Không có. Các mục Nên sửa trong báo cáo duyệt của [#1412](https://github.com/nguyenvanhoang0/Lilikan/pull/1412), [#1423](https://github.com/nguyenvanhoang0/Lilikan/pull/1423), [#1424](https://github.com/nguyenvanhoang0/Lilikan/pull/1424), [#1397](https://github.com/nguyenvanhoang0/Lilikan/pull/1397). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md). TL sửa 31/12 theo mô phỏng [#1530](https://github.com/nguyenvanhoang0/Lilikan/pull/1530). TL chốt 31/12 theo mô phỏng vòng 2 [#1553](https://github.com/nguyenvanhoang0/Lilikan/pull/1553).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1553 đã duyệt 31/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F71`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 235–410 | 235–410 | 594 |
| 2 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 700–745 | 700–745 | 96 |
| 3 | `app/src/app/App.svelte` | dòng 915–985 | 915–985 | 355 |
| 4 | `app/src/app/StudioPage.svelte` | dòng 825–870 | 825–870 | 205 |
| 5 | `crates/lilikan-core/src/modules/m09_pub/marks.rs` | dòng 150–194 | 150–194 | 202 |
| 6 | `src-tauri/src/backup/manual.rs` | dòng 205–245 | 205–245 | 142 |
| 7 | `src-tauri/src/tests/package_jobs/automatic/failure.rs` | dòng 225–245 | 225–245 | 66 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 93–125 | 93–125 | 176 |
| 9 | `app/src/lib/features/timeline/labels.ts` | dòng 15–51 | 15–51 | 182 |
| 10 | `src-tauri/src/backup/manual.rs` | dòng 366–407 | 366–407 | 183 |

## Mục tiêu

Rút ổ chứa thư mục kho khi Cài đặt đang mở rồi bấm «Sao lưu ngay»: hàng ghi «Chờ sao lưu» như khi mở lại Cài đặt. Từ Timeline mở cảnh của chính Chương vừa viết thì lối về vẫn là «← Timeline».

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thư mục kho mất khi Cài đặt đang mở, «Sao lưu ngay» ghi «Sao lưu lỗi», không có dòng tạm chờ | đọc lại trạng thái sau lượt lỗi khi đang theo thư mục kho, ở **cả** lỗi trả ngay lẫn lỗi lúc xong: «Chờ sao lưu» kèm dòng tạm chờ |
| 2 | Kho nằm trong OneDrive, bấm «Dùng thư mục kho» là hết nơi lưu mà không nói | `vault_backup_list` thêm `vault_folder_unavailable`: lý do của chính thư mục kho, tính cả khi đang dùng nơi khác; `unavailable` giữ nghĩa cũ. Có lý do thì ẩn nút, ghi một câu: `synced` «Kho đang ở trong thư mục đồng bộ nên không dùng làm nơi sao lưu được.», `not_local` «Kho không nằm ở ổ trên máy này nên không dùng làm nơi sao lưu được.»; `no_folder` «Kho chưa có thư mục nên không dùng làm nơi sao lưu được.»; `missing` dùng câu sẵn có |
| 3 | Bấm «Dùng thư mục kho» xong focus về `body` | về «Đổi nơi lưu…» |
| 4 | Chưa có ca thử: sao lưu tay cả Thư viện mất thư mục kho giữa lượt; ổ đầy ở thư mục kho | hai ca ở `src-tauri/src/tests/package_jobs/automatic/`: chờ, không ghi lỗi; `io.disk_full` đúng lý do |
| 5 | Đang viết Chương 12, mở Timeline, bấm cảnh 12.1: lối về thành «← Truyện» | «← Timeline», về đúng chỗ cuộn |
| 6 | Mở cảnh từ Timeline, sang Chương 13, quay lại Chương 12: chỗ tô kẹt, bấm vào bài không mất | rời bài thì bỏ tô |
| 7 | `use-targets.ts` import `../timeline/labels` | hàm nhãn cảnh chuyển sang `app/src/lib/text/`, khóa chữ `timeline.scene.*` giữ chỗ cũ. Phần bộ kiểm đã sang [P-C43](P-C43-bo-kiem-ranh-gioi-chan-that.md) |
| 8 | Lần đăng cũ không có giờ ghi (`recorded_utc_ms` trống): bỏ rồi mà Chương có thể vẫn «Đã đăng» | **giữ nguyên mốc.** Kho không lưu giờ nào khác của lần đăng cũ nên không phân biệt được với mốc tác giả tự đặt: thà sót còn hơn gỡ nhầm. Ca thử: để trống giờ ghi, có mốc tác giả đặt trùng bản, bỏ lần đăng thì mốc đó còn. Lần đăng **có** giờ ghi, kể cả sửa bản trước khi bỏ: mốc trở lại đúng |
| 9 | Ca «đúng 4 giờ vẫn là một buổi» không bắt được khi đổi `>` thành `>=` | đòi bản lưu thứ nhất vắng mặt trong danh sách đầy đủ |
| 10 | Phục hồi xong, bỏ lần đăng có thể không trả lại mốc tác giả đặt trước, vì gói xếp mốc theo ID | `undo_progress` (và `lib_progress_undo`) tìm mốc bị thay theo **giờ xác nhận** nhỏ hơn; trùng giờ mới xét thứ tự ghi. Chữa được cả gói cũ, không đổi định dạng gói; riêng gói cũ có hai mốc trùng đúng một mili-giây thì chưa chữa được, ghi ở Bàn giao. Ca sao lưu, phục hồi, bỏ chạy với cả hai thứ tự ID |
| 11 | Đã xong ở #1500; bỏ qua | ca chập chờn thứ hai của tệp này nằm ở P-F77 hàng 8 |

## Phạm vi sửa

`app/src/lib/features/settings/`, `timeline/`, `ideas/use-targets.ts`, `app/src/lib/text/`, `app/src/app/` (`App.svelte`, `StudioPage.svelte`), `app/src/lib/i18n/vi.json`, `app/tests/`; `src-tauri/src/backup/manual.rs`, `src-tauri/src/tests/package_jobs/automatic/`, `app/src/lib/bridge/` (hàng 2, 4), `crates/lilikan-core/src/foundation/n2_library/` (hàng 10), `crates/lilikan-core/src/modules/m09_pub/`; mô tả `vault_backup_list` (ba trường của P-E75 và trường ở hàng 2), `search_status` (`stalled`) ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); tệp sinh; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Mỗi hàng một ca thử, trừ hàng 7. Hàng nào vướng thì để lại, ghi ở Bàn giao, không giữ các hàng khác.
- Hàng 3: bọc nút bằng một thẻ rồi tìm nút bên trong; không sửa `Button.svelte`.
- #1487 (`progress.rs`, `marks.rs`), #1410, #1435, #1521 (Soạn thảo), #1522 (Cài đặt): bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-10, MHT-11; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** đổi cách chọn nơi sao lưu.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Lõi: hàng 2, 4, 8, 9, 10
- [x] Màn: hàng 1, 3, 5, 6, 7 (hàng 11 bỏ qua theo phiếu)
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi hàng của Bảng ca; hàng 1, 3, 5, 6, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của Cài đặt, Timeline.

## Bàn giao

- **Đã đọc** 10/10. Đọc thêm: `marks.rs`, `corrections.rs`, `scene-book.svelte.ts`, `sample-backup.ts` (chính là mã phiếu sửa); báo cáo mô phỏng #1530, #1553.
- **Đã xong**
  - Hàng 1: lỗi ngay hay lỗi lúc xong, khi đang theo thư mục kho thì đọc lại trước; thư mục mất thì «Chờ sao lưu» kèm dòng tạm chờ, còn lại vẫn giữ lý do lỗi.
  - Hàng 2: `vault_folder_unavailable`; có lý do thì một dòng thay nút. `missing` khi đang dùng nơi khác ghi «Không thấy thư mục kho ở {đường dẫn}. Bản sao lưu vẫn ghi vào nơi bạn chọn.»; đầu mục đã nói tạm dừng thì không nhắc lần hai.
  - Hàng 3, 5, 6, 7: theo Bảng ca. `shownName` đi cùng hàm nhãn sang `lib/text/scene-label.ts`; `timeline/labels.ts` xuất lại vì `scene-forms` (ngoài phạm vi) còn dùng.
  - Hàng 8: mốc chồng cũ được gỡ **trước khi** đổi bản của lần đăng, vì đổi rồi thì không còn nhận ra. Không có giờ ghi thì giữ mốc.
  - Hàng 10: xét giờ xác nhận trước, trùng giờ hoặc đồng hồ lùi mới xét thứ tự ghi.
  - Kho mẫu: thêm `loseVaultFolder` (rút ổ giữa chừng) và `backup-vault=no_folder|not_local`.
- **Lượt ghép 31/12** (lấy `main` sau #1589, #1612, #1660)
  - P-E90: giữ `backupPaused`, bỏ `folderMissing`; `active_destination` đọc trạng thái kho một lần, tính luôn lý do của thư mục kho. Tác giả tự chọn đúng thư mục kho rồi thư mục mất: «Chờ sao lưu», câu tạm dừng hiện một lần, cả khi biết qua lượt sao lưu tay lỗi. Kho mẫu theo cùng luật.
  - P-G24: `replaced_progress` xét ngôn ngữ của mốc hoặc ngôn ngữ lúc ghi, cùng luật giờ xác nhận; nhận mốc của lần đăng cũng theo ngôn ngữ hiện tại của Doc. Thêm ca phục hồi rồi đổi ngôn ngữ, và ca mốc chồng sau khi đổi ngôn ngữ.
  - P-F27: `writtenSceneLabel` ở đó không đổi gì so với bản đã chuyển sang `lib/text`, không có gì phải chép.
  - Hai mục Nên sửa của lượt duyệt: đã sửa câu và thêm ca; chú thích «Ca 5, 8c» về đúng chỗ.
- **Ca đỏ, hồi quy**: hàng 1, 3, 5, 6, 8 (sửa bản rồi bỏ), 10 và phần giao diện hàng 2 đỏ trên mã cũ. Hàng 4, 9 và ca «không có giờ ghi» của hàng 8 là hồi quy; hàng 4, ca Rust hàng 2 và ca «không có giờ ghi» chưa chạy trên mã cũ.
- **Kiểm**: `cargo fmt`, `clippy` sạch. `cargo test`: vỏ 608 ca, lõi mọi ca đạt; ba ca tệp chỉ đọc `p_c13_round_*` trượt khi chạy bằng root, đạt khi bỏ đặc quyền `dac_override`. Sáu bộ kiểm Python, `check`, `lint`, `format:check`, `node --test` 637 ca đạt. Playwright: 410 ca liên quan; một ca đo giờ của danh sách giấy phép (201,5/200 ms) trượt lúc máy đang biên dịch, chạy riêng đạt. Lấy `main` (#1572) xong chạy lại các bộ kiểm tĩnh và ca của vùng đã sửa. Chưa chạy trên Windows.
- **Còn mở**
  - Gói cũ có hai mốc trùng đúng một mili-giây: chưa chữa được (phiếu đã chốt).
  - Lần đăng gắn bản sau khi ghi, trên mã trước P-G22: mốc mang giờ gắn, không khớp giờ ghi nên vẫn có thể sót.
  - Phần hình: `docs/phat-trien/no-hinh/P-F71.md`.
- **Chỗ lệch bản sao**: B4 không vẽ dòng lý do; dựng theo dòng «Nơi lưu cùng ổ…» sẵn có.
- **Tiêu hao**: một phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (hàng 8): lần đăng cũ không có giờ ghi mà **không** kèm mốc nào của nó, mốc tác giả trùng bản đứng một mình thì `owned_mark` vẫn coi là mốc của lần đăng và gỡ khi bỏ, như trước. Mã cũ luôn đặt mốc kèm lần đăng nên chỉ gặp khi mốc kèm đã bị thu hồi tay. Đã giữ nguyên (cách hẹp nhất); có cần đổi không?

**Câu hỏi cho chủ dự án:** Không có.
