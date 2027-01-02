# P-C43 · Bộ kiểm ranh giới chặn được vi phạm thật; danh sách lệnh khớp hợp đồng; gom bốn chỗ mã chép đôi

- **Tạo lúc** 2026-12-31 01:00 (UTC+07:00)
- **Ảnh hưởng đến** CI, công cụ kiểm, `app/src/lib/`; [P-F71](P-F71-don-sau-dot-1478.md).
- **Bản sửa của** Không có. Không có. TL viết 31/12 theo [kiểm định mã nguồn 30/12 23:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-30/2348.md), mục 1, 3, 5 đến 8; hàng 7 của [P-F71](P-F71-don-sau-dot-1478.md) chuyển phần bộ kiểm sang đây. TL sửa 31/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0130.md). TL sửa 31/12 theo [kiểm định mã 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0148.md). TL sửa 31/12 theo [kiểm định mã nguồn 31/12 21:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/2148.md), mục 3.

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C43`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `tools/check_boundaries.py` | dòng 1–84 | 1–84 | 496 |
| 2 | `app/src/lib/workspace/idea-writes.ts` | dòng 1–25 | 1–25 | 150 |
| 3 | `app/src/lib/bridge/pending-op.ts` | dòng 1–44 | 1–44 | 294 |
| 4 | `app/src/lib/shell/leave-guard.ts` | dòng 1–32 | 1–32 | 183 |
| 5 | `docs/phat-trien/sqlite/so_chu_so_huu.toml` | dòng 1–40 | 1–40 | 142 |
| 6 | `docs/phieu/P-F71-don-sau-dot-1478.md` | dòng 30–50 | 30–50 | 594 |

## Mục tiêu

Người làm lỡ cho màn Ý tưởng gọi thẳng vào màn Timeline, hay cho mô-đun Wiki ghi vào bảng của Thư viện: CI đỏ và nói đúng dòng nào. Nay cả hai đều lọt với kết quả «Đạt 435 · Lỗi 0», nên luật một chủ ghi chỉ còn trông vào người duyệt.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Import chéo giữa hai thư mục tính năng bằng đường dẫn tương đối không bị bắt | đổi mọi import về đường dẫn thật rồi mới xét. Chỗ đang có ghi thành danh sách ngoại lệ theo từng cặp (tệp, thư mục đích); thêm cặp mới là đỏ, sửa xong mà còn trong danh sách cũng đỏ |
| 2 | Mô-đun Rust gọi nhau qua `super::super::` không bị bắt | bắt được, kể cả `use` gộp nhiều dòng |
| 3 | Câu SQL ghi vào bảng của phần khác không bị bắt | so tên bảng trong `INSERT`, `UPDATE`, `DELETE`, `REPLACE` viết thẳng với `so_chu_so_huu.toml`, theo thư mục chứa tệp; bộ thử và codec phục hồi có luật riêng, ghi rõ trong tệp |
| 4 | Lớp dùng chung (`bridge/`, `workspace/`) import ngược lên thư mục tính năng ở sáu chỗ, không công cụ nào báo | dời hàm, kiểu đó xuống `lib/text/` hay `lib/workspace/`; bộ kiểm cấm từ nay |
| 5b | `cfg_module_set`, `cfg_kit_apply` không còn nơi nào gọi từ [P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md), mà vẫn ở hợp đồng và mã chính | bỏ khỏi hợp đồng; bỏ hàm thứ hai, hàm đầu thành hàm giúp của bộ thử. Phần **đọc** sự kiện cũ của hai hàm giữ nguyên |
| 5 | Không ai so danh sách lệnh đăng ký ở `main.rs` với `lenh_nen_v0.toml`: `vault_folder_show` đăng ký mà không có trong hợp đồng; vài lệnh có hàm gọi ở giao diện mà vỏ chưa đăng ký | phép so hai chiều, kèm danh sách «chưa làm» ghi mã phiếu nhận; `vault_folder_show` thêm vào hợp đồng |
| 6 | Hai bản `PendingOp` đã khác nhau: bản chung cho Wiki ở `bridge/pending-op.ts` (P-E31) và bản của Ý tưởng: gửi lại nhận `notfound` thì Wiki cấp mã lượt mới, Ý tưởng giữ mã cũ | mọi màn dùng bản ở `bridge/`, `notfound` nghĩa là chưa ghi; bỏ bản của Ý tưởng. `mayBeWritten` ở `workspace/idea-writes.ts` theo cùng luật, vì ô ghi ý nhanh và trang ý gọi thẳng hàm đó: ca «ghi ý, mất phản hồi, gửi lại» không ghi trùng, không mất chữ; `toolset/change.svelte.ts` dùng luôn nếu không phải đổi hành vi, không thì ghi ở Bàn giao |
| 7 | Vòng «đọc hết danh sách Truyện» chép ở sáu tệp, chỉ một nơi bỏ Truyện trùng khi Kệ đổi giữa hai trang | một hàm chung có bỏ trùng |
| 8 | Hai tệp `leave-guard.ts` giống hệt nhau | một tệp ở `lib/shell/` |
| 9 | Luật gửi lượt ghi cảnh (`sceneWriter`) nằm trong `LiveTimeline.svelte`, cột Timeline phải import thẳng tệp giao diện đó; sửa và xóa cảnh không có hạn chờ nên hộp kẹt khi lõi im lặng | dời sang một tệp `.ts` ở `lib/workspace/`, cùng hạn chờ với `scene-forms/live.ts`; ca «lõi không trả lời: hộp báo chưa rõ kết quả, Hủy và Esc đóng được» |

## Phạm vi sửa

`tools/check_boundaries.py`, một tệp bộ thử mới `tools/test_check_boundaries.py`, một bộ kiểm lệnh ở `tools/`; `app/src/lib/` (`text/`, `workspace/`, `shell/`, `bridge/`, và **chỉ dòng import cùng tệp chép đôi** ở `features/ideas/`, `wiki-browse/`, `wiki-edit/`, `idea-capture/`, `transfer/`, `library/`, `versions/`, `studio-tabs/`; hàng 9 thêm `timeline/`, `scene-forms/`), `app/tests/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh đã có sẵn, phiếu cho phép) và tệp sinh; `AGENTS.md` (một câu nếu cần). Không sửa mã Rust: gặp vi phạm thật trong Rust thì ghi ngoại lệ kèm lý do, báo TL.

