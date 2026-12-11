# P-B33 · Các ca đóng cửa sổ native của P-B16 không đỏ chập chờn trên Windows

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI của job Lõi Rust trên Windows)

## Mục lục đọc

**4 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B33`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/incident.rs` | dòng 297–347 | 297–347 | 143 |
| 2 | `src-tauri/src/tests/incident.rs` | dòng 490–819 | 490–819 | 1.075 |
| 3 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |
| 4 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bảng ca | 44–64 | 480 |

## Mục tiêu

Sau phiếu này, cả nhóm ca `b16_native_close_*` và `b16_a_last_minute_slot_*` (mọi ca đi qua `exercise_exit`, `incident.rs` dòng 332–415) đạt trên mọi lần chạy job Lõi Rust (windows-latest): 30 lần liền xanh trên CI.

**Căn cứ** (hai lần đỏ ngày 11/12, cả hai trên Windows, chỉ ở nhóm này):

| Lần | Ca đỏ | Chỗ đỏ |
|---|---|---|
| CI `main` `91893d9` | `b16_native_close_exits_at_the_shared_deadline_if_the_queue_stays_full` | `incident.rs:404`, `forced close did not enter the real recorder wait`: tệp `b16.recorder-taken` không chứa `true` |
| CI PR #139 `ef54f0c` (PR chỉ có tài liệu, nên là nhiễu thuần) | `b16_native_close_waits_for_the_recorder_receipt` và `b16_native_close_records_the_outcome_if_a_slot_opens_and_the_receipt_arrives` | `incident.rs:380`, `exited during the recorder hold`: tiến trình con đã thoát trước khi tiến trình cha thấy `COMMIT_PENDING`; cả bộ chạy 82 ca trong 46 giây |

**Giả thuyết cần kiểm** (cùng gốc: ca chờ bằng thời gian cố định trong khi runner Windows chậm và chạy song song 80 ca). (1) Dòng 404: tệp do một luồng phụ ghi: luồng ngủ tới `now + 100 ms` tính từ lúc cửa sổ bị ẩn rồi kiểm `lock_recorder().is_none()` (dòng 246–254). Đó là điều kiện "luồng đóng đã lấy bộ ghi", nhưng ca chờ nó bằng **thời gian cố định**. Runner Windows chậm hơn 100 ms thì luồng đóng chưa lấy bộ ghi, `entered` thành `false`, ca đỏ dù mã sản phẩm đúng. (2) Dòng 380: tiến trình con tự thoát ở hạn đóng chung; tiến trình cha còn bận dựng `Harness` và gọi `vault_open` (dòng 340–360) nên chưa kịp thấy `COMMIT_PENDING` khi con đã tới hạn. Nếu một trong hai đúng, đây là lỗi của bộ thử, không phải của mã đóng cửa sổ.

## Đã chốt (11/12, TL)

