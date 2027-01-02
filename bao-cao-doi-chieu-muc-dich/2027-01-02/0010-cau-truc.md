# Đối chiếu mục đích · Truyện, Quyển, Chương, bản thảo: tạo, dời, gom, đánh số · 2027-01-02 00:10

- **Tạo lúc** 2027-01-02 00:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [31/12 22:12](../2026-12-31/2212-cau-truc.md).
- **Main** eda8587eefcb495a2e4be1d69d0134a346076a8d · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Viết Quyển 2 trước rồi viết Quyển 1 nay đúng thứ tự (MD-301 đã sửa). Chỗ nặng nhất nằm ở một chốt cũ nên ghi thành câu hỏi: «Gom vào Quyển…» với mọi lựa chọn đặt sẵn đưa Chương 1 đến 8 ra sau Chương 9 viết sau. 0 🔴, 1 🟠, 0 🟡, 1 câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu; thứ tự Chương đọc lại từ kho mẫu sau mỗi lượt. Bộ ca thử «Quyển trống» của lõi thật (`n2_library/tests/empty_volume.rs`, Linux) chạy lại: 6 ca đạt.

**Chưa kiểm:** app đóng gói trên Windows; kho lớn; hộp Gom trên lõi thật (chỗ đứng do màn tính ở `renumber.ts`, lõi chỉ ghi theo). P-G80 (#1834) và P-A99 (#1823) chưa gộp: chỉ đọc mô tả PR và phiếu, không chạy.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, không lập dàn ý (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người viết phi tuyến đã lập sẵn Quyển (HS `:96`).

| Đường đi | Số lần bấm | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Lập sẵn Quyển 1, 2; viết Quyển 2 trước, rồi «+ Chương cuối Quyển 1» | 1 | Không: «Đã tạo Chương 1. 1 chương sau đổi số.» |
| Dời một Chương của Quyển 2 vào Quyển 1 còn trống | 4 | Không: chọn sẵn «Theo thứ tự Quyển», ra Chương 1 |
| Viết 8 Chương không chia Quyển, lập Quyển 1, viết Chương 9 ở đó, rồi gom 8 Chương đầu vào Quyển 1 | 3 | Có: Chương 9 thành Chương 1 (Câu hỏi 1) |
| Quyển 1 có 24 Chương, viết thêm một Chương giữa Chương 12 và 13 | 10, kể cả quay lại trang Quyển | Có: không lệnh nào tên như vậy (MD-387) |
| Cũng việc đó, đi qua bản thảo | 7, kể cả quay lại trang Quyển | Có: phải biết trước lối này (MD-387) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «TH» là Tổng hợp quyết định đã chốt; «LD» là Lilikan-doc `nghien-cuu/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết phi tuyến cần viết Quyển nào trước cũng được mà các Quyển vẫn kể đúng thứ tự đã lập, để không phải sắp lại | LD `01:49`; HS `:96`; TH `:118` | **Đạt** | P-G74, thử lại trên màn |
| 2 | Tác giả viết theo mạch, khi đã có nhiều Chương, cần chia Quyển lúc nào cũng được mà mạch kể không xáo trộn, để không phải chia trước khi viết | TH `:274`; 16 `:123` | **Đạt một phần** | Gom vào Quyển mới, Quyển trống: đạt. Gom vào Quyển đã có Chương: Câu hỏi 1 |
| 3 | Tác giả đang tổ chức hay biên tập cần chèn một Chương vào giữa, để thêm cầu nối, tình tiết | HS `:138`, `:92` | **Đạt một phần** | MD-387 |
| 4 | Tác giả sửa bản thảo cần đổi chỗ Chương, nhóm Chương hay cả Quyển, xem trước số đổi và hoàn tác, để thử trật tự khác | LD `06:56`; HS `:139-140`, `:145`; 16 `:123` | **Đạt một phần** | Một Chương: đạt. Nhiều Chương, cả Quyển: **Chưa tới**, P-E91, P-G80 |
| 5 | Tác giả có Quyển ngoại truyện cần để nó trong Truyện mà không lẫn với các Quyển chính | TH `:117`, `:124` | **Chưa tới** | P-F13, P-G81 |
| 6 | Tác giả có hàng chục nháp cần đưa cả loạt vào Truyện và xếp theo ý mình | HS `:264` (Ca B) | **Chưa tới** ở màn | P-F08, chờ P-T25, P-G44 |
| 7 | Tác giả sửa bản thảo cần chia Chương, chuyển cảnh sang Chương khác mà cảnh và liên kết đi theo | HS `:141-142` | **Chưa tới** | P-A99 (#1823), P-F84, P-G45 |

## Phát hiện

### MD-387 · 🟠 · Chưa có lệnh viết thêm một Chương vào giữa: phải tạo ở cuối Quyển rồi dời về

- **Tài liệu muốn:** «Chèn một chương · Bổ sung cầu nối, giải thích, tình tiết · Thường trong giai đoạn tổ chức/biên tập» (HS `:138`). Người lập dàn ý cuốn chiếu «Thêm/chuyển các chương tương lai thường xuyên» (HS `:92`).
- **Hiện đang:**
  - ⋯ của Chương ở trang Quyển chỉ có Mở, Dời…, Lên, Xuống, Lưu trữ (`app/src/lib/features/structure/ChapterRows.svelte:133-165`). Nút «Chương mới» luôn đặt ở cuối Quyển. ⋯ trong Soạn thảo cũng không có lệnh này.
  - Đi thử với Quyển 1 có 24 Chương, Quyển 2 có 16, muốn thêm một Chương sau Chương 12: «Chương mới» ra Chương 25 và đẩy số 16 Chương của Quyển 2; quay lại trang Quyển, ⋯, «Dời…». Hộp chọn sẵn Quyển 2, nên phải mở ô Quyển để chọn lại Quyển 1, mở ô Vị trí, tìm Chương 12, «Tiếp», «Dời Chương». Tất cả 10 lần bấm, và số Chương đổi hai lượt.
  - Lối ngắn hơn là viết thành bản thảo của Quyển rồi «Tạo Chương từ bản thảo…», chọn «Sau Chương 12»: 7 lần bấm. Không chỗ nào chỉ tới lối này, và nó không có «Đầu Quyển 1» nên không thêm được trước Chương 1.
  - Các phiếu đang chờ chưa nhận việc này: P-E85 ca 2 (`:33`) chỉ cho «Chương mới» ở cuối bài khi đó là Chương cuối; P-E82 ca 14 (`:60`) thêm vào ⋯ «Mở ở khung Phụ» và «Đổi tên…»; P-A99 ca 7 từ chối điểm chia ở cuối bài.
- **Tác giả gặp gì:** biên tập xong Quyển 1, thấy thiếu một cảnh nối giữa Chương 12 và 13. Bấm «Chương mới», viết luôn 2.000 tiếng cho kịp mạch, rồi quên dời. Chương cầu nối nằm ở Chương 25, sau đoạn kết của Quyển 1, và tệp xuất cũng theo thứ tự đó. Người nhớ dời thì mất thêm chín lần bấm cho mỗi Chương chèn.
- **Đề xuất nhỏ nhất:** ⋯ của Chương ở trang Truyện, trang Quyển có «Chương mới sau Chương này»: tạo ngay sau Chương đó, cùng Quyển, mở trang viết, báo «Đã tạo Chương 13. 28 chương sau đổi số» như câu đã có. `lib_chapter_create` nhận thêm một trường không bắt buộc là Chương đứng trước, để tạo và đặt chỗ trong một lượt ghi; khi có trường này thì không mở lại Chương trống ở cuối Quyển.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ S; một ca ở P-E82 (menu ⋯ dùng chung hai trang). P-E85 ca 2 nên có cùng lệnh ở hàng cuối bài. A21 mục 1 chưa vẽ.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Gom Chương ngoài Quyển vào một Quyển đã có Chương thì có giữ thứ tự kể không?** Chốt 23/12 14:01 (P-B79 `:51`) là luôn xếp sau Chương cuối của Quyển; ví dụ khi đó chỉ xét Chương đứng **sau** Quyển (32, 33 vào Quyển 1). Với Chương đứng **trước** thì mạch kể bị đảo:
   - **Đi thử:** viết 8 Chương chưa chia Quyển, bấm «Quyển mới», viết Chương 9 ở Quyển 1, rồi «Gom vào Quyển…». Hộp đã đánh dấu sẵn cả 8 Chương và chọn sẵn Quyển 1. Bấm «Tiếp», «Gom 8 Chương»: Chương 9 thành Chương 1, tám Chương đầu thành 2 đến 9.
   - Bước xem trước có ghi «Cuối Quyển 1», «Chương 1 → 2»…, nhưng việc Chương 9 lên đầu Truyện chỉ nằm trong dòng gập «1 Chương khác đổi số».
   - Quyển chọn sẵn là Quyển cuối danh sách (`GatherDialog.svelte:52`). Truyện có Chương 1 đến 3 ngoài Quyển, rồi Quyển 1, Quyển 2: bấm theo lựa chọn sẵn thì ba Chương mở đầu ra cuối Truyện, thành 7 đến 9.
   - Hộp không có ô Vị trí. Muốn đúng thì bấm Hoàn tác khi thông báo còn hiện, hoặc dời từng Chương.
   - Cùng hộp, gom vào Quyển mới hay Quyển trống lại giữ nguyên chỗ kể, nên tác giả dễ tin lần nào cũng vậy. TH `:274` nói Thêm Quyển giữ vị trí Chương đang có, còn Gom thì xem trước ảnh hưởng.
   - **Đề xuất:** Gom không đảo thứ tự giữa Chương được gom và Chương của Quyển. Chương đứng trước Chương đầu của Quyển thì vào đầu Quyển, đứng sau Chương cuối thì vào cuối, đứng xen giữa thì giữ chỗ. Ca 32, 33 của P-B79 vẫn ra như cũ. Chọn sẵn Quyển đứng gần nhất theo thứ tự kể. Chỉ sửa màn (`renumber.ts`, `GatherDialog.svelte`) và bộ thử; nên có trước bản beta.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-16, MD-17 | Đã sửa từ các lượt trước (P-A96, P-F06) |
| MD-301 | **Đã sửa** (P-G74, #1805, gộp qua #1840): đi thử tạo Chương và dời vào Quyển trống đều đúng chỗ |
| MD-302 | Còn. Chủ dự án chốt có, 1/1 07:20. Lõi P-G80 đang chờ duyệt (#1834), màn ở P-E91 |
| MD-303 | Còn. Ca 6b đã vào P-F13 (sẵn sàng, chưa ai nhận); cả Quyển là P-G81, sau beta |
| MD-18, MD-19 | Còn trên màn: P-F08, chờ P-T25, P-G44 |
| MD-20 | Menu đổi chỗ Quyển chưa có: P-E91, chờ P-G80, P-E82, P-T25 |
| MD-21 | Còn: P-F13 |
| MD-22 | Còn. Dời nhiều Chương: P-E91. Chia Chương: P-A99 đang chờ duyệt (#1823), màn P-F84 |
| MD-192 | Còn. Đi thử lại: «Chương mới» ở trang Truyện vẫn ra ngoài Quyển, không báo. P-F74 Phần 2 sẵn sàng, chưa ai nhận |
| MD-193 | Còn. Câu ở hộp Dời: P-F74 Phần 2; lệnh sao chép: P-G44, sẵn sàng |
| MD-194 | Còn: P-A99, rồi P-G45 |