## Hợp đồng

- Bộ thử của bộ kiểm **cài sẵn vi phạm** cho từng luật và đòi đỏ; thêm một ca «tệp sạch thì xanh».
- Bộ kiểm chạy dưới 10 giây, không cần cài thêm gói, chạy trong job «Hợp đồng dữ liệu và giao tiếp» sẵn có.
- Hàng 9: #1557 ([P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md)) đang sửa cùng tệp: để hàng này sau cùng, #1557 chưa gộp thì bỏ lại, ghi ở Bàn giao.
- Hàng 6: ca lõi của luật là gửi lại sau khi mất phản hồi, không ghi trùng và không kẹt ở mã cũ.
- [P-E30](P-E30-noi-gop-ho-so-wiki.md) sẽ dùng lớp chung ở hàng 6. Các PR đang mở chạm `bridge/`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02; Linux và Windows.
- **Ngoài miền:** gỡ các chỗ import chéo đang có (22 ở `92605352`), trừ hàng 9; phân tích SQL ghép chuỗi lúc chạy.

## Tiến độ

- [x] Bộ thử cài sẵn vi phạm, đỏ trên bộ kiểm cũ
- [x] Hàng 1 đến 5 (phần còn lại của hàng 4, 5b sang P-C48)
- [x] Hàng 6 đến 9
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca; hàng 1, 2, 3, 6 đỏ trước khi sửa. (Ba chỗ của hàng 4 và phần Rust của hàng 5b sang P-C48 theo Quyết định TL.)
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1715 đã duyệt Đạt).
- [x] Bộ thử giao diện đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1715 đã duyệt Đạt.

## Không làm

Đổi hình hay hành vi của màn, trừ hàng 6.

## Bàn giao

