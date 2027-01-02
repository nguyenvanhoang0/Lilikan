# P-C48 · Dời nốt ba chỗ import ngược, bỏ hai hàm cấu hình không ai gọi

- **Tạo lúc** 2027-01-01 13:37 (UTC+07:00)
- **Ảnh hưởng đến** bộ kiểm ranh giới, Soạn thảo, Phiên bản. Tác giả không thấy khác.
- **Bản sửa của** Không có. Câu 1, 2 ở Bàn giao của [#1715](https://github.com/nguyenvanhoang0/Lilikan/pull/1715) ([P-C43](P-C43-bo-kiem-ranh-gioi-chan-that.md)). [kiểm định mã nguồn 2/1 9:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0948.md), mục 2. Ca 5 từ báo cáo duyệt [#1734](https://github.com/nguyenvanhoang0/Lilikan/pull/1734), [#1923](https://github.com/nguyenvanhoang0/Lilikan/pull/1923). [kiểm định mã nguồn 2/1 11:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/1148.md), mục 1. Ca 7 từ job đỏ của đợt [#2011](https://github.com/nguyenvanhoang0/Lilikan/pull/2011). Ca 8 từ báo cáo duyệt [#1998](https://github.com/nguyenvanhoang0/Lilikan/pull/1998).

- **Làn** C · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** S · **Hạng** Thẳng · **Dấu** — · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F46](P-F46-cot-phien-ban-luot-hai.md) đã gộp #1678) ([P-C43](P-C43-bo-kiem-ranh-gioi-chan-that.md) đã gộp #1715); **Mở khóa** —

## Mục lục đọc

