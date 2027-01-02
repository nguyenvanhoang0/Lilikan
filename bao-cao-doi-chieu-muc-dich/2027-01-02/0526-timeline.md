# Đối chiếu mục đích · Cảnh, Arc, thứ tự kể và thứ tự xảy ra · 2027-01-02 05:26

- **Tạo lúc** 2027-01-02 05:26 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; ba lượt trước là [30/12 1:15](../2026-12-30/0115-timeline.md), [31/12 2:19](../2026-12-31/0219-timeline.md) và [01/01 3:13](../2027-01-01/0313-timeline.md).
- **Main** 72275fc2ea4ec7f399e18f3da57e4fb2774f97bf · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Dàn ý lập ở «+ Timeline» khi kho chưa có Truyện thì nằm ở Timeline độc lập, và không có lối nào đưa nó vào Truyện. 0 🔴, 2 🟠, 0 🟡, một câu hỏi mới và hai câu nhắc lại.

**Cách kiểm.** App chạy trên Chromium 1440x900 với cầu mẫu, từ kho trống. Một ca thử tạm trên lõi thật (Linux), không đưa lên nhánh nào: chia đôi một Chương có một cảnh rồi đọc lại hai nửa. Bộ thử có sẵn: `outline`, `timeline-written-scenes`, `timeline-details`, `live-structure` đạt 117 trên 117; `m04_tl` của lõi đạt 411, bỏ qua 3.

**Chưa kiểm:** giao diện trên kho thật, Windows, chỉ bàn phím, cửa sổ 1100x900. Chưa xem được trên màn: chia Chương (P-F84 `san_sang`), trục thế giới (P-E40 `cho`), màn Sự kiện (P-T24 chưa vẽ), Phần 2 của P-F82 (`san_sang`).

