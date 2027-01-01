# P-C47 · Mất điện không làm app quên kho; sửa Wiki, Timeline cũng được tự sao lưu

- **Tạo lúc** 2027-01-01 00:50 (UTC+07:00)
- **Ảnh hưởng đến** mở app, sao lưu tự động, phục hồi.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 23:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/2348.md), mục 1, 2, 3; chưa phiếu nào nhận. TL đã đối chiếu `vault.rs` (`save`, `peek`, `lock`), `backup/automatic.rs` (`note_saved`). TL sửa 1/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0130.md). Ca 12 theo [kiểm định mã nguồn 1/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0148.md), mục 2. TL sửa 1/1 theo mô phỏng [#1740](https://github.com/nguyenvanhoang0/Lilikan/pull/1740). TL sửa 1/1 theo mô phỏng [#1748](https://github.com/nguyenvanhoang0/Lilikan/pull/1748). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). TL sửa 1/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0530.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Mô phỏng** #1748 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) đã gộp #1637); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**12 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C47`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 485–560 | 485–560 | 335 |
| 2 | `src-tauri/src/vault/restore.rs` | dòng 160–215 | 160–215 | 224 |
| 3 | `src-tauri/src/backup/automatic.rs` | dòng 60–150 | 60–150 | 469 |
| 4 | `src-tauri/src/backup/automatic.rs` | dòng 355–500 | 355–500 | 549 |
| 5 | `docs/phieu/P-B11-phuc-hoi-tao-kho.md` | dòng 20–60 | 20–60 | 780 |
| 6 | `src-tauri/src/vault.rs` | dòng 620–771 | 620–771 | 720 |
| 7 | `src-tauri/src/vault/known.rs` | dòng 40–90 | 40–90 | 185 |
| 8 | `src-tauri/src/backup/automatic.rs` | dòng 40–59 | 40–59 | 74 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 385–435 | 385–435 | 199 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/storage/workspace_marks.rs` | dòng 1–98 | 1–98 | 287 |
| 11 | `src-tauri/src/search/indexing.rs` | dòng 115–150 | 115–150 | 130 |
| 12 | `src-tauri/src/journal.rs` | dòng 370–416 | 370–416 | 184 |

## Mục tiêu

Mở app rồi mất điện ngay: bật máy lại, app vẫn thấy kho và mở được. Để app mở ba ngày chỉ dựng Wiki và Timeline: thư mục sao lưu có bản chứa phần vừa làm. Nay sổ kho có thể thành tệp rỗng và app không vào được kho nào; còn phần Wiki, Timeline chỉ được sao lưu khi có bài viết được lưu, hoặc lần mở app sau.

## Bất biến

1. Sổ kho hỏng, rỗng hay mất thì app vẫn tìm lại được mọi kho còn trong `vaults/`; không kho nào bị xóa hay ghi đè.
2. Việc dở của một kho không chặn mở kho khác.
3. Mọi thay đổi đã ghi vào kho đều có mặt trong một bản sao lưu tự động trong thời hạn của [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md), không cần sửa bản văn.
4. Kho không đổi gì thì không có thế hệ mới.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Sổ là tệp rỗng, hoặc JSON cụt | mất điện sau khi đổi tên tệp | đọc bản sổ liền trước; mở được kho, có một dòng nhật ký chẩn đoán |
| 2 | Cả hai bản sổ đều hỏng, trong `vaults/` còn đúng một kho | — | dựng lại sổ, mở luôn kho đó; không đọc được kho nào thì nói rõ và có lối Phục hồi, không báo «lỗi ngoài dự kiến» |
| 2b | Như ca 2 nhưng còn hai kho trở lên | — | **không tự mở**: danh sách kèm lần sửa cuối, số Chương, câu «App đã dựng lại danh sách kho. Chọn kho bạn đang viết.»; dấu «bản sao» chỉ nằm ở sổ nên không đoán |
| 2c | Hai bản làm việc cùng trỏ một thư mục kho | — | nêu cả hai, không tự bỏ bản nào |
| 3 | Ngắt giữa lúc ghi sổ | sau khi ghi tệp tạm; sau khi đổi tên | bản cũ hoặc bản mới, không bao giờ dở |
| 4 | Một lượt nối thư mục, hay phục hồi, dở mà không làm nốt được (ổ đã rút) | — | mở được kho khác; lỗi chỉ báo ở kho đó, lần sau thử lại |
| 5 | Kho từng phục hồi vào thư mục A, đã nối sang B; phục hồi gói khác vào A đang trống | — | được. Nay báo «Thư mục này đang là của một kho khác trên máy» |
| 6 | Chỉ sửa hồ sơ, Timeline, Lịch, Quan hệ, Mệnh đề, ý tưởng, thuật ngữ; app không đóng | — | có thế hệ mới của đúng Truyện, trong thời hạn của P-E97 |
| 7 | Sửa hồ sơ Dùng chung, ý ở Thư viện | — | gói Toàn Thư viện so lại theo nhịp sẵn có |
| 8 | Hoàn tác một lượt rà bản dịch | — | như ghi lượt rà |
| 9 | Chỉ mở xem, đổi cỡ chữ, đổi tab | — | không thế hệ mới, không đọc lại mọi gói |
| 9b | Kho 20 Truyện, sửa một hồ sơ | — | so đúng một Truyện |
| 9c | Kho 20 Truyện, ở trang Ý tưởng chung, sửa một ý của Truyện A (đứng cuối hàng) rồi để app mở | — | gói Truyện A có phần vừa sửa, không cần mở Truyện A |
| 9d | Gói Toàn Thư viện đã so mà không đổi; sau đó sửa một hồ sơ Dùng chung, không viết bài | — | so lại, có thế hệ mới |
| 10 | Tắt sao lưu tự động; kho chỉ đọc; mất ổ sao lưu | — | như nay |
| 11 | Đang viết liên tục ở kho 2 triệu từ | — | không khựng; ghi số đo của lượt so |
| 12 | Mở kho 500 Truyện, mỗi Truyện 200 Chương | — | không đọc từng Truyện, từng Quyển để biết nơi nào tắt nhật ký; số câu SQL không theo số Truyện. Nay đi hết Kệ, đo thử khoảng hai giây |

## Phạm vi sửa

`src-tauri/src/vault.rs`, `vault/`, `backup/automatic.rs`, `journal.rs` (ca 12) và bộ thử; `crates/lilikan-core/src/foundation/n6_framework/` (một hàm đọc, ca 12); `crates/lilikan-core/src/foundation/n1_vault/storage/` (chỉ thêm hàm đọc mốc ghi nếu thiếu); `app/src/lib/features/settings/` hoặc `app/src/app/` (câu ở ca 2), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. `crates/lilikan-core/src/foundation/n1_vault/storage/` (nhiều nơi nghe), `src-tauri/src/search/indexing.rs` (chỉ khi đổi cách đăng ký); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `vault_backup_auto`, `vault_registry_list`, `vault_open`, phiếu cho phép), `app/src/lib/bridge/`. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Hai phần, mỗi phần một commit: ca 1 đến 5 và 12, rồi ca 6 đến 11.
- Ghi sổ: ghi tệp tạm, `sync_all`, giữ bản liền trước, rồi đổi tên; viết ngay ở `src-tauri/src/vault.rs`; hàm của lõi không mở ra ngoài. Bản sổ hỏng không bao giờ được chép đè lên bản liền trước còn đọc được.
- **Ca 2b:** `vault_registry_list` trả thêm `rebuilt`; chỉ khi cờ này bật mới đọc và trả `last_modified_utc_ms`, `chapter_count` của từng kho. Bình thường vẫn chỉ đọc sổ. Cờ giữ trong bộ nhớ của phiên, không ghi vào sổ; tác giả chọn một kho thì tắt.
- **Ca 2c:** `Registry::record` nay bỏ mọi mục cùng `folder`. Đổi: chỉ thay mục của đúng **bản làm việc** đang mở (`workspace`); `settle_first` cũng vậy. Hai mục cùng thư mục thì danh sách trả thêm `workspace`, `vault_open` nhận `workspace?` để mở đúng bản tác giả chọn.
- **Ca 6:** mốc ghi là của cả kho, không nói Truyện nào đổi, và tăng cả khi chỉ xem. Vì vậy: một dấu riêng bỏ qua các bảng `local_*` (điểm Viết tiếp, tab, khung, cài đặt), không đổi nghĩa mốc cũ. Lượt tạo bù lúc mở app lo phần còn lại. Dấu này là một số đếm trong bộ nhớ của phiên. `Vault` nay chỉ có **một** chỗ nghe lượt ghi, đang dành cho chỉ mục tìm kiếm: đổi thành danh sách. Nơi nghe chỉ tăng số và đánh thức, không đọc kho trên luồng ghi. `vault_backup_auto` thêm lý do `screen_changed` kèm `scope?` { `story_id` }: `App.svelte` gửi mỗi khi **vào** màn của một Truyện hay màn chung; lượt này chỉ nhớ phạm vi, không chạy sao lưu. Có đổi khi đang ở màn của một Truyện thì xếp Truyện đó; ở màn chung (Ý tưởng, Lưu trữ, Thư viện) hay chưa biết màn thì xếp gói Toàn Thư viện và **mọi** Truyện; một lần ngừng thì chạy **hết** hàng, lần lượt từng gói, lượt bấm tay chen được, như `automatic.rs` đang làm. Xếp thì xóa dấu «đã so, không đổi» của gói đó. Không sửa lệnh nào để tự báo: ca 8 cũng do số đếm này bắt. Lượt so nội dung đã có ở phần sao lưu, không viết lại.
- Ca 12: một hàm đọc ở N6 trả các Truyện, Quyển đang tắt bằng một câu SQL, giữ điều kiện «đang hoạt động» như nay.
- Ca 5: chỉ xét thư mục của lượt phục hồi **chưa xong**; lượt đã xong thì theo thư mục hiện tại của kho.
- [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) (#1689), [P-F88](P-F88-don-sau-cac-dot-31-12.md) (#1706), [P-A93](P-A93-chuyen-thu-muc-kho.md) sửa cùng vùng: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-07, MHT-09.
- **Ngoài miền:** hai app cùng mở một kho; sao lưu khi app đã đóng.

## Tiến độ

- [x] Phần 1, lõi và lệnh: ca 1, 2, 2b, 2c, 3, 4, 5, 12, ca đỏ trước
- [x] Phần 1, giao diện: câu ở ca 2, 2b; lần sửa cuối, số Chương; mở đúng bản ở ca 2c; ca so cầu mẫu với lõi
- [x] Phần 2: ca 6 đến 11
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 5, 6 đỏ trước khi sửa; ca 6 qua lệnh thật.
- [ ] Bộ thử sao lưu tự động, mở kho, phục hồi đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp sao lưu, đổi dạng sổ.

## Bàn giao

Đã đọc 12/12. Ba phiên.

**Phần 1.** `vault/registry_file.rs` ghi sổ bền, giữ bản liền trước `vaults.json.bak`, dựng lại sổ từ `vaults/`. Việc dở của một kho chỉ chặn đúng thư mục của nó. Màn `RebuiltVaults.svelte` nêu kho, lần sửa cuối, số Chương; không đọc được kho nào thì nói rõ, kèm lối Phục hồi.

**Phần 2.** `Vault` có nhiều nơi nghe; `observe_content_commits` bỏ qua lượt chỉ đổi bảng `local_*`. `automatic/changes.rs` nhớ phạm vi theo màn. Lượt so lỗi thì nhớ lại cho lần ngừng kế, không tự chạy lại.

**Cách chọn hẹp nhất.**

- Dấu đổi là một tập phạm vi trong bộ nhớ, không phải một số đếm.
- Lượt lưu bản văn không tính vào dấu này, vì `note_saved` đã báo đúng Doc. Nhờ vậy lượt khép phiên không có chữ mới không hẹn giờ, như P-E97.
- Rời Soạn thảo chỉ xếp Truyện vừa viết; phần đổi ở Truyện khác giữ hẹn giờ.
- Giao diện chỉ báo khi Truyện của màn đổi. Hồ sơ, Timeline không ghi Truyện trong địa chỉ nên theo nơi đã mở trang đó.
- Danh sách dựng lại chỉ ghi xuống đĩa khi một kho được mở hay một lượt phục hồi bắt đầu; còn bản làm việc không đọc được thì không tự mở kho còn lại.
- Gộp với P-G11: lượt thay kho hỏng chưa xong cũng chỉ chặn đúng kho đó, và vẫn dùng lại được thư mục cũ.
- Sổ chỉ giữ được một lượt nối dở: kho khác muốn nối nhận `conflict.state`.

**Sửa theo duyệt vòng 1.**

- Mỗi lần đọc sổ, kể cả sổ lành, app xét lại thư mục trong `vaults/` chưa có trong sổ: kho bị giữ lúc dựng lại sổ tự hiện lại khi đọc được.
- Kho hỏng mà không có trong sổ vẫn phục hồi được vào thư mục cũ hoặc thư mục mới; bản cũ cất như P-G11, ngắt giữa chừng thì làm nốt. Thư mục cũ không trống phải đang giữ bản sao lưu của đúng kho đó. Kho đang bị giữ trả `vault.locked`, không bị thay.
- `vault_registry_list` trả thêm `unreadable_count`; màn chọn kho nêu số kho chưa đọc được.
- Lượt báo màn lỗi thì lần đổi trang kế báo lại.
- Hai ca cũ đổi theo: bản làm việc sót lại thiếu tệp chính nay được cất riêng thay vì chặn lượt phục hồi (P-G16, vẫn không trộn); kho gốc còn bản làm việc thì tự vào lại sổ (P-G43, ca 8c).

**Số đo ca 11** (bản debug, máy đám mây, 400 Chương, 2,3 triệu từ): so cả Truyện 8,0 giây ở luồng nền; 313 lượt lưu liền trong lúc đó, chậm nhất 68 ms; lúc nghỉ chậm nhất 8 ms. Chưa đo trên Windows.

**Giới hạn.** Sửa hồ sơ Dùng chung từ màn của Truyện A: chỉ so Truyện A và Toàn Thư viện. Truyện khác đang dùng hồ sơ đó chờ lượt tạo bù lúc mở app.

**Nợ hình.** Bản thiết kế chưa vẽ màn chọn kho sau khi dựng lại sổ; hàng theo khuôn danh sách kho ở Cài đặt.

**Ngoài Phạm vi sửa.** `editor.rs`, `state.rs`: nối nơi nghe. `tools/ci_scope.sh`: một dòng cho tệp mẫu.

**Câu hỏi cho TL.**

1. Dòng chẩn đoán của ca 1 dùng loại `restore_failed`, mã `io.unreadable`. Thêm loại riêng cho sổ kho không?
2. Bản liền trước thiếu lần mở cuối: vừa mở kho B lần đầu mà sổ hỏng thì app mở kho A. Giữ vậy không?
3. Câu mới của ca 2: «Lilikan không đọc được kho nào trên máy này. Các tệp vẫn được giữ nguyên. Bạn có thể phục hồi từ bản sao lưu.» Được không?
4. 17 §7.3 chưa nói sửa ngoài bản văn cũng được tự sao lưu; tệp đó ngoài Phạm vi sửa nên chưa đổi.

Bốn câu trên TL đã trả lời 1/1, giữ như PR. Câu mới:

5. Câu ở màn chọn kho: «Còn 1 kho chưa đọc được nên chưa có ở đây. Các tệp vẫn được giữ nguyên. Kho đó sẽ hiện lại khi đọc được, hoặc bạn có thể phục hồi từ bản sao lưu.» Được không?

**Người kiểm:**

**Tiêu hao.** 3 phiên; không đo được phần trăm hạn mức.
