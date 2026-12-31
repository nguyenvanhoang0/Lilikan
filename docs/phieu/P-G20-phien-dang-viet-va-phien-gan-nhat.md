# P-G20 · Hành trình viết đọc được phiên đang mở, phiên gần nhất và số tiếng từng bài (lõi)

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-107, MD-108, MD-109, phần lõi. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 3, 9. TL sửa 30/12 theo mô phỏng [#1391](https://github.com/nguyenvanhoang0/Lilikan/pull/1391). TL chốt 30/12 theo mô phỏng vòng 2 [#1403](https://github.com/nguyenvanhoang0/Lilikan/pull/1403).

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N7), Hợp đồng · **Mô phỏng** #1403 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F49](P-F49-hanh-trinh-viet-quay-lai-sau-khi-nghi.md)

## Mục lục đọc

**7 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G20`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/sessions.rs` | dòng 60–176 | 60–176 | 776 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 397–472 | 397–472 | 460 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 490–660 | 490–660 | 651 |
| 4 | `src-tauri/src/journal.rs` | dòng 40–120 | 40–120 | 392 |
| 5 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 18–70 | 18–70 | 200 |
| 6 | `src-tauri/src/journal/worker.rs` | dòng 90–165 | 90–165 | 434 |
| 7 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 120–168 | 120–168 | 181 |

## Mục tiêu

Buổi đầu dùng app, viết liền 100 phút rồi mở Hành trình viết: có hàng «Đang viết · từ 19:10 · 98 phút», Sản lượng ghi 992 tiếng, 98 phút, 1 phiên. Nay ra 992 tiếng, 0 phút, 0 phiên, vì mọi chỗ đọc chỉ lấy phiên đã khép.

## Bất biến

