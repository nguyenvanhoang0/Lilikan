# P-F49 · Hành trình viết: quay lại sau khi nghỉ, phiên ghi đủ bài, ghi chú lúc dừng, cột mốc ghim hiện ở Thư viện

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết, Thư viện, thẻ Viết tiếp.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-107, MD-109, MD-110, MD-111 phần ghi chú. TL gom vào một phiếu để chạy CI một lần. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 3, 10, 11, 12. TL sửa 30/12 theo [đối chiếu giao diện 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1710-hanh-trinh.md). TL sửa 31/12 theo [đối chiếu mục đích 8:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0813-muc-tieu-hanh-trinh.md). Hợp đồng đã đổi ở [#1474](https://github.com/nguyenvanhoang0/Lilikan/pull/1474) (P-G20). TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1730.md). TL sửa 31/12 theo mô phỏng [#1697](https://github.com/nguyenvanhoang0/Lilikan/pull/1697). TL sửa 1/1 theo [đối chiếu thiết kế 2:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/0211-hanh-trinh.md). Ca 9, 10: «thẻ Viết tiếp» nay là một dòng dưới tiêu đề Thư viện ([P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md)); ghi chú và cột mốc đã ghim đặt ngay dưới dòng đó. TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1697 đã duyệt 31/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-E34](P-E34-noi-san-luong.md) đã gộp #1295) ([P-G20](P-G20-phien-dang-viet-va-phien-gan-nhat.md) đã gộp #1474); **Mở khóa** [P-G21](P-G21-ghi-viec-da-lam-ngoai-soan-thao.md)

## Mục lục đọc

**7 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F49`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 80–301 | 80–301 | 664 |
| 2 | `app/src/lib/features/journey/SessionList.svelte` | dòng 1–195 | 1–195 | 484 |
| 3 | `app/src/lib/features/journey/journey.ts` | dòng 1–220 | 1–220 | 944 |
| 4 | `app/src/lib/features/journey/journal.ts` | dòng 1–148 | 1–148 | 508 |
| 5 | `app/src/lib/features/journey/vi.json` | dòng 1–134 | 1–134 | 989 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 300–311 | 300–311 | 270 |
| 7 | `app/src/app/LiveResumeCard.svelte` | dòng 50–112 | 50–112 | 269 |

## Mục tiêu

Bệnh ba tuần, mở lại Hành trình viết: «Kỳ này không có phiên. Lần viết gần nhất: 05/12.», bấm «Xem 29/11–05/12» thì thấy buổi cuối «Chương 12, Chương 5 · 118 phút» và ghi chú «mai cho Hạnh phát hiện lá thư». Nay app nói «Chưa có phiên được ghi», tưởng như mất cả nhật ký.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Ô Kỳ | lùi, tiến từng bảy ngày; ngày cuối của kỳ kế không vượt quá hôm nay, đang ở hôm nay thì nút tiến mờ; giữ kỳ khi đổi phạm vi, mục |
| 3 | Nhật ký thật sự trống | câu «Chưa có phiên được ghi.» như nay, chỉ ở ca này |
| 4 | Phiên sửa một lỗi ở Chương 5 rồi viết Chương 12 cả tối | «Chương 12, Chương 5», bài viết nhiều trước; quá ba thì «và 2 bài khác» |
| 5 | Lọc theo Quyển 2, nơi có Chương 12 | có phiên đó, phút là phút trong Quyển 2; dùng bộ lọc của lõi (P-G20), bỏ phép lọc theo nơi bắt đầu phiên ở `journey.ts` |
| 6 | Bấm tên bài | mở bản đang viết; bài ở Lưu trữ hay đã xóa thì nói rõ, không mở nhầm |
| 7 | Phiên đang mở | «Đang viết · từ 19:10» với số phút; đứng đầu |
| 8 | «Thêm ghi chú…» ở hàng phiên, kể cả phiên đang mở; sửa, xóa | ghi được bằng `jour_note_*`; xóa có Hoàn tác: thêm lại cùng nội dung, được phép đứng cuối; gửi lại một ghi chú; gửi lại lượt xóa gặp `notfound.object` thì coi là đã xóa |
| 8b | Xóa nhầm một ghi chú tháng trước rồi Hoàn tác | ghi chú giữ **giờ tạo cũ**; dòng ở thẻ Viết tiếp không đổi |
| 9 | Ghi chú mới nhất ở một phiên **có sửa bài của thẻ** | một dòng ở thẻ Viết tiếp, bấm thì tới phiên đó, «×» thì ẩn dòng; không bắt ghim; không có thì không có dòng |
| 9b | Đã bấm «×» ở dòng đó, xóa ghi chú rồi Hoàn tác | vẫn ẩn |
| 10 | Ghim cột mốc | ở Thư viện, dưới thẻ Viết tiếp có «Xong cảnh chậu mai · 01/12», bấm thì mở Cột mốc; nhiều ghim thì hiện cái đứng đầu; không ghim thì không có dòng |
| 11 | Tắt «Mục tiêu, phiên viết»; kho chỉ đọc | hai dòng ở Thư viện ẩn; nút ghi mờ kèm lý do |
| 12 | Ngày tắt ghi, bấm từ Sản lượng sang; danh sách Phiên của kỳ có ngày đó | «Ngày này chưa đo vì đã tắt ghi.»; danh sách có hàng «Chưa đo». Nay nói «không có phiên viết» (HD-225) |
| 13 | Đổi kỳ mà lượt đọc phiên lỗi; lần đọc đầu lỗi | đầu trang, tab, bộ lọc còn nguyên; câu lỗi và Thử lại nằm trong mục Phiên; Sản lượng, Cột mốc vẫn dùng được (HD-226) |
| 14 | Lưu, ẩn, ghim, đổi tên cột mốc bị lỗi | ô chỉ đóng khi ghi xong; lỗi báo dưới ô hay ở đúng hàng, có Thử lại và Bỏ (HD-227) |
| 15 | Phiên 0 phút; phạm vi «Tất cả» có hai Truyện | có dòng phụ nói vì sao 0 phút; có tên Truyện (HD-228) |
| 16 | Hoàn tác mục tiêu; Thử lại; đổi kỳ lỗi | focus về nút đã bấm, không về `body` (HD-231) |
| 17 | Phiên qua nửa đêm; Truyện tên 100 ký tự | «03/12 · 23:48–00:13 hôm sau» trên một dòng; ô Phạm vi có bề rộng tối đa, cắt bằng «…», có chú giải đủ tên (HD-233) |
| 18 | Quyển chưa đặt tên là một dòng trắng ở ô Phạm vi; Quyển có tên thì thiếu số (HD-416) | cùng cách gọi với trang Truyện: «Quyển 2 · chưa đặt tên», «Quyển 1 · Bến sớm» |
| 19 | Sang năm mới, «30/12/2026 · 19:10–19:40» gãy hai dòng; nút Kỳ ghi năm ở một đầu (HD-420) | hàng phiên không ghi năm; nút Kỳ ghi năm ở cả hai đầu khi hai đầu khác năm, không thì bỏ |

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/features/library/`, `app/src/lib/features/resume/` (hai dòng), `app/src/lib/bridge/`, `app/src/app/App.svelte`, `app/src/app/LiveResumeCard.svelte` (thẻ thật ở Thư viện), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; một câu ở `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`. Rust: một lệnh chỉ đọc ở `crates/lilikan-core/src/modules/m08_journey/`, `src-tauri/src/`, `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép) và tệp sinh. Không migration.

## Hợp đồng

- Đặc tả 09 (M8 §2) còn ghi «nếu tác giả đã ghim»: phiếu này sửa câu đó theo ca 9, phiếu cho phép.
- Không câu nào trách việc nghỉ; không đếm số ngày đã nghỉ.
- [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) đưa màn vào tab Soạn thảo, [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md) đổi đầu trang Thư viện: bên gộp sau lấy `main`.
- A26 chưa vẽ nút lùi, tiến và hai dòng ở Thư viện: ghi Chỗ lệch.
- Mở từ một nháp hay cột mốc «Cá nhân» khi không có Truyện nào: dùng lối ở ca 10 của [P-F61](P-F61-soan-thao-mo-khi-chua-co-chuong.md); chưa gộp thì bên gộp sau nối.
- `jour_session_list`: `nearest_before_day`, `nearest_after_day` chỉ có khi kỳ **không** có phiên; `docs` có thể có hai mục cùng `doc_id` khi bài đổi nơi giữa phiên, màn gộp theo `doc_id` lúc hiện tên.
- **Ca 9:** không lệnh nào trả được ghi chú theo bài. Thêm `jour_note_latest_get` { `doc_id` }, trả ghi chú mới nhất ở một phiên có sửa bài đó, kèm phiên và ngày; không có thì trống. «×» nhớ theo phiên và giờ tạo của ghi chú, trên máy này; `jour_note_add` nhận thêm giờ tạo, không bắt buộc, chỉ dùng cho Hoàn tác (phần Rust này phiếu cho phép); có ghi chú mới hơn thì dòng hiện lại.
- `jour_note_latest_get` trả { `session_id`, `note_no`, `body`, `local_day`, `created_utc_ms` } hoặc trống; mới nhất theo giờ tạo rồi số ghi chú. Hành trình viết tắt thì màn không gọi. Ca 4: giữ đúng thứ tự bài mà lõi trả.
- Ca 9, 10 mở Hành trình viết ở đúng tab và kỳ qua `params`. Cột mốc của Truyện nào thì mở Truyện đó; «Cá nhân» thì theo Truyện của thẻ Viết tiếp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** ghi việc ngoài Soạn thảo (P-G21); mở đúng bản của lúc đó; xem theo tháng.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4, 5, 10 đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sản lượng (P-E34).

## Bàn giao

- **Trạng thái:** đủ các ca của Bảng ca. Đã đọc 7/7. Ngoài mục lục: `session_notes.rs`, `sessions.rs` (chữ ký, thứ tự bài), `Journal.svelte`, `MilestoneList.svelte`, `sample-commands.ts` (nơi phải sửa), báo cáo mô phỏng #1697.
- **Đã làm:** mục Phiên tự đọc theo bộ lọc của lõi (`SessionList.svelte`), nên lỗi của nó không chạm mục khác; phép lọc theo nơi bắt đầu chỉ còn ở `sample-rules.ts` của màn mẫu. Lượt ghi cột mốc và ghi chú trả lỗi về đúng ô, đúng hàng. Lõi: `jour_note_latest_get`; `jour_note_add` nhận `created_utc_ms`. Hai dòng ở Thư viện: `app/src/app/journey-lines.ts`.
- **Điểm nối:** mở Hành trình viết ở đúng chỗ bằng `journeyParams()` (`journey-link.ts`). P-F61 nối `params: null` của `journey-lines.ts` khi kho chưa có Truyện.
- **Chạm #1714** ở `features/journey/`: bên gộp sau lấy `main`. `change(period)`, `visible`, `loading` của `Journal.svelte` không còn; đọc lại Phiên là đổi `request`.
- **Chỗ lệch bản sao (A26):** ô Kỳ là nút lùi, tiến thay hai đoạn; cột giờ từ 192 px và nở theo chữ, thay 120 px, để giờ qua đêm ở một dòng; «Thêm ghi chú…» và ghi chú ở hàng; hai dòng ở Thư viện. Hình vào [nợ hình](../phat-trien/no-hinh/P-F49.md).
- **Sửa vòng 1:** cột giờ nở theo chữ, cả danh sách chung một cột; ca 17 mới thử ba bề rộng chữ ở hai cỡ cửa sổ. Tên bài đọc lỗi được đọc lại khi đổi kỳ hay phạm vi. `jour_note_latest_get` khai vào ca quét lệnh đọc của `main`.
- **Sửa vòng 2:** chỉ đổi bộ thử. Ca cũ «500 sessions…» nhận cột giờ từ 192 px: với phông DejaVu Sans, bản cũ đỏ 2/2, bản mới 10/10. Ca chập chờn ở `journey-library-lines.spec.js`: trang cũ ghi bộ mẫu muộn, đè mất dữ liệu ca vừa đặt; nay đặt lúc trang mới nạp, 10/10. Đã lấy `main`, sinh lại `commands.ts`.
- **Sửa vòng 3:** lấy `main`, viết lại chỗ giao với P-F51. Tab hiện ra lại thì `SessionList.refresh()` đọc ngầm đúng kỳ, phạm vi đang xem: danh sách cũ đứng yên tới khi đọc xong, lượt đó hỏng thì giữ nguyên; sang ngày mới thì đọc lại theo kỳ mới. Lượt đọc Phiên, lượt ghi cột mốc có hạn chờ như ca 5g của P-F51. Dòng «Đang tắt ghi» và lối tới Cài đặt còn nguyên. Hoàn tác, Thử lại mục tiêu vẫn trả tiêu điểm. `journey-lines.ts` dời từ `features/resume/` sang `app/src/app/` vì luật RG-06 của `main` cấm màn import màn khác. Ba ca mới, mỗi ca đỏ khi bỏ đúng phần của nó.
- **Câu hỏi cho TL:**
  1. Ca 11 «kho chỉ đọc»: hiểu là nút ghi mờ, còn hai dòng ở Thư viện chỉ ẩn khi tắt công cụ. Đúng không?
  2. Ngày tắt ghi lấy từ `jour_output_get`, vì chỉ lệnh đó biết. Lệnh này lỗi thì phiên vẫn hiện, kèm một câu.
  3. Bài đã dời sang Truyện khác sau phiên: lõi chưa có lệnh tìm nơi mới, nên màn nói «đã dời sang Truyện khác hoặc đã xóa», không mở. Bài ở Lưu trữ thì nói riêng.
- **Tiêu hao:** một phiên; không đo được % hạn mức.