- **Bằng chứng trước, sửa sau.** Không sửa trước khi CI cho thấy giá trị `entered` và thời điểm đo trong lần đỏ.
- Nếu bằng chứng cho thấy luồng đóng thật sự không bao giờ lấy bộ ghi (đóng cửa sổ thoát mà không chờ bộ ghi), đó là lỗi sản phẩm của P-B16: dừng, ghi **Câu hỏi cho chủ dự án**.
- Bộ thử chọn kết cục theo hạn chung `cho_ghi_ket_cuc_toi_da`: trả về trước hạn thì kết cục đã bền. Hết hạn thì thoát, lần mở sau ghi bù `unknown` theo P-C10. Dùng mốc trả về của bộ ghi và mốc thoát để kiểm hai nhánh. [Quyết định tiếp tục P-B33](https://github.com/nguyenvanhoang0/Lilikan/pull/141#issuecomment-7615757447)
- CI thường chạy ba mẫu mỗi ca. Chế độ 30 mẫu dùng cho lượt đo và Người kiểm. Thu ít nhất ba lượt 30 mẫu trên Windows để đối chiếu độ trễ, với cận 900 ms đang áp dụng. [Quyết định về phân bố độ trễ](https://github.com/nguyenvanhoang0/Lilikan/pull/141#issuecomment-7617247241)

- **Nâng Hạng Cơ chế (N0), quyết định TL 11/12 20:40, sau báo cáo rà soát B33.** Phiếu chạm hạn 500 ms, giao dịch SQLite và liên tiến trình, nên phải có Bất biến và Bảng ca trước khi sửa. Lỗi vòng 2 cho thấy phép kiểm không được lấy kết cục SQLite làm căn cứ chọn nhánh kỳ vọng. Vòng 3 là vòng cuối; bảng bên dưới thay cách phân nhánh ở dòng "Bộ thử chọn kết cục theo hạn chung" phía trên khi hai nơi lệch nhau.

## Cách làm (đã chốt)

1. **Quan sát.** Luồng phụ ghi vào `b16.recorder-taken` khoảng thời gian từ lúc ẩn tới lúc kiểm và số lần thăm dò. Ca đỏ in các mốc ẩn, bộ ghi trả về và quan sát thoát. Ca lặp in phân bố theo từng ca, mặc định ba mẫu mỗi ca và thu 30 mẫu khi đặt `LILIKAN_TEST_B33_SAMPLES=30`.
2. **Thu bằng chứng.** PR nháp chạy lại job Lõi Rust Windows tới khi đỏ hoặc 10 lần xanh; dán số đo vào Bàn giao.
3. **Sửa theo bằng chứng.** Nếu giả thuyết (1) đúng: thay "ngủ 100 ms rồi kiểm một lần" bằng thăm dò điều kiện `is_none()` (nhịp 5 ms) với trần là hạn đóng chung trừ một biên an toàn; `entered` là kết quả của thăm dò. Báo nhận và kết quả vẫn phát sau khi điều kiện đúng, nên ca 13 ("cả báo nhận và kết quả đến khi luồng đóng đang chờ chỗ") giữ nguyên ý nghĩa. Nếu (2) đúng: cha sinh con và dựng `Harness` xong rồi mới cho con vào bước giữ (tín hiệu bắt tay qua tệp), để hạn đóng của con tính từ lúc cha sẵn sàng; không kéo dài hạn của mã sản phẩm. Không nới `elapsed < 900`.

## Bất biến

Chốt 11/12 (TL). Mốc đo từ lúc cửa sổ bị ẩn (t = 0), đơn vị ms. **Mốc bộ ghi** gồm hai mốc: "lô trả" (kết thúc lô trong luồng ghi) và "adapter trả" (lần quan sát trả về ở adapter); mốc `pending` là lúc ca tới giữ giao dịch SQLite, `nhả` là lúc nhả giao dịch.

1. Hạn sản phẩm giữ nguyên: `cho_ghi_ket_cuc_toi_da` = 500 ms; cận quan sát thoát `elapsed < 900`. Ví dụ: thoát ở 520 ms đạt cận; 905 ms ngoài miền.
2. **Đúng hạn** chỉ khi có mốc bộ ghi nhỏ hơn hạn. Giá trị lưu trong SQLite không dùng để chọn nhánh. Ví dụ: lô trả 499, adapter trả 505 → đúng hạn; kỳ vọng `forced_close`.
3. **Hết hạn** chỉ khi cả hai mốc bộ ghi từ 500 trở lên; khi đó lần mở sau phải có `unknown` ghi bù (P-C10). Ví dụ: lô trả 520, adapter trả 521 → hết hạn; mở lại thấy `unknown`.
4. **Chưa kết luận** khi bằng chứng mâu thuẫn hoặc thiếu: SQLite đã có kết cục bền nhưng cả hai mốc từ 500 trở lên. Mẫu này không tính đạt, không tính hỏng, không cộng độ phủ. Ví dụ: pending 30, nhả 40, lô trả 500, adapter trả 502, lưu `forced_close` → chưa kết luận.
5. **Hỏng thật** khi có mốc bộ ghi nhỏ hơn hạn mà SQLite không có kết cục bền. Ví dụ: lô trả 480, adapter trả 482, không có kết cục → hỏng, ca đỏ.
6. **Lấy mẫu thay thế hữu hạn:** mỗi mẫu chưa kết luận được thay tối đa 3 lần. Hết lượt mà vẫn chưa kết luận thì ca báo "thiếu bằng chứng" và đỏ; không coi là đạt. Số 3 là hằng của bộ thử, không phải tham số sản phẩm. Ví dụ: ba lần thay đều ra 500/502 → đỏ "thiếu bằng chứng".
7. **Độ phủ tách khỏi kết cục:** mỗi mẫu có kết cục riêng; độ phủ chỉ đếm mẫu đã kết luận và qua đúng đường cần phủ (`late-receipt`: tới giữ giao dịch trước hạn; `release-slot`: đã nhả giao dịch và xác nhận bền trước hạn). Ví dụ: 3 mẫu `release-slot`, 1 đủ phủ, 2 chưa kết luận → độ phủ 1, kết luận 1; hai mẫu còn lại phải thay thế.
8. **Chế độ đo không báo đạt khi thiếu số:** mọi mẫu bị loại thì in "thiếu số đo" cho ca đó, không in phân bố rỗng như một kết quả. Ví dụ: 30 mẫu `close`, cả 30 bị loại → "thiếu số đo".

## Bảng ca

| # | Ca | Mốc bộ ghi (ms) | SQLite | Kết quả bắt buộc |
|---|---|---|---|---|
| 1 | `release-slot` | pending 30, nhả 40, lô trả 499, adapter trả 500 | `forced_close` | Đúng hạn; kiểm `forced_close`; cộng độ phủ `release-slot` |
| 2 | `release-slot` | pending 30, nhả 40, lô trả 499, adapter trả 505 | `forced_close` | Đúng hạn (mốc lô độc lập với adapter); cộng độ phủ |
| 3 | `release-slot` | pending 30, nhả 40, lô trả 500, adapter trả 502 | `forced_close` | Chưa kết luận; thay mẫu; không cộng độ phủ |
| 4 | `release-slot` | pending 30, nhả 40, lô trả 500, adapter trả 502 | không có | Hết hạn; mở lại thấy `unknown`; đạt kết cục, không cộng độ phủ |
| 5 | `release-slot` | pending 30, nhả 40, lô trả 520, adapter trả 521 | không có | Hết hạn; mở lại thấy `unknown` |
| 6 | `release-slot` | pending 30, nhả 40, lô trả 480, adapter trả 482 | không có | Hỏng thật; ca đỏ kèm các mốc |
| 7 | `late-receipt` | pending 30, chưa nhả, lô trả 520 | không có | Hết hạn; `unknown`; cộng độ phủ `late-receipt` (đã tới giữ giao dịch) |
| 8 | `late-receipt` | chưa có pending trước hạn (chỉ chờ hàng đợi), lô trả 520 | không có | Kết cục đạt; **không** cộng độ phủ |
| 9 | `release-slot` | ba lần thay thế đều ra ca 3 | `forced_close` | Báo "thiếu bằng chứng"; ca đỏ |
| 10 | chế độ đo, một ca | mọi mẫu bị loại | — | In "thiếu số đo", không in phân bố |
| 11 | `close` | thoát quan sát 905 | — | Ngoài miền (cận 900); in mốc, không đánh giá |

Mỗi ô là một bộ thử viết trên **mốc dựng sẵn** (như fixture hiện có), không cần chạy tiến trình thật; bộ ca lặp trên Windows vẫn chạy mẫu thật để thu phân bố.

## Phạm vi sửa

`src-tauri/src/tests/incident.rs`. Không chạm mã sản phẩm của `src-tauri/src/` ngoài thư mục `tests/`, `crates/`, `.github/`.

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: MHT-04, tiến trình con thật trên runner Windows chạy song song. Một phép ghi SQLite có thể mất vài trăm mili giây. Hạn chờ bộ ghi là 500 ms, cận quan sát thoát sau lúc ẩn là `elapsed < 900`.
- Ngoài miền: quan sát thoát từ 900 ms trở lên sau lúc ẩn. Ca đỏ in mốc trả về của bộ ghi, mốc thoát và hạn để xác định chỗ trễ. Mẫu `close` 1.056 ms ở lượt cũ nằm ngoài miền này. Ba lượt đo mới có p95 gộp cao nhất 525 ms sau ẩn, tối đa 721 ms.

## Tiến độ

- [x] Thêm số đo và vòng lặp 30 lần; PR nháp; chạy lại job Windows; dán số đo
- [x] Sửa theo bằng chứng (hoặc dừng và hỏi nếu là lỗi sản phẩm)
- [ ] Vòng 3: phân loại mẫu theo bằng chứng bộ ghi (Bất biến 2–8, Bảng ca 1–11)
- [x] Ghi Bàn giao

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | Ca lặp trên mã cũ, trên CI Windows | Đỏ ít nhất một lần kèm số đo (hoặc 10 lần xanh và câu hỏi cho chủ dự án) |
| 2 | Ca lặp sau khi sửa | Xanh |
| 3 | Mọi ca còn lại của nhóm `b16_*` | Vẫn xanh |
| 4 | Mỗi ô Bảng ca 1–11 | Có một bộ thử; ca 3, 6 và 9 đỏ trên đường kiểm cũ (kết cục SQLite quyết định nhánh) và xanh sau sửa |

- [ ] **Người kiểm:** chạy job Lõi Rust (windows-latest) với `LILIKAN_TEST_B33_SAMPLES=30` 30 lần liền trên head của PR, đạt cả 30 (chờ người kiểm)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi mã sản phẩm đóng cửa sổ. Không nới hạn `elapsed < 900`. Không đổi workflow CI. Không sửa các ca của [P-C16](P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md).

## Bàn giao

- Đã đọc 6/6 mục bước + 4/4 mục phiếu. Tra thêm quy ước Rust §3 cho chú thích nghiệm thu, phần sở hữu phiếu và mã bộ ghi cho thứ tự commit, gửi xác nhận và ghi bù.
- **Đã xong** — Mẫu hết hạn vẫn kiểm `unknown` và ghi bù SQLite. Ca `late-receipt` phải có mẫu đã tới giao dịch trước hạn. Ca `release-slot` phải có mẫu nhả giao dịch và ghi bền được xác nhận trước hạn. Mốc kết thúc lô trong luồng ghi giúp phân biệt được xác nhận với độ trễ của điểm quan sát. Phép đo sau sửa chặn thời gian đọc pipe bằng hai mốc bắt tay và đánh dấu mẫu không dùng được.
- **Kiểm** — `cargo test --locked -p lilikan --bin lilikan b33_receipt_coverage` đỏ 2/2 trên đường kiểm cũ và xanh 2/2 sau sửa. Ca kề kiểm 499/500 ms và xác nhận khi điểm quan sát trả về muộn. Rust, tài liệu và `pnpm` đạt cục bộ. Ca lặp Linux đạt 21/21, độ phủ `late-receipt` và `release-slot` đều 3/3. Một số đo có trễ pipe được đánh dấu và loại khỏi phân bố.
- **Số đo trước hiệu chỉnh pipe** — Ba lượt Windows đạt 630/630 mẫu. Các ô là nhỏ nhất / trung vị / p95 / lớn nhất, đơn vị ms. [Lượt 1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48763994695/job/149910907136) · [Lượt 2](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48763994695/job/149919951242) · [Lượt 3](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48763994695/job/149929235110)

| Ca | Mẫu | Sau bộ ghi | Sau ẩn |
|---|---:|---:|---:|
| `close` | 90 | 6/13/62/216 | 13/23/250/721 |
| `close-during-reload` | 90 | 6/12/68/260 | 12/22/178/677 |
| `quit-after-crash` | 90 | 5/12/28/165 | 15/27/123/224 |
| `await-receipt` | 90 | 5/12/28/309 | 28/36/152/515 |
| `saturated` | 90 | 4/9,5/14/15 | 505/514/525/527 |
| `release-slot` | 90 | 5/11/32/255 | 47/58/266/590 |
| `late-receipt` | 90 | 4/10/14/100 | 505/511/519/600 |

- **Còn mở** — Nghiệm thu 30 lượt của Người kiểm với `LILIKAN_TEST_B33_SAMPLES=30`. Tách phần đo sang tệp riêng ở lượt dọn được đề xuất, ngoài phạm vi phiếu lần này.
- **Tiêu hao** — 4 phiên. Chưa có số đo % hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Đã đối chiếu phân bố với quyết định TL. Mẫu 1.056 ms được ghi vào ngoài miền tải của runner.