**Hai kiểu tác giả đã thử.** Người dựng thế giới hoặc lập dàn ý trước, chưa có Truyện (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:94`, `:89`, viết tắt «HS»), và người viết theo mạch rồi mới chia, sắp lại (HS `:90`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Kho trống, «+ Timeline», gõ tên, Enter | Mở ngay Timeline, 1 lần bấm và 1 Enter | Không. Hộp chọn sẵn «Độc lập» |
| Thêm năm cảnh có tóm tắt, rồi «+ Tạo Truyện», mở Timeline của Truyện | Timeline trống; năm cảnh ở lại Timeline độc lập | Có: tìm ở bốn nơi (⋯ của cảnh, ⋯ của Timeline, danh sách ở Thư viện, hộp «Timeline mới»), không thấy lối chuyển (MD-401) |
| Ba Quyển có cảnh dự kiến, viết Quyển 3 trước, rồi Quyển 1 | Timeline giữ 1, 2, 3 ở cả hai lượt | Không. MD-323 đã sửa |
| Chia một Chương giữa một cảnh (lõi) | Cảnh còn một ID, hai phần; Chương sau đọc ra không có cảnh | Chưa thấy trên màn (MD-402) |

## Mong muốn và hiện trạng

Nguồn đọc lại trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09», «16» ở `docs/hien-hanh/`; «TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`; «P07» là `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md` mục 3.3.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả bắt đầu bằng dàn ý hay thế giới, khi chưa có Chương, cần nối phần đó vào truyện về sau để không nhập lại | HS `:30`, `:209`, `:262`; LD `01:48` | Trong Truyện: **đạt**. Ngoài Truyện: **thiếu** | MD-401 |
| 2 | Người lập dàn ý cần xếp lại một chuỗi cảnh dài để có khung trước khi viết | TH `:134`; HS `:89`, `:164` | **Chưa tới** | P-F82 Phần 2 |
| 3 | Tác giả đang viết cần gắn phần vừa viết vào dàn ý để dùng tiếp phần còn lại | TH `:135`, `:136` | **Thiếu** lối bấm | MD-58, câu 2 |
| 4 | Người viết không theo thứ tự cần xem cả Truyện theo thứ tự kể | LD `01:49`; 09 `:841` | **Đạt** | P-G74, đã thử lại |
| 5 | Tác giả sửa nhịp, chia Chương cần cảnh vắt qua hai Chương vẫn là một cảnh, thấy được ở cả hai | HS `:162`, `:276`; P07 `:234`; 16 `:175` | Lõi giữ đúng dữ liệu; chỗ đọc **sai** ở Chương sau | MD-402 |
| 6 | Tác giả cần gắn Arc theo Chương hoặc cảnh, chồng lấn được | 09 `:831`, `:847` | **Đạt**; chia Chương thì cả hai nửa còn trong Arc | P-F27, P-A99 |
| 7 | Tác giả kể phi tuyến cần tách thứ tự kể với thứ tự xảy ra | HS `:96`; 09 `:875` | **Chưa tới** | P-E40, P-T24; MD-62, câu 3 |

## Phát hiện

### MD-401 · 🟠 · Dàn ý lập ở Timeline độc lập không đưa vào Truyện được

- **Tài liệu muốn:** «Wiki/Timeline độc lập với chương, có thể liên kết sau» (HS `:30`). Câu hỏi đầu tiên của app có lựa chọn «lập Timeline» (HS `:209`). Ca A: «Sau này tạo Chapter và gắn Event mà không nhập lại sự kiện» (HS `:262`).
- **Hiện đang:** đã đi thử từ kho trống.
  - Tab Timeline mời «Xếp cảnh theo thứ tự kể, hoặc ghi lịch sử của thế giới» (`scene-forms/vi.json:52`). Chưa có Truyện thì hộp chọn sẵn «Độc lập» (`NewTimelineDialog.svelte:65`, theo P-E70 hàng 8). Hộp không nói là về sau không chuyển được.
  - ⋯ của cảnh ở đó chỉ có Sửa, Lên, Xuống, Thuộc Arc, Xóa (`TimelineTab.svelte:435`). ⋯ của Timeline chỉ có «Arc…». Danh sách ở Thư viện chỉ có «Mở Timeline».
  - Tạo Truyện xong, Timeline của Truyện trống. Hộp «Timeline mới» cho Truyện đó ghi «Bắt đầu trống theo thứ tự kể».
  - P-G68 `:75` để «chép Timeline sang Truyện» ngoài miền. Không phiếu hay hàng nào ở Kế hoạch đợt 5 và 6 nhận phần này. Ba loại mục còn lại của Thư viện đều đã có lối hoặc phiếu: bản thảo (P-A52), hồ sơ (P-F16), ý tưởng (P-F12).
- **Tác giả gặp gì:** người mới cài app, quen lập dàn ý, bấm «+ Timeline», ghi 30 cảnh kèm tóm tắt trong một buổi tối. Hôm sau tạo Truyện để viết: cột Timeline cạnh bản văn trống. Cách duy nhất là mở từng cảnh, chép tên và tóm tắt sang, 30 lần. Lối vào càng trơn (P-F88 hàng 22 vừa bớt một bước) thì càng nhiều người mới đi vào đây.
- **Đề xuất nhỏ nhất:** hai bước.
  1. Trước bản beta, chỉ sửa chữ và một nút: kho chưa có Truyện thì hộp «Timeline mới» có dòng «Lập dàn ý cho một Truyện? Tạo Truyện trước», kèm nút tạo Truyện rồi mở Timeline của nó.
  2. «Đưa vào Truyện…» ở ⋯ của Timeline độc lập: chép các cảnh vào «Chưa phân bổ» của Truyện đã chọn, giữ thứ tự, tóm tắt, loại và Arc, có Hoàn tác. Bản gốc ở lại. Chép thì không phải đổi ngữ cảnh của cảnh cũ.
- **Phiếu hoặc bảng phải đổi:** bước 1 vào P-G68 (`san_sang`, đang sửa `scene-forms/`). Bước 2 là một phiếu mới sau P-G68, có phần lõi. A25 mục 3 thêm một lệnh; nguyên tắc «Độc lập là độc lập» (A25 `:240`) vẫn đúng, vì Timeline độc lập không lấy gì của Truyện.
- **Ai quyết:** bước 1 TL; bước 2 chủ dự án, câu 1.

### MD-402 · 🟠 · Chia Chương giữa một cảnh thì Chương sau hiện như chưa có cảnh

- **Tài liệu muốn:** «Cảnh qua hai Chương giữ một Scene ID với các phần/neo riêng» (P07 `:234`), «Cảnh qua nhiều chương dùng chung ID» (16 `:175`). Cấp Chương hiện «Thứ tự cảnh» của Chương đó (09 `:844`).
- **Hiện đang:** P-A99 (gộp 2/1) chia đúng: cảnh giữ ID, có hai phần ở hai Chương (ca 4). Nhưng chỗ đọc chỉ nhìn **phần đầu** của cảnh: `reader.rs:331` và `chapter_scenes.rs:51`. Thử ở lõi, chia một Chương có một cảnh «Bếp»: nửa đầu đọc ra «Bếp», nửa sau đọc ra danh sách rỗng, và là một đơn vị kể kiểu «Chương chưa chia cảnh».
- **Sẽ thấy trên màn** (suy từ mã, chưa chạy được vì P-F84 chưa làm):
  - Cột Timeline cạnh Chương mới ghi «Chưa gắn cảnh · đoạn 1–6» kèm nút «Tạo cảnh từ các đoạn này».
  - Timeline không có dòng cảnh nào dưới Chương mới.
  - P-F80 sẽ mời «Gắn thời gian…» cho Chương mới và tạo một cảnh ôm cả Chương, chồng lên cảnh cũ.
- **Tác giả gặp gì:** viết theo mạch, Chương 14 dài 9.000 tiếng là một cảnh, chia đôi để đăng. App báo nửa sau chưa gắn cảnh. Tác giả bấm nút được mời, và từ đó một cảnh thành hai mục trong dàn ý, mỗi mục phải gắn Arc và ghi giờ riêng. Không câu nào cho biết cảnh cũ vẫn kéo sang đây. P-G45 (chuyển đoạn) ca 3 sẽ gặp đúng chỗ này.
- **Đề xuất nhỏ nhất:** hai lệnh đọc `tl_chapter_scenes_get` và `tl_narrative_list` trả thêm phần cảnh kéo sang từ Chương trước. Màn hiện một dòng «Bếp · tiếp từ Chương 14», không đánh số mới, không tính là một cảnh nữa; các đoạn đó không còn là «Chưa gắn cảnh». Thứ tự kể và số cảnh giữ như nay. P-F80 ca 3 coi Chương này là đã có cảnh.
- **Phiếu hoặc bảng phải đổi:** một phiếu nhỏ cỡ S, lõi và màn, gộp trước hoặc cùng P-F84, vì P-F84 ghi «Không Rust». P-F80 ca 3 thêm một dòng.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Có lối đưa một Timeline độc lập vào Truyện không, và lúc nào?** Nay dàn ý hay biên niên lập trước khi có Truyện phải gõ lại. Ví dụ: 30 cảnh ở «Mùa nước nổi», hôm sau tạo Truyện cùng tên. **Đề xuất:** có, chép sang «Chưa phân bổ» của Truyện, bản gốc ở lại; làm sau bản beta và trước bản bán đầu. Trong bản beta, hộp «Timeline mới» chỉ cần mời tạo Truyện trước.
2. **Nhắc lại câu 24 ở Kế hoạch đợt 5 và 6, lần thứ ba:** gắn đoạn vừa viết vào một cảnh dự kiến có sẵn, để ở mức Cơ bản (MD-58). **Đề xuất:** có.
3. **Nhắc lại câu 25, lần thứ ba:** ghi «cảnh này xảy ra trước cảnh kia» mà không cần ngày giờ (MD-62). **Đề xuất:** có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-56, 57, 59, 60, 61, 63, 64, 219, 221, 222 | **Đã sửa** từ các lượt trước |
| MD-58, 62 | **Còn**, câu 2 và 3 |
| MD-65 | **Còn**, Kế hoạch đợt 6 |
| MD-220 | **Còn**: P-F67 (`san_sang`) |
| MD-223 | **Còn**: P-F74 (`san_sang`) |
| MD-322 | **Còn**: P-F82 Phần 2 (`san_sang`), đủ bốn chỗ đã nêu |
| MD-323 | **Đã sửa** (P-G74, #1805): thử lại, Quyển 1, 2, 3 giữ thứ tự khi viết Quyển 3 trước |
| MD-324 | **Còn**: P-F82 ca 4b (`san_sang`) |
| Câu 01/01 0313 | **Đã chốt** có, sau beta: P-K27 (`cho`) |

Đã có nơi nhận nên không ghi lại: dời, xóa, đổi tên ở Timeline độc lập (P-G68); tên gọi của mục ở đó (P-T24); ý để dành cho cảnh chưa viết (P-K39); mở nhầm bản chính từ Timeline (P-F99); nhãn nút kẹt khi rời màn, `state_unsafe_mutation` (HD-528 ở P-F54).

**Một chỗ của cầu mẫu, không phải lỗi app:** Quyển chưa đặt tên mà đã có cảnh dự kiến thì cầu mẫu vẫn coi là Quyển trống, nên «Quyển mới» không tạo thêm (`sample-commands.ts:1025`). Lõi xét đúng (`empty_items.rs:79`).
