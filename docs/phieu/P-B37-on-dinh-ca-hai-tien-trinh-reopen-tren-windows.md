# P-B37 · Các ca hai tiến trình `reopen` (P-B17, P-B34) không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-14 09:05 (UTC+07:00)
- **Ảnh hưởng đến** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) và [P-B34](P-B34-mo-thu-hai-khi-dung-lai-cua-so-chinh.md) (chỉ bộ thử của hai phiếu), [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (ca nhiễu đã biết; nới ngoại lệ chỉ khi chủ dự án quyết định sau phiếu này).
- **Bản sửa của** Không có.

- **Làn** B · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI của job Lõi Rust trên Windows; PR #195, #209 và nhiều PR trước đã đỏ vì nhóm ca này)

## Mục lục đọc

**5 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B37`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/reopen/fixture.rs` | dòng 380–440 | 380–440 | 173 |
| 2 | `src-tauri/src/tests/reopen/replacement.rs` | dòng 170–185 | 170–185 | 64 |
| 3 | `src-tauri/src/tests/reopen.rs` | dòng 110–135 | 110–135 | 117 |
| 4 | `docs/phieu/P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md` | Bất biến | 45–57 | 432 |
| 5 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–14 | 195 |

Ngoài bảng: nhật ký CI các lượt đỏ liệt kê ở Mục tiêu (mở bằng `gh api repos/nguyenvanhoang0/Lilikan/actions/jobs/<id>/logs`) và `docs/phieu/P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md` (cách thu mã thoát và stderr của tiến trình con).

## Mục tiêu

Các ca hai tiến trình của nhóm `reopen` ngừng làm đỏ job Lõi Rust trên Windows vì lý do của bộ thử, và khi còn đỏ thì thông báo nói đúng giai đoạn nào hỏng. Kiểm bằng: mỗi ca của nhóm chạy 30 lượt liên tiếp trên Windows, không lượt nào đỏ, hoặc mọi lượt đỏ đều ghi giai đoạn cuối, mã thoát và stderr của tiến trình con.

Bằng chứng ngày 14/12: trong 8 lượt CI Windows đỏ gần nhất có 4 lượt đỏ ở ca `b17_*` (`b17_an_external_vault_holder_still_produces_vault_locked`, `b17_second_launch_times_out_a_webview_that_holds_its_reply`, `b17_second_launch_does_not_cancel_the_acknowledged_close`) và 2 lượt ở ca `b34_*` (`b34_5a_replacement_focuses_and_pings_after_ready`, `b34_5e_two_launches_share_the_first_deadline`). Lần gần nhất: PR #209, job `151316850381`, `fixture.rs:412`, thông báo `A completed setup` sau 15 giây chờ tín hiệu `prepared`. Thông báo này không cho biết tiến trình con còn sống, đã thoát hay chậm.

## Đã chốt (14/12, TL)

- Việc đầu là **bằng chứng**, không phải sửa: thu giai đoạn đã đạt, thời gian tới từng giai đoạn, mã thoát và stderr của tiến trình con ở mọi lần ca đỏ, rồi chạy lặp để biết nguyên nhân thuộc kiểu nào (thoát sớm, khởi động chậm, không có tín hiệu).
- Hạn sản phẩm của P-B17 và P-B34 (hạn «đã nhận» 3.000 ms, hạn thứ nhất dùng chung) và mã sản phẩm **không đổi**. Chỉ sửa bộ thử.
- Không nâng hằng chờ `LIMIT` 15 giây, không `#[ignore]` ca, không thêm lần chạy lại tự động để che lỗi. Số đo cho thấy đuôi khởi động hợp lệ vượt 15 giây thì dừng và hỏi chủ dự án.
- Thiếu điểm quan sát trong mã sản phẩm thì dừng và hỏi, không tự thêm móc thử ngoài `cfg(test)`.

## Bất biến

Mốc tính từ lúc sinh tiến trình con (t = 0), đơn vị ms. **Giai đoạn** của một tiến trình con theo thứ tự: `spawned`, `prepared` (ghi tệp `prepared`), `ready`, `exited`.

1. Mã sản phẩm và hạn sản phẩm giữ nguyên. Ví dụ: lượt hai đến ở 2.900 ms vẫn nằm trong hạn «đã nhận» 3.000 ms; ca kiểm đúng như trước.
2. **Ca đỏ phải nêu giai đoạn.** Mọi thất bại chờ tín hiệu in giai đoạn cuối đã đạt của từng tiến trình, thời gian từ lúc sinh, và nếu tiến trình đã thoát thì mã thoát cùng 20 dòng cuối stderr. Ví dụ: A thoát mã 101 ở 1.200 ms → thông báo nêu `A exited(101) at 1200 ms, last stage spawned` và stderr, không phải `A completed setup`.
3. **Tiến trình con thoát sớm làm ca đỏ ngay.** Mỗi lần thăm dò kiểm `try_wait`. Ví dụ: A thoát ở 800 ms → ca đỏ ở khoảng 800 ms, không chờ hết 15.000 ms.
4. **Phân loại có tên.** Mẫu đỏ thuộc đúng một loại: `thoat_som` (con thoát trước tín hiệu), `cham_khoi_dong` (con còn sống, giai đoạn cuối khác `prepared`, hết `LIMIT`), `khong_tin_hieu` (con còn sống, đã `prepared` mà bên kia không thấy). Ví dụ: A sống đến 15.000 ms, giai đoạn cuối `spawned` → `cham_khoi_dong`.
5. **Dọn sạch sau ca.** Mọi tiến trình con và tiến trình `msedgewebview2` do ca sinh ra bị dừng sau ca, kể cả khi ca đỏ hay hoảng loạn; số tiến trình mồ côi sau ca bằng 0. Ví dụ: ca đỏ ở 15.000 ms → sau ca, 0 tiến trình còn.
6. **Chế độ đo không báo đạt khi thiếu số.** Mọi lượt bị loại thì in «thiếu số đo» cho ca đó. Ví dụ: 30 lượt `b34_5e`, cả 30 đỏ → «thiếu số đo», không in phân bố rỗng như kết quả.
7. **Chờ theo điều kiện, không ngủ cố định.** Ví dụ: bên kia nhận tín hiệu ở 40 ms thì ca đi tiếp ngay, không đợi tròn 100 ms.

## Bảng ca

Mỗi ô là một bộ thử viết trên **mốc và tiến trình giả dựng sẵn** (tiến trình con thay bằng chương trình thử), không cần WebView2; chế độ đo lặp trên Windows vẫn chạy ca thật để thu phân bố.

| # | Tình huống | Tiến trình con | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Con thoát sớm | thoát mã 101 ở 800 ms, trước `prepared` | Ca đỏ ở khoảng 800 ms; thông báo có `exited(101)`, giai đoạn cuối `spawned`, 20 dòng cuối stderr; loại `thoat_som` |
| 2 | Con còn sống, chưa `prepared` | không bao giờ ghi `prepared` | Ca đỏ ở 15.000 ms; giai đoạn cuối `spawned`; loại `cham_khoi_dong` |
| 3 | Con `prepared` ở biên | ghi `prepared` ở 14.900 ms | Đạt; không báo đỏ |
| 4 | Con `prepared` sau hạn | ghi `prepared` ở 15.100 ms | Ca đỏ; loại `cham_khoi_dong`; số đo ghi 15.100 ms; không nới `LIMIT` |
| 5 | Hai con, B thoát sớm | A sống, B thoát mã 3 ở 500 ms | Ca đỏ nêu B (`exited(3)`); A bị dừng sau ca; 0 tiến trình còn |
| 6 | `prepared` có mà bên kia không thấy | A `prepared` ở 300 ms, tín hiệu sang B không đến | Loại `khong_tin_hieu`; nêu hai bên |
| 7 | Dọn sau ca đỏ | ca đỏ giữa chừng, có tiến trình `msedgewebview2` con | Sau ca, 0 tiến trình do ca sinh ra còn sống |
| 8 | Chế độ đo, một ca | mọi lượt bị loại | In «thiếu số đo», không in phân bố |
| 9 | Chờ theo điều kiện | tín hiệu đến ở 40 ms | Ca đi tiếp trong dưới 200 ms, không ngủ cố định |
| 10 | Ca thật `b34_5e` lặp 30 lượt trên Windows | hai lần mở thật | 0 lượt đỏ, hoặc mọi lượt đỏ có loại và giai đoạn theo ca 1–6 |

## Phạm vi sửa

`src-tauri/src/tests/reopen.rs`, `src-tauri/src/tests/reopen/` (bộ thử và fixture), và nếu cần một tệp mới trong `src-tauri/src/tests/` cho phần chung chờ tín hiệu và phân loại. Không chạm mã sản phẩm của `src-tauri/src/`, `crates/`, `app/`. Không sửa ca của P-B33 (`tests/incident.rs`).

## Hợp đồng

Không đổi lệnh, mã lỗi, hạn hay tham số sản phẩm.

## Dữ liệu

Không migration. Phân bố đo ghi ở Bàn giao dạng bảng ngắn (ca, số lượt, p50, p95, tối đa, số lượt đỏ theo loại).

## Miền hỗ trợ

Trong miền: job Lõi Rust trên `windows-latest`, ca hai tiến trình của P-B17 và P-B34 chạy ở CI thường. Ngoài miền: máy bị tải ngoài runner hỗ trợ (ghi mốc, không đánh giá), ca cần người kiểm bằng WebView2 thật, ổ mạng.

## Tiến độ

- [x] Kế hoạch (bảng ca đỏ trước; phiên đầu chỉ nộp kế hoạch)
- [ ] Bằng chứng: thu giai đoạn, mã thoát và stderr; chạy lặp 30 lượt mỗi ca nhóm `reopen` trên Windows, ghi phân bố và loại
- [ ] Sửa theo bằng chứng (ca 1–9), ca đỏ trước
- [ ] Chạy lặp lại ca 10 sau sửa, ghi Bàn giao

## Nghiệm thu

- [ ] Bảng ca 1–9 có bộ thử; ca đỏ trước khi sửa và xanh sau.
- [ ] Phân bố trước và sau sửa của các ca `b17_*`, `b34_*` nằm ở Bàn giao.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI 5/5.
- [ ] **Người kiểm:** chạy lại job Lõi Rust trên Windows 30 lượt liền sau khi gộp, không lượt nào đỏ ở ca nhóm `reopen`. (chờ người kiểm)

## Không làm

Nới `LIMIT` hay hạn sản phẩm; `#[ignore]`; ca của P-B33 và `b33_native_close_latency` (đã có kết luận ca nhiễu ở P-B35); đổi mã sản phẩm của P-B16, P-B17, P-B34; nới ngoại lệ ở `duyet-pr.md` §1 (chủ dự án quyết định sau khi có số đo).

## Bàn giao

- Đã đọc 12/12 mục bước + 5/5 mục phiếu + 1/1 mục Rust. Đọc thêm các mục yêu cầu của P-B37, khung Bàn giao trong `phieu-viec.md`, làn B trong `SO_HUU.toml` và mẫu PR để nhận phiếu đúng phạm vi. Đối chiếu các đoạn fixture gọi `wait_for`, ghi `prepared` và đợi tiến trình phụ, cùng quyết định TL trên #217 và #209 để lập ca đỏ.
- **Đã xong** — Nhận phiếu ở commit `7a47d79`. Kế hoạch 10 ca ở bình luận PR nháp.
- **Kiểm** — Bước 0 đạt, `git diff --check` đạt. Ca đỏ, phép đo Windows và bộ kiểm đầy đủ thuộc phiên viết mã. Ca người kiểm còn chờ.
- **Còn mở** — Chờ «Xác nhận kế hoạch», sau đó thu bằng chứng trên Windows trước khi sửa.
- **Tiêu hao** — 1 phiên. Chưa có số đo hạn mức 5 giờ và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- `a-ready` xuất hiện trước `prepared` trong fixture hiện tại. Đề xuất phân loại theo việc đã đạt `prepared`, giữ thứ tự mốc thực khi ghi báo cáo.
- Ca 4 cần ghi nhận marker đến ở 15.100 ms dù quyết định đỏ ở 15.000 ms. Đề xuất lấy mốc muộn từ bộ quan sát của ca, giữ nguyên hạn chờ.