1. Đọc không khép phiên, không ghi gì, không làm chậm lượt gõ.
2. Phiên đang mở khép lại thì số chỉ đi tiếp: không đếm hai lần, không tụt. Ngoại lệ: app sập thì phút của phiên thành «Chưa có dữ liệu», như nay.
3. Mục tiêu viết giữ đúng số như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; rồi đóng app, mở lại | như Mục tiêu; một phiên đã khép, cùng số tiếng |
| 2 | Phiên đang mở có lô chưa ghi xuống kho | số trễ không quá `cua_so_sap_xep` cộng `nhip_quan_sat` (nay 35 giây); ghi con số đó ở mô tả lệnh, không đọc bộ nhớ của bộ ghi |
| 3 | Phiên đang mở qua nửa đêm | chia đúng hai ngày như phiên đã khép |
| 4 | Không có phiên nào trong kỳ, trước đó có | trả ngày của phiên gần nhất trước kỳ và sau kỳ, theo phạm vi đang chọn; nhật ký trống thì để trống |
| 5 | Phiên có 30 giây ở bài A, 98 phút ở bài B | trả số tiếng, phút **và phạm vi lúc viết** (Truyện hay bản thảo độc lập) của từng Doc; Quyển lấy theo nơi Chương **đang** đứng, vì nhật ký không giữ Quyển lúc viết; B đứng trước. Hết hạn giữ quãng chi tiết thì chỉ trả tiếng, phút để trống, xếp theo tiếng |
| 6 | Bộ lọc nhận đúng bốn phạm vi của `jour_output_get`: Tất cả, Truyện, Quyển, mọi bản thảo độc lập | mọi phiên **có sửa** bài trong phạm vi, không chỉ phiên bắt đầu ở đó |
| 6b | Phiên 5 phút ở Truyện A, 90 phút ở Truyện B; lọc theo A | hàng ghi 5 phút: phút **trong phạm vi đang chọn**, kèm tổng của cả phiên ở trường riêng. Lọc theo Quyển mà quãng chi tiết đã hết hạn thì phút để trống |
| 7 | App sập giữa phiên | như nay: khép ước tính ở lần mở sau |
| 8 | Nhật ký ba năm | dưới 100 ms ở bản phát hành. Lọc theo Quyển không có phiên nào trong kỳ (viết xong từ lâu, hay chưa viết bao giờ): dưới 400 ms, không thêm chỉ mục (Quyết định TL 31/12, #1474) |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` và bộ thử; `src-tauri/src/journey.rs` và bộ thử; mô tả `jour_session_list`, `jour_output_get` ở `lenh_nen_v0.toml` (phiếu cho phép); tệp sinh. Không migration, không lệnh mới; N6 chỉ khi thiếu cách đọc phiên đang mở, nêu ở kế hoạch. Thêm `app/src/lib/features/journey/` (chỉ như Hợp đồng). Thêm `app/src/lib/bridge/sample-commands.ts` (cầu mẫu của `jour_session_list`, vừa đủ cho kiểm kiểu và bộ thử xanh; #1296, #1364 cũng chạm).

## Hợp đồng

- Ghi ở thân PR: phiên đang mở đã nằm ở bảng nào, còn gì chỉ ở bộ nhớ của bộ ghi.
- Hàng của phiên đang mở có cờ riêng; màn không cho sửa, xóa.
- Tắt ghi hoạt động khi phiên đang mở là việc của [P-F51](P-F51-muc-tieu-theo-ky.md): phiên khép tại lúc tắt.
- **Hợp đồng `jour_session_list`** (phiếu cho phép đổi): giờ kết thúc có thể trống, cờ phiên đang mở, tổng phút của phiên, danh sách từng Doc, ngày của phiên gần nhất trước và sau kỳ; bộ lọc `standalone` là **mọi** bản thảo độc lập, thêm Quyển. Kê tên trường ở thân PR.
- Kiểu sinh lại làm gãy `app/src/lib/features/journey/` (`labels.ts` đọc giờ kết thúc bắt buộc): sửa ở đó vừa đủ cho kiểm kiểu và bộ thử xanh, phần hiện do P-F49 làm.
- Đọc gộp theo kỳ, không một câu SQL cho mỗi phiên; không thêm chỉ mục, đo ở bản phát hành. `jour_session_list` chạy ngoài luồng cửa sổ (Quyết định TL 31/12, #1474).
- Bài đổi nơi giữa phiên có hai mục ở `docs`, mỗi nơi lúc viết một mục; P-F49 gộp theo `doc_id` khi hiện tên (Quyết định TL 31/12, #1474).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05.
- **Ngoài miền:** số ở mục tiêu viết; phiên của hồ sơ Wiki.

## Tiến độ

- [x] Kế hoạch: bỏ theo lam-tu-dong.md §4 mục 5, bảng ca và bộ thử ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4, 5 đỏ trước khi sửa, ca 1 qua adapter thật.
- [x] Bộ thử của P-M95, P-C31, P-C32 đạt (đổi kỳ vọng ở hai ca nói về phiên đang mở).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1474 đã duyệt Đạt.

## Không làm

Màn (P-F49).

## Bàn giao

- **Đã đọc** 7/7 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, mô phỏng #1391, #1403.
- **Nguồn số** Phiên đang mở đã nằm bền ở `act_sessions` (giờ kết thúc trống), `act_spans`, `act_counts`, nên không sửa N6. Bộ nhớ chỉ giữ dấu trong cửa sổ 30 giây và hàng tổng, hàng này N6 ghi lúc khép, đúng bằng tổng các quãng.
- **Danh sách phiên** `list_sessions` dùng chung `OutputScope` với Sản lượng, bỏ `SessionFilter`, `JourSessionFilter`. Phút từng bài chỉ trả khi các quãng cộng lại đúng tổng phiên; mới dọn một ngày cũng để trống. Ghi chú phiên tách sang `session_notes.rs`, mã giữ nguyên.
- **Kho chỉ đọc** không có bộ ghi nên phiên chưa khép ở đó là phiên bị ngắt: ẩn như trước.
- **Bộ thử cũ đổi** `interrupted_session…`, `moving_straight_to_a_profile…`: phiên viết đang mở nay có phút và được đếm; phút ở hồ sơ Wiki vẫn chờ khép. `excludes_open…`, `review_filters…` đổi tên, đổi theo ca 1, 6.
- **Màn** Hàng đang mở chỉ hiện giờ bắt đầu cùng số phút; câu «Đang viết» do P-F49.
- **Phiên gần nhất** chỉ tìm khi kỳ không có phiên, đúng ca 4; kỳ có phiên thì hai ngày để trống. Nếu không, xem lại tuần cuối đang viết của một Quyển đã xong mất 236 ms.
- **Số đo** (SQLite tối ưu như bản phát hành, Linux, 1.095 phiên, 1,29 triệu dòng đếm, kỳ 7 ngày): kỳ có phiên dưới 6 ms; Quyển không có phiên trong kỳ khoảng 155 ms, máy người duyệt 289–333 ms. `cargo test` thường là bản gỡ lỗi nên không xét ngưỡng; sửa câu đọc này thì đo bằng `cargo test --release -p lilikan-core three_years_of_sessions -- --nocapture`.
- **Ca đỏ của vòng 1** `three_years_of_sessions…` (mã cũ 236 ms ở kỳ có phiên), `listing_sessions_does_not_run_on_the_window_thread` (mã cũ trả lời ngay trên luồng gửi).

**Câu hỏi cho TL** Không còn.

- **Tiêu hao** Hai phiên tự động, không đo được % hạn mức.

**Đóng phiếu (TL, 31/12):** PR #1474 đã gộp vào `main` qua PR ghép #1612. Ca chập chờn của P-G41 sang P-F77 hàng 8s.
