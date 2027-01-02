# P-F89 · Viết ở khung phụ rồi đưa bản thảo vào Truyện: gõ tiếp được, không mất chữ

- **Tạo lúc** 2026-12-31 14:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 13:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1348.md), mục 1 và 3. Lỗi có từ #1608 (P-F63): ⋯ nay làm trên bài đang viết, còn `App.svelte` vẫn coi «đang viết» là bài ở địa chỉ. TL sửa 31/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1530.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** miễn (chủ dự án 31/12 22:03) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)
- **Gấp** (1/1): đưa bản thảo vào Truyện lúc đang viết thì mất chữ; phải xong trước beta.

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F89`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 880–1010 | 880–1010 | 690 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 1480–1530 | 1480–1530 | 218 |

## Mục tiêu

Khung Chính là Chương 12, khung phụ là bản thảo «Ý mở đầu» ở Thư viện, đang gõ dở. Chọn ⋯ › «Đưa vào Truyện…»: bản thảo vào Truyện, khung phụ vẫn mở đúng bài, con trỏ còn đó, gõ tiếp được ngay. Nay khung phụ đứng ở «đang tải»; nếu lúc đó còn chữ chưa lưu được thì phần chữ ấy mất.

## Bất biến

1. Không lượt dời nào chạy khi phiên viết của đúng bài đó chưa khép và chữ chưa lưu xong; lưu lỗi thì không dời, chữ còn nguyên.
2. «Bài đang viết» chỉ có một nơi trả lời, cả `App.svelte` lẫn Soạn thảo đọc ở đó.
3. Khung Chính, địa chỉ, điểm Viết tiếp không đổi khi thao tác ở khung phụ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu; chữ gõ trước và sau lượt dời đều trong kho |
| 1b | Tự lưu đang lỗi khi bấm | không dời; báo đúng lý do; chữ còn, «Thử lại» chạy được |
| 2 | «Tạo Chương từ bản thảo…» ở khung phụ, bản thảo của Thư viện | dời vào Truyện rồi **vẫn hỏi** tạo Chương |
| 3 | Mọi lệnh **đang có** trong ⋯ làm trên bài: sao chép, xuất, đưa vào Truyện, tạo Chương, ghi ý | chạy trên đúng bài ở khung đang ghi; mỗi lệnh một ca ở khung phụ |
| 5 | Bài ở khung phụ cũng mở ở một tab khác | cả hai nơi hiện đúng ngữ cảnh mới |
| 6 | Đóng khung phụ ngay sau khi bấm dời | lượt dời xong, không báo lỗi |
| 7 | Mở một Chương 20.000 tiếng | không còn lượt dựng Markdown lúc mở bài: hai mã Truyện, Chương lấy từ `places`, cờ Lưu trữ và **vai của Doc** từ `lib_doc_place_get`; Xuất chỉ bật khi là Doc chính (đứng ở bản dịch thì mờ, như P-G52 ca 10); Markdown chỉ dựng khi bấm Sao chép. Ghi số đo |

## Phạm vi sửa

`app/src/app/` (`App.svelte`, `StudioPage.svelte`, và tệp `.svelte.ts` mới cho phần dời bản thảo), `app/src/lib/features/library/draft-moves.ts`, `app/src/lib/bridge/`, `app/tests/`; `crates/lilikan-core/src/foundation/n2_library/`, `src-tauri/src/library.rs` và dòng `lib_doc_place_get` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm cờ Lưu trữ và vai của Doc, phiếu cho phép); tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Ca 1, 1b làm trước.
- Phần dời bản thảo tách khỏi `App.svelte` sang tệp riêng có bộ thử; không viết lại phần khác của hai tệp lớn.
- [P-F77](P-F77-don-sau-dot-1500.md) hàng 8l cũng thêm trường vào `lib_doc_place_get`; [P-F05](P-F05-menu-tai-lieu-du-lenh.md), [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md) cũng sửa ⋯: bên gộp sau lấy `main`.
- [P-G52](P-G52-xuat-dung-ban-dang-hien.md) đổi đường Xuất: ca 7 không đổi lệnh ở lõi.
- Hoàn tác lượt dời là việc của [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md): phần dời tách ra ở đây phải gọi lại được từ đó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hai và ba khung; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** kéo thả bản thảo giữa hai khung.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 1b, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1916 đã duyệt Đạt.

## Không làm

Đổi hình của ⋯.

## Bàn giao

- **Đã đọc** 2/2; ngoài mục lục: `DocPane.svelte`, `edit-handover.ts`, `writing-session.ts`, `DraftMoveDialog.svelte`, `update.rs`.
- **Kết quả:** «bài đang viết» hỏi ở một hàm, `editedDoc` (`writing-place.svelte.ts`). Lượt dời đi qua `holdDoc` của Soạn thảo: chờ lượt chuyển quyền hay ghi phiên bản đang chạy, khép phiên của đúng bài, chặn phiên mới tới khi dời xong, rồi mở lại đúng khung, đúng phiên bản, đúng con trỏ. Khung Chính, địa chỉ không đổi khi dời ở khung phụ.
- **Điểm nối:** `DraftMoves` (`app/src/app/draft-move.svelte.ts`). P-F08 dùng `relocation(doc)` cho lượt hoàn tác, như `DraftMoveDialog`.
- **Lỗi kề bên đã sửa:** đang viết v2 mà bản chính là v1 thì dời xong khung mở v1, chữ gõ tiếp vào nhầm bản. Có ở cả khung Chính trước phiếu này.
- **Ca 7:** mở bài không còn dựng Markdown; «Thử lại» ở lỗi chép Markdown nay chép lại. Đo trên lõi, bản gỡ lỗi, Chương 20.000 tiếng, trung vị 50 lượt: lượt Markdown đã bỏ tốn 23,2 ms và 115.616 byte mỗi lần mở; `lib_doc_place_get` vốn đã đọc lúc mở, 5,7 ms và 185 byte.
- **Ca 5:** hai khung không giữ cùng một bài được (`planFrame` đưa tới khung đang mở), nên ca này thử khung mốc và khung So sánh ở tab khác.
- **Bộ thử cũ đã đổi:** `chapter-export.spec.js` chờ lượt đọc chỗ của bài.
- **Sửa sau vòng 1 (C1):** lượt dời mất phản hồi làm khung mất quyền sửa, «Thử lại» xong bài đứng ở chỉ đọc. Nay `relocation` giữ khung và chỗ đang viết (`WritingSeat`) qua mọi lần thử, `holdDoc` trả quyền về đúng đó. Ca: `draft-move-side.spec.js` (mất phản hồi một lần, hai lần, đang viết v2 với con trỏ giữa câu), `draft-move.spec.js` B60-7 ở khung Chính, `draft-move.test.js`; cả năm đỏ khi tắt phần giữ này. Thêm ca lõi từ chối dời ở khung phụ. Đã lấy `main`, ghép với P-F46 ở `DocPane.svelte`.
- **Chưa kiểm:** Windows, WebView2, Telex và VNI thật.
- **Câu hỏi cho TL:**
  1. `lib_doc_place_get` từ chối Chương, Quyển, Doc ở Lưu trữ (`notfound.archived`), và lõi cũng không mở bài đó ở Soạn thảo, nên cờ `archived` vừa thêm luôn vắng. Giữ cờ, hay bỏ và luôn xuất với `include_archived: false`? Chốt rồi thì sửa bộ lệnh mẫu và B51-6, B51-12 theo lõi.
  2. Dòng Xuất mờ ở bản dịch chưa có chú giải «Chưa xuất được bản dịch», vì `vi.json` ngoài Phạm vi; để P-G52 ca 10 thêm?
- **Tiêu hao:** 2 phiên.

**Đóng phiếu (TL, 2/1):** PR #1916 đã gộp vào `main` qua PR ghép #1974. Đang viết ở khung phụ thì dời, xuất, lưu đúng bài. TL trả lời: cờ `archived` bỏ ở P-C53 hàng 7; câu còn lại ở P-G52 ca 10; câu báo sai sau khi Hủy ở P-C53 hàng 6.
