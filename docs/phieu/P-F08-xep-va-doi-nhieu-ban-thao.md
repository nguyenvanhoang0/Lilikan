# P-F08 · Chọn nhiều bản thảo để đưa vào Truyện một lượt, và xếp bản thảo theo thứ tự của mình

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, trang Truyện, trang Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-18, MD-19: 35 nháp nay mất khoảng 280 lần bấm. TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). TL sửa 31/12 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2230.md). TL sửa 31/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1530.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 19:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1917-bat-dau-viet.md), MD-294. Từ lượt duyệt [#1752](https://github.com/nguyenvanhoang0/Lilikan/pull/1752) (P-G75). TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md).

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md), [P-T25](P-T25-danh-sach-va-trang-doc.md) ([P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md) đã gộp #1353) ([P-F73](P-F73-khung-danh-sach-va-trang-doc.md) đã gộp #1534) ([P-G75](P-G75-nhap-co-y-tuong-vao-truyen-duoc.md) đã gộp #1752); **Mở khóa** —
- **Tạm giữ** (chủ dự án 29/12 21:23): chờ [P-T25](P-T25-danh-sach-va-trang-doc.md) áp kiểu danh sách mới. TL viết lại phần danh sách theo bảng mới rồi mới mở.

## Mục lục đọc

**3 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F08`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/DraftSection.svelte` | dòng 1–128 | 1–128 | 457 |
| 2 | `docs/phieu/P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md` | dòng 25–60 | 25–60 | 1.073 |
| 3 | `app/src/lib/features/structure/GatherDialog.svelte` | dòng 1–80 | 1–80 | 292 |

## Mục tiêu

Ở Thư viện, đánh dấu 35 nháp, bấm «Đưa vào Truyện…», chọn Quyển 1: xong một lượt, có Hoàn tác. Ở trang Quyển, xếp «Theo thứ tự của tôi» và kéo nháp lên xuống. Đưa nhầm Quyển thì ⋯ › «Dời…».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đang «Hiện thêm» tới 40 dòng, đưa một bản đi | danh sách giữ 39 dòng, focus ở dòng kế |
| 3 | Lượt sau | nơi nhận nhớ Truyện, Quyển vừa chọn trong phiên |
| 4 | Một bản đang mở để viết | không ghi gì, nêu tên bản đó, còn nguyên các dấu chọn |
| 5 | Xếp «Sửa gần nhất» | không kéo, không Lên, Xuống |
| 5b | ⋯ của bản thảo, «Sao chép…»; ⋯ của Chương, «Sao thành bản thảo…» | chọn Thư viện, Truyện hay Quyển; xong có Hoàn tác |
| 5c | Bản gốc có liên kết tên, cảnh | thông báo ghi «3 liên kết, 2 cảnh không đi theo»; đầu bản sao có dòng «Sao chép từ …», bấm thì mở bản gốc nếu còn |
| 5d | «Đã tạo Chương 6» từ bản thảo | thông báo có Hoàn tác, bản thảo về chỗ cũ; Ctrl+Z của [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) đi cùng đường |
| 5e | Đưa một bản thảo vào Truyện từ khung phụ ([P-F89](P-F89-dang-viet-o-khung-phu.md)), chưa gõ thêm, bấm Hoàn tác | khép phiên, bản thảo về Thư viện, khung mở lại đúng bài ở chỗ cũ, gõ được |
| 5f | Như 5e mà đã gõ thêm | «Bản thảo đã được sửa tiếp nên không hoàn tác được», chữ còn nguyên |
| 5h | Hoàn tác bị chặn vì một ý của Truyện **đang ở Lưu trữ** còn gắn vào bài | «Ý «Cái khăn đỏ» đang ở Lưu trữ. Lấy ý đó ra rồi hoàn tác.», kèm lối tới; nay câu bảo «Gỡ ý đó» mà không gỡ được. Đọc ý lỗi thì dùng câu chung |
| 5i | Lấy lại một lượt đã gỡ của ý thuộc Truyện khi bài đã về Thư viện | lõi trả `conflict.state`: sửa ở `m01_idea/`, phiếu cho phép kèm một ca |
| 5g | Đưa nháp chưa đặt tên vào Truyện: hộp, xem trước và thông báo đều ghi «Chưa đặt tên» | gọi bằng câu đầu như danh sách («Hạnh đốt lá thư cuối.»), dùng chung `draftStandIn`; cả hộp «Tạo Chương từ bản thảo…» |
| 6 | Kho chỉ đọc; chỉ dùng bàn phím | mờ kèm lý do; đủ lối |

## Phạm vi sửa

`app/src/lib/features/library/`, `app/src/app/StudioPage.svelte` (mục «Dời…» của bản thảo), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Rust: chỉ ca 5i, ở `crates/lilikan-core/src/modules/m01_idea/` và `n2_library/draft_moves.rs`.

## Hợp đồng

- Hộp chọn nơi nhận dùng lại hộp của P-B60; cách đánh dấu nhiều dòng dùng lại của hộp Gom Chương.
- Tab Bản thảo ở trang Quyển do [P-E91](P-E91-sap-lai-trang-quyen.md) dựng: phiếu nào gộp sau thì chuyển.
- Lõi của [P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md) có thể nêu một bản thảo hai lần trong `fields` cùng lý do `in_use`: màn gộp trùng; tiện thì sửa ở `draft_moves.rs` (bỏ cặp `Blocked::add` đã giữ), phiếu cho phép kèm một ca.
- Danh sách dựng trên khung của [P-F73](P-F73-khung-danh-sach-va-trang-doc.md); chọn nhiều dùng lại phần [P-E91](P-E91-sap-lai-trang-quyen.md) thêm vào khung. E91 chưa gộp thì phiếu này làm phần đó, bên gộp sau lấy `main`.
- Sao chép dùng lệnh của [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) và cùng hộp chọn nơi nhận. Nút Hoàn tác bị từ chối thì nói đúng lý do lõi trả.
- Nối `lib_drafts_move_undo` thì phải xử lý điều P-G72 để lại: sau khi phục hồi lấy gói Truyện mới hơn, bản thảo đã được Hoàn tác về Thư viện có thể vắng ở gói cả kho. Chưa có cách thì nút không hiện ở kho vừa phục hồi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** tạo nhiều Chương từ nhiều bản thảo.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh ở lõi.

## Bàn giao

Điền trước khi mở PR.
