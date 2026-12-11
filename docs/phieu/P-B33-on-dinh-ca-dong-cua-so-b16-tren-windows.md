# P-B33 · Các ca đóng cửa sổ native của P-B16 không đỏ chập chờn trên Windows

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI của job Lõi Rust trên Windows)

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B33`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/incident.rs` | dòng 284–332 | 284–332 | 140 |
| 2 | `src-tauri/src/tests/incident.rs` | dòng 407–558 | 407–558 | 501 |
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

## Cách làm (đã chốt)

1. **Quan sát.** Mỗi chỗ đỏ in thêm số đo: luồng phụ ghi vào `b16.recorder-taken` thêm khoảng thời gian thực từ lúc ẩn tới lúc kiểm (ms) và số lần thăm dò; thông báo lỗi ở dòng 404 in cả hai. Ở dòng 380, in thời điểm con thoát và thời điểm cha bắt đầu chờ (tính từ lúc sinh con). Thêm một ca lặp chạy từng ca của nhóm 30 lần để mỗi lần CI thu 30 mẫu mỗi ca.
2. **Thu bằng chứng.** PR nháp chạy lại job Lõi Rust Windows tới khi đỏ hoặc 10 lần xanh; dán số đo vào Bàn giao.
3. **Sửa theo bằng chứng.** Nếu giả thuyết (1) đúng: thay "ngủ 100 ms rồi kiểm một lần" bằng thăm dò điều kiện `is_none()` (nhịp 5 ms) với trần là hạn đóng chung trừ một biên an toàn; `entered` là kết quả của thăm dò. Báo nhận và kết quả vẫn phát sau khi điều kiện đúng, nên ca 13 ("cả báo nhận và kết quả đến khi luồng đóng đang chờ chỗ") giữ nguyên ý nghĩa. Nếu (2) đúng: cha sinh con và dựng `Harness` xong rồi mới cho con vào bước giữ (tín hiệu bắt tay qua tệp), để hạn đóng của con tính từ lúc cha sẵn sàng; không kéo dài hạn của mã sản phẩm. Không nới `elapsed < 900`.

## Phạm vi sửa

`src-tauri/src/tests/incident.rs`. Không chạm mã sản phẩm của `src-tauri/src/` ngoài thư mục `tests/`, `crates/`, `.github/`.

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: MHT-04, tiến trình con thật trên runner Windows chạy song song. Một phép ghi SQLite có thể mất vài trăm mili giây. Hạn chờ bộ ghi là 500 ms, cận quan sát thoát sau lúc ẩn là `elapsed < 900`.
- Ngoài miền: quan sát thoát từ 900 ms trở lên sau lúc ẩn. Ca đỏ in mốc trả về của bộ ghi, mốc thoát và hạn để xác định chỗ trễ.

## Tiến độ

- [x] Thêm số đo và vòng lặp 30 lần; PR nháp; chạy lại job Windows; dán số đo
- [x] Sửa theo bằng chứng (hoặc dừng và hỏi nếu là lỗi sản phẩm)
- [x] Ghi Bàn giao

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | Ca lặp trên mã cũ, trên CI Windows | Đỏ ít nhất một lần kèm số đo (hoặc 10 lần xanh và câu hỏi cho chủ dự án) |
| 2 | Ca lặp sau khi sửa | Xanh |
| 3 | Mọi ca còn lại của nhóm `b16_*` | Vẫn xanh |

- [ ] **Người kiểm:** chạy lại job Lõi Rust (windows-latest) 30 lần liền trên head của PR, đạt cả 30 (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi mã sản phẩm đóng cửa sổ. Không nới hạn `elapsed < 900`. Không đổi workflow CI. Không sửa các ca của [P-C16](P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md).

## Bàn giao

- Đã đọc 12/12 mục bắt đầu + 5/5 mục tiếp tục + 4/4 mục phiếu + 1/1 mục Rust. Đối chiếu quyết định TL, các điểm ngắt của bộ ghi, thứ tự mở lại và ghi bù P-C10 để đặt phép đo và kiểm dữ liệu.
- **Đã xong** — Giữ bắt tay trước khi đóng và thăm dò bộ ghi. Mốc trả về trong con chọn nhánh trước hạn hoặc hết hạn cho các đường đóng dùng cùng hạn 500 ms. Sau hết hạn, tiến trình mở lại ghi `unknown` vào đúng dòng SQLite theo P-C10. Dấu ẩn và số đo đi qua pipe, tiến trình cha ghi mốc quan sát thoát.
- **Kiểm** — Trước sửa, Windows ghi nhận các mốc 405, 446 và 479 ms vượt cận thử cũ 400 ms. Sau sửa, toàn bộ kiểm cục bộ và lượt CI trên `049253d` đạt. Windows đạt 210/210 mẫu ở lượt đó. Lượt kiểm lại trên `fb16cfa` đạt 209/210 mẫu, các ca `b16_*` riêng đều xanh. [Log lượt đạt](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48754414110/job/149878063447) · [Log kiểm lại](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48757463021/job/149888476617)
- **Còn mở** — Mẫu `close` thứ 18 có `recorder_taken=true`, bộ ghi trả ở 500 ms, chưa tới điểm giữ giao dịch. Cha thấy tiến trình thoát ở 1.056 ms sau dấu ẩn, muộn hơn mốc pipe đóng 8 ms. Ca dừng ở cận 900 ms trước khi kiểm bản ghi. PR giữ nháp. Nghiệm thu 30 lượt job Windows của Người kiểm còn chờ.
- **Tiêu hao** — 2 phiên. Chưa có số đo % hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Mẫu `close` đã dùng đúng hạn chờ bộ ghi nhưng vượt cận quan sát thoát 900 ms. Chủ dự án có muốn tách việc đo khoảng trễ từ mốc bộ ghi trả về đến lúc tiến trình thoát thành phiếu P-B16 riêng trước khi nghiệm thu 30 lượt không?