**1 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C48`; không mở cả tệp. Đọc đủ 1/1 mục trước khi sửa, ghi "Đã đọc 1/1" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `tools/check_boundaries.py` | dòng 1–84 | 1–84 | 496 |

## Mục tiêu

`tools/check_boundaries.py` không còn ngoại lệ nào cho import từ dưới lên trên ở giao diện. Lõi không còn hàm cấu hình chỉ bộ thử gọi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | `studio-tabs/tabs.ts` và `versions/version-book.ts` còn được tầng dưới import | tách phần dùng chung xuống `app/src/lib/text/` hoặc `app/src/lib/workspace/`; xóa ba dòng ngoại lệ ở bộ kiểm |
| 2 | `cfg_kit_apply` không còn lệnh nào gọi; `cfg_module_set` chỉ bộ thử gọi | bỏ hàm thứ nhất; hàm thứ hai thành hàm giúp bộ thử |
| 3 | Mục lục đọc của phiếu khác trỏ vào đoạn vừa dời | sửa đúng dòng đó, kể tên ở Bàn giao |
| 4 | Ba nơi còn tự viết vòng đọc hết Kệ Truyện: `settings/RecordingSettings.svelte` (`load`), `wiki-browse/new-profile.ts` (`readShelf`), `bridge/tauri-search.ts` (`readShelf`); hai nơi đầu không bỏ Truyện trùng | gọi `readShelfStories`; hàm chung trả thêm `library_context_id` cho Tìm kiếm |
| 5 | Hai ca thử chập chờn: `pages_12` (so số câu SQL của 1 hàng và 200 hàng, P-G72) và `the_fallback_exit_reports_a_hung_save` (đòi ít nhất 150 ms ngay sau khi ngủ 150 ms) | không phụ thuộc đồng hồ hay việc nền; chạy lặp 30 lần đều đạt |
| 6 | So sánh hai bản có một đoạn rất dài, như chữ dán vào không tách đoạn: `changedWords` (`versions/compare.ts`) lập bảng bằng tích số tiếng của hai bản, 12.000 tiếng mất 1,6 giây và 576 MB | có trần số ô, khai ở `tham_so_mac_dinh.toml` (phiếu cho phép); vượt thì không tô từng tiếng, như khi hai bản khác gần hết. Ca thử với đoạn 20.000 tiếng |
| 7 | `src/app/draft-move.test.js` đỏ bảy ca trên Windows với `ERR_OUTDATED_OPTIMIZED_DEP`: nhiều tệp thử Node dựng Vite cùng lúc trên một thư mục `.vite/deps_ssr` | tệp thử Node không dựng pre-bundle, hoặc mỗi tệp một `cacheDir`; đặt ở **một** hàm dựng chung cho mọi tệp, kể tên các tệp đổi; xóa `.vite` rồi chạy lặp 20 lần đều đạt |
| 8 | `tests::activity::late_marks_of_the_previous_doc_keep_their_times_after_a_doc_switch` đỏ ở hai nhánh không liên quan, mất quãng đầu | không phụ thuộc tốc độ máy: đặt giờ bằng đồng hồ của bộ thử; lặp 20 lần đều đạt |

## Phạm vi sửa

các tệp `*.test.js` dựng Vite trong `app/src/` và một hàm chung ở `app/tests/support/` (ca 7); `app/src/lib/features/studio-tabs/`, `app/src/lib/features/versions/`, `app/src/lib/text/`, `app/src/lib/workspace/`, chỗ import ba tệp đó; ba tệp ở ca 4; hai tệp thử ở ca 5; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (ca 6); `crates/lilikan-core/src/foundation/` và `src-tauri/src/` (hai hàm ở ca 2); `tools/check_boundaries.py` (bỏ ngoại lệ); Mục lục đọc ở `docs/phieu/` (ca 3).

## Hợp đồng

- Ca 2: hợp đồng lệnh đã bỏ hai lệnh này ở P-C43, ở đây chỉ còn hàm Rust. [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md) cũng tách `cfg_module_set`: bên gộp sau lấy `main`.
- Chỉ dời và đổi tên chỗ import, không đổi cách chạy; không sửa kỳ vọng của ca thử nào.

## Miền hỗ trợ

- Trong miền: mọi miền đang có, không đổi.
- **Ngoài miền:** thêm luật mới cho bộ kiểm.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; bộ thử sẵn có đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi giao diện.

## Bàn giao

- **Đã đọc** 1/1. Đọc thêm: báo cáo duyệt #1734, #1923, #1998 (nguyên nhân ca chập chờn) và mã của tám hàng.
- **Đã xong**
  - Hàng 1: `tabs.ts`, `layout.ts`, `saved-layout.ts`, `version-book.ts` cùng bộ thử dời xuống `app/src/lib/workspace/`. `SHARED_EXCEPTIONS` rỗng.
  - Hàng 2: `cfg_kit_apply` ra khỏi lõi, nằm ở `configuration/tests/kit_apply.rs` để ca cũ còn dựng được dữ liệu kho cũ. `cfg_module_set` ghi rõ là hàm giúp bộ thử, ẩn khỏi tài liệu, vẫn công khai vì bộ thử của adapter gọi.
  - Hàng 3: sửa Mục lục đọc của P-F29 (11), P-F39 (1, 10, 11), P-G86 (7), P-K35 (1 đến 5). Phiếu `xong` để nguyên.
  - Hàng 4: ba nơi gọi `readShelfStories`; `StoryActions.svelte` cũng vậy vì dùng hàm vừa bỏ.
  - Hàng 5: `pages_12` lệch 39 với 42 khi Quyển có ID nhỏ nhất, đứng đầu trang một hàng; nay hàng đầu cố định. Ca lưu treo đỏ khi việc nền tới móc commit trước lượt lưu; nay chờ đúng lượt lưu và dời giờ bắt đầu, không ngủ. Ca cạnh nó cùng cách dựng, sửa luôn.
  - Hàng 6: `[so_sanh] o_tieng_toi_da` = 4.000.000 ô, khoảng 16 MB.
  - Hàng 7: `app/tests/support/vite-server.js`, 53 tệp thử đổi (kể tên ở thân PR). `noDiscovery` chưa đủ vì plugin Svelte luôn thêm `svelte/*`; hàm chung xóa danh sách đó.
  - Hàng 8: ca giờ dùng mốc của bộ thử; thêm một ca qua lệnh thật, không xét giờ.
- **Ca đỏ trên mã cũ:** hàng 1, 4, 6, 7 đỏ. Hàng 5, 8 dựng lại đúng lỗi CI bằng cách ép thứ tự hay làm chậm; cùng cách ép đó, ca lưu treo mới đạt.
- **Kiểm** Kết quả từng lệnh ở thân PR.
- **Còn mở** Hàng 7 chưa chạy trên Windows: PR chỉ chạy Giao diện trên Linux, đợt gộp mới có.
- **Câu hỏi cho TL**
  1. Hàng 6: số 4.000.000 là tạm, có cần đo trên máy Windows yếu rồi chốt?
  2. Hàng 2: có muốn `cfg_module_set` biến hẳn khỏi bản phát hành? Cần một cờ biên dịch ở `Cargo.toml`, ngoài phạm vi phiếu.
- **Tiêu hao** một phiên; không đo được hạn mức.