- **Đã đọc** 6/6. Mục 2, 4 đổi sang tệp thay thế.
- **Đã xong**
  - Hàng 1 đến 4: bốn luật ở `tools/check_boundaries.py`, lỗi nêu `tệp:dòng`. Import chéo còn 16 cặp (tệp, thư mục) trong danh sách ngoại lệ. Mã Rust không có vi phạm hàng 2, 3.
  - Hàng 4: ba trong sáu chỗ đã dời xuống `text/`, `workspace/`; ba chỗ còn là ngoại lệ (P-C48). Hai chỗ mới trên `main` (`frame-reading.ts`, `open-layout.ts`) cũng vậy.
  - Hàng 5: `tools/check_commands.py`; ba lệnh «chưa làm». Hàng 5b mới bỏ khỏi hợp đồng (P-C48).
  - Hàng 6: một luật `mayBeWritten` ở `bridge/pending-op.ts`. `toolset/change.svelte.ts` để nguyên, dùng chung là đổi hành vi.
  - Hàng 7: `workspace/shelf-pages.ts`, sáu nơi dùng. Hàng 8: `shell/leave-guard.ts`.
  - Hàng 9 (#1557 đã gộp): `workspace/scene-writer.ts`. Sửa, xóa cảnh đã có hạn chờ từ P-F27; chỗ còn thiếu là Hoàn tác, nay quá hạn thì báo và gửi lại cùng `op_id`.
- **Kiểm** Hàng 1 đến 4 cài sẵn vi phạm: bộ kiểm cũ báo «Lỗi 0» cả năm lần, bộ kiểm mới đỏ. Hàng 6: hai ca đỏ trên luật cũ. Hàng 9: ca Hoàn tác đỏ trên mã cũ. Kết quả từng lệnh ở thân PR.
- **Vòng 1** Lấy `main`, gỡ ba tệp xung đột; bốn cặp import có sẵn trên `main` thành ngoại lệ tính năng, hai cặp thành ngoại lệ lớp dùng chung, gỡ cặp thừa của `use-targets.ts`; dùng `shownName` ở `text/scene-label.ts`. Bộ kiểm nêu số dòng và hiểu `/src/lib/…`; ca mới đỏ trên bộ kiểm trước khi sửa.
- **Lấy `main` sau #1840** (Quyết định TL 1/1 21:33) `Place`, `placeIndex`, `volumeOrderPlace` dời nguyên văn từ `structure/renumber.ts` xuống `workspace/chapter-place.ts`; `draft-moves.ts`, `MoveDialog.svelte`, `sample-commands.ts` đổi chỗ import. `renumber.test.js` nạp mô-đun qua Vite như các bộ thử khác, không đổi kỳ vọng. Ca quét lệnh đọc của P-G31 đòi khai `vault_folder_show` vì hàng 5 thêm lệnh vào hợp đồng: thêm một dòng ở `src-tauri/src/tests/module_hooks/story_archive/queries.rs`, chỉ bộ thử.
- **Ngoài phạm vi** `features/archive/vault-list.ts`, một trong sáu tệp của hàng 7. Theo Quyết định TL 1/1 13:38: một dòng Mục lục đọc của P-F99 (`LiveTimeline.svelte` 543–593) và một bước chạy `tools/test_check_boundaries.py` ở `kiem.yml`.
- **Tiêu hao** hai phiên; không đo được hạn mức.
- **Câu hỏi cho TL** Không còn. Quyết định TL 1/1 13:38:
  1. Ba chỗ import ngược của hàng 4 để nguyên ngoại lệ; P-C48 dời nốt.
  2. Hai hàm Rust của hàng 5b giữ nguyên; P-C48 nhận.
  3. `tl_arc_list`, `search_index_rebuild` giữ ở danh sách «chưa làm» như đang ghi.

**Đóng phiếu (TL, 2/1):** PR #1715 đã gộp vào `main` qua PR ghép #1963. Bộ kiểm ranh giới chặn thật: mô-đun nhập mô-đun khác hay ghi bảng của phần khác thì CI đỏ. Hai chỗ trái với main mới TL gỡ khi ghép.
