# P-B37 · Các ca hai tiến trình `reopen` (P-B17, P-B34) không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-14 09:05 (UTC+07:00)
- **Ảnh hưởng đến** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) và [P-B34](P-B34-mo-thu-hai-khi-dung-lai-cua-so-chinh.md) (chỉ bộ thử của hai phiếu), [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (ca nhiễu đã biết; nới ngoại lệ chỉ khi chủ dự án quyết định sau phiếu này).
- **Bản sửa của** Không có.

- **Làn** B · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI của job Lõi Rust trên Windows; PR #195, #209 và nhiều PR trước đã đỏ vì nhóm ca này)

## Mục lục đọc

**5 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B37`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/reopen/fixture.rs` | dòng 398–471 | 398–471 | 189 |
| 2 | `src-tauri/src/tests/reopen/replacement.rs` | dòng 170–185 | 170–185 | 64 |
| 3 | `src-tauri/src/tests/reopen.rs` | dòng 122–147 | 122–147 | 115 |
| 4 | `docs/phieu/P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md` | Bất biến | 45–57 | 432 |
| 5 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–14 | 195 |

Ngoài bảng: nhật ký CI các lượt đỏ liệt kê ở Mục tiêu (mở bằng `gh api repos/nguyenvanhoang0/Lilikan/actions/jobs/<id>/logs`) và `docs/phieu/P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md` (cách thu mã thoát và stderr của tiến trình con).

## Mục tiêu

Các ca hai tiến trình của nhóm `reopen` ngừng làm đỏ job Lõi Rust trên Windows vì lý do của bộ thử, và khi còn đỏ thì thông báo nói đúng giai đoạn nào hỏng. Kiểm bằng: mỗi ca của nhóm chạy 30 lượt liên tiếp trên Windows, không lượt nào đỏ, hoặc mọi lượt đỏ đều ghi giai đoạn cuối, mã thoát và stderr của tiến trình con.

Bằng chứng ngày 14/12: trong 8 lượt CI Windows đỏ gần nhất có 4 lượt đỏ ở ca `b17_*` (`b17_an_external_vault_holder_still_produces_vault_locked`, `b17_second_launch_times_out_a_webview_that_holds_its_reply`, `b17_second_launch_does_not_cancel_the_acknowledged_close`) và 2 lượt ở ca `b34_*` (`b34_5a_replacement_focuses_and_pings_after_ready`, `b34_5e_two_launches_share_the_first_deadline`). Lần gần nhất: PR #209, job `151316850381`, `fixture.rs:412`, thông báo `A completed setup` sau 15 giây chờ tín hiệu `prepared`. Thông báo này không cho biết tiến trình con còn sống, đã thoát hay chậm.

## Đã chốt (14/12, TL)

- Việc đầu là **bằng chứng**, không phải sửa: thu giai đoạn đã đạt, thời gian tới từng giai đoạn, mã thoát và stderr của tiến trình con ở mọi lần ca đỏ, rồi chạy lặp để biết nguyên nhân thuộc kiểu nào (thoát sớm, khởi động chậm, không có tín hiệu).
- **Phụ thuộc đo mốc giữa các tiến trình (chốt 14/12 tối, theo duyệt vòng 2 #219 mục N1).** Cho phép đúng một thư viện: `zeitstempel = "0.2.2"` ở `[workspace.dependencies]` và ở `[target.'cfg(windows)'.dev-dependencies]` của `src-tauri`, kèm dòng khóa trong `Cargo.lock`. Chỉ dùng trong bộ thử, không vào mã sản phẩm, không bật feature `win10plus`. Lý do: bộ thử cần một mốc đơn điệu mà tiến trình Rust và các tiến trình PowerShell cùng đọc được. `std::time::Instant` không đưa ra giá trị thô, và `unsafe_code = "forbid"` chặn gọi `QueryPerformanceCounter` trực tiếp. Trên Windows `zeitstempel::now()` đọc `QueryPerformanceCounter` đổi ra nano giây, cùng đồng hồ với `Stopwatch.GetTimestamp()` của fixture. Bốn thư viện đi kèm (`cfg-if`, `libc`, `once_cell`, `winapi 0.3.9`) đã có trong `Cargo.lock`; giấy phép MPL-2.0, ở dev-dependency nên không vào bản phát hành. Thêm thư viện khác, đổi feature hay phiên bản vẫn cần phiếu TL riêng. Bản sửa dẫn PR TL này thì mục N1 coi là đã giải quyết.
- Hạn sản phẩm của P-B17 và P-B34 (hạn «đã nhận» 3.000 ms, hạn thứ nhất dùng chung) và mã sản phẩm **không đổi**. Chỉ sửa bộ thử.
- **Dừng vá sau duyệt vòng 3 (chốt 15/12, chủ dự án chọn hướng «Chốt đặc tả trước rồi mới sửa mã», `duyet-pr.md` §7 mục 4).** Theo [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/219#issuecomment-7705546637) và duyệt vòng 3 của Hà: ca 11–13 của Bảng ca, Bất biến 8 và 9 là phần đặc tả bổ sung. Phiếu hạng Cơ chế đã dùng hết 3 vòng. Vòng 4 là vòng cuối do chủ dự án chọn: Hà chỉ kiểm ca 11–13, hai mốc JOB và CI; còn lỗi Chặn có bằng chứng sau vòng 4 thì dừng và chủ dự án quyết, không thêm vòng. Trường Hạng của phiếu này không đổi; Hà đã ghi «Hạng nên là Đầu nhóm» ở vòng 1, áp cho phiếu cùng loại về sau. Giữ người làm: B2, B3, N1 và hai lịch B1 của vòng 2 đã sửa đúng, lỗi còn lại nằm ở chỗ Bảng ca chưa có.
- **`b33_native_close_latency` nằm ngoài phiếu.** Chỉ đỏ ca này mà log có dòng `outside supported runner timing` thì chạy lại job tối đa 2 lần (`duyet-pr.md` §1). Các trường hợp khác thì dừng, ghi log vào bình luận PR để chủ dự án quyết. Không ghi b33 là lỗi của P-B37 khi chưa có bằng chứng PR làm nó chậm.
- Không nâng hằng chờ `LIMIT` 15 giây, không `#[ignore]` ca, không thêm lần chạy lại tự động để che lỗi. Số đo cho thấy đuôi khởi động hợp lệ vượt 15 giây thì dừng và hỏi chủ dự án.
- Thiếu điểm quan sát trong mã sản phẩm thì dừng và hỏi, không tự thêm móc thử ngoài `cfg(test)`.
- Phiên tiếp tục chốt đưa phần chờ, chẩn đoán và dọn tiến trình sang duyệt vòng 2. Đuôi khởi động Windows theo dõi ở [#232](https://github.com/nguyenvanhoang0/Lilikan/issues/232). Giữ hạn 15.000 ms và 3.000 ms. [Ý kiến TL](https://github.com/nguyenvanhoang0/Lilikan/pull/219#issuecomment-7694538858)

## Bất biến

Mốc tính từ lúc sinh tiến trình con (t = 0), đơn vị ms. **Giai đoạn** của một tiến trình con theo thứ tự: `spawned`, `prepared` (ghi tệp `prepared`), `ready`, `exited`.

1. Mã sản phẩm và hạn sản phẩm giữ nguyên. Ví dụ: lượt hai đến ở 2.900 ms vẫn nằm trong hạn «đã nhận» 3.000 ms; ca kiểm đúng như trước.
2. **Ca đỏ phải nêu giai đoạn.** Mọi thất bại chờ tín hiệu in giai đoạn cuối đã đạt của từng tiến trình, thời gian từ lúc sinh, và nếu tiến trình đã thoát thì mã thoát cùng 20 dòng cuối stderr. Ví dụ: A thoát mã 101 ở 1.200 ms → thông báo nêu `A exited(101) at 1200 ms, last stage spawned` và stderr, không phải `A completed setup`.
3. **Tiến trình con thoát sớm làm ca đỏ ngay.** Mỗi lần thăm dò kiểm `try_wait`. Ví dụ: A thoát ở 800 ms → ca đỏ ở khoảng 800 ms, không chờ hết 15.000 ms.
4. **Phân loại có tên.** Thoát ngoài dự kiến trước tín hiệu là `thoat_som` ngay lúc phát hiện, kể cả chủ Job. Hết hạn với tiến trình liên quan còn sống là `cham_khoi_dong` nếu chưa `prepared`, hoặc `khong_tin_hieu` nếu đã `prepared`. Tín hiệu ghi trước 15.000 ms được tính đúng hạn dù thăm dò sau đó. Tín hiệu ghi từ 15.000 ms là muộn, lưu riêng mốc quan sát và ảnh chụp tại hạn. Nếu A còn sống và có `a-error`, làm ca đỏ ngay với nguyên nhân riêng `a-error`, giữ lỗi WebView gốc và ảnh chụp trước khi dọn. Ví dụ phát hiện `a-error` ở 800 ms trước `prepared` → A còn sống, giai đoạn `spawned`.
5. **Dọn sạch sau ca.** Mọi tiến trình con và tiến trình `msedgewebview2` do ca sinh ra bị dừng sau ca, kể cả khi ca đỏ hay hoảng loạn; số tiến trình mồ côi sau ca bằng 0. Ví dụ: ca đỏ ở 15.000 ms → sau ca, 0 tiến trình còn.
6. **Chế độ đo không báo đạt khi thiếu số.** Mọi lượt bị loại thì in «thiếu số đo» cho ca đó. Ví dụ: 30 lượt `b34_5e`, cả 30 đỏ → «thiếu số đo», không in phân bố rỗng như kết quả.
7. **Chờ theo điều kiện, không ngủ cố định.** Ví dụ: bên kia nhận tín hiệu ở 40 ms thì ca đi tiếp ngay, không đợi tròn 100 ms.
8. **Hết hạn chỉ sau một lần đọc marker bắt đầu từ 15.000 ms.** Với tín hiệu có mốc ghi, ca chỉ kết luận hết hạn sau một lần đọc marker mà đồng hồ, lấy **trước** lệnh đọc, đã chỉ từ 15.000 ms trở lên. Lý do: tín hiệu ghi trước 15.000 ms thì mọi lần đọc bắt đầu từ 15.000 ms thấy được; lần đọc bắt đầu sớm hơn chỉ cho biết «chưa có» tại lúc đó, dù luồng chờ bị hệ điều hành tạm dừng tới sau hạn. Lần đọc đủ điều kiện thấy mốc ghi dưới 15.000 ms thì đạt; từ 15.000 ms là muộn, theo mục 4. Ảnh chụp cùng lượt có tiến trình thoát ngoài dự kiến thì vẫn là `thoat_som`. Tín hiệu không có mốc ghi (phép kiểm đúng/sai) ngoài mục này và quyết theo mốc đọc như hiện tại. Ví dụ: đọc lúc 14.890 ms chưa có, A ghi `prepared` lúc 14.900 ms, luồng chờ bị treo tới 15.010 ms → đọc thêm một lần, thấy mốc 14.900 ms → ca đạt.
9. **JOB nêu giai đoạn khởi động và bằng chứng chậm.** Giai đoạn của tiến trình giữ Job theo thứ tự: `spawned`, `started`, `compiled`, `ready`. `job-started` ghi ở dòng đầu script PowerShell, trước `Add-Type`, bằng PowerShell thuần (`[System.Diagnostics.Stopwatch]::GetTimestamp()`, đổi ra nano giây theo cùng công thức của `marker_clock.cs`); `job-compiled` ghi ngay sau `Add-Type`. Bước chờ `job-ready` chạy bộ quan sát muộn cửa sổ 5.000 ms chỉ để thu bằng chứng; quyết định vẫn tại 15.000 ms, hạn không đổi, không chạy lại tự động. Bàn giao ghi phân bố ba đoạn (`spawned`→`started`→`compiled`→`ready`) của JOB qua các ca, tách lần khởi động đầu của lượt (PowerShell và `Add-Type` nguội) với các lần sau, và nêu bộ ghi mốc dùng chung ở `f3f6aba` có làm đoạn biên dịch dài hơn không. Hướng sửa theo số đo: đoạn `started`→`compiled` chiếm phần lớn → mỗi lượt chạy chỉ biên dịch `ReopenJob` một lần (một tiến trình JOB dùng chung, mỗi ca vẫn có Job Object riêng), TL chốt lại khi có số đo; đoạn `spawned`→`started` đã gần 15.000 ms → bộ thử không sửa được trong hạn hiện tại, dừng và hỏi chủ dự án. Ví dụ: `job-started` ở 1.800 ms, `job-compiled` ở 9.400 ms, `job-ready` ở 9.450 ms → đoạn biên dịch chiếm 7.600 ms, đi hướng biên dịch một lần mỗi lượt.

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
| 11 | Luồng chờ bị treo giữa lần đọc marker và lần đọc đồng hồ | đọc marker lúc 14.890 ms chưa có; A ghi `prepared` lúc 14.900 ms; luồng chờ bị treo, mốc đọc là 15.010 ms | Đọc marker thêm một lần, thấy mốc ghi 14.900 ms; ca đạt. Đỏ trên `8be7588`. Đối chứng: A ghi lúc 14.850 ms thì đạt ngay. Thêm: cùng lịch mà ảnh chụp thấy A thoát ngoài dự kiến → `thoat_som` |
| 12 | Như ca 11, ghi sau hạn | A ghi `prepared` lúc 15.100 ms | Lần đọc thêm chưa thấy marker; ca đỏ `cham_khoi_dong` tại 15.000 ms; bộ quan sát muộn ghi mốc 15.100 ms. Ca hồi quy: xanh trên `8be7588` |
| 13 | JOB chưa biên dịch xong | JOB ghi `job-started` lúc 1.800 ms, không bao giờ ghi `job-compiled` | Ca đỏ `cham_khoi_dong` tại 15.000 ms; giai đoạn cuối `started`; thông báo nêu mốc `job-started` 1.800 ms. Nếu bộ quan sát muộn thấy `job-ready` ghi lúc 16.200 ms thì ghi mốc đó riêng |

## Phạm vi sửa

`src-tauri/src/tests/reopen.rs`, `src-tauri/src/tests/reopen/` (bộ thử và fixture), và nếu cần một tệp mới trong `src-tauri/src/tests/` cho phần chung chờ tín hiệu và phân loại. Ngoại lệ về manifest: `Cargo.toml` gốc, `src-tauri/Cargo.toml` và `Cargo.lock` chỉ cho dòng khai và dòng khóa của `zeitstempel` (mục Đã chốt). Không chạm mã sản phẩm của `src-tauri/src/`, `crates/`, `app/`. Không sửa ca của P-B33 (`tests/incident.rs`).

## Hợp đồng

Không đổi lệnh, mã lỗi, hạn hay tham số sản phẩm.

## Dữ liệu

Không migration. Phân bố đo ghi ở Bàn giao dạng bảng ngắn (ca, số lượt, p50, p95, tối đa, số lượt đỏ theo loại).

## Miền hỗ trợ

Trong miền: job Lõi Rust trên `windows-latest`, ca hai tiến trình của P-B17 và P-B34 chạy ở CI thường. Ngoài miền: máy bị tải ngoài runner hỗ trợ (ghi mốc, không đánh giá), ca cần người kiểm bằng WebView2 thật, ổ mạng.

## Tiến độ

- [x] Kế hoạch (bảng ca đỏ trước; phiên đầu chỉ nộp kế hoạch)
- [x] Bằng chứng: thu giai đoạn, mã thoát và stderr; chạy lặp 30 lượt mỗi ca nhóm `reopen` trên Windows, ghi phân bố và loại
- [x] Sửa theo bằng chứng (ca 1–9), ca đỏ trước
- [x] Chạy lặp lại ca 10 sau sửa, ghi Bàn giao

## Nghiệm thu

- [x] Bảng ca 1–9 có bộ thử; ca đỏ trước khi sửa và xanh sau.
- [x] Phân bố trước và sau sửa của các ca `b17_*`, `b34_*` nằm ở Bàn giao.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI 5/5.
- [ ] **Người kiểm:** chạy lại job Lõi Rust trên Windows 30 lượt liền sau khi gộp, không lượt nào đỏ ở ca nhóm `reopen`. (chờ người kiểm)

## Không làm

Nới `LIMIT` hay hạn sản phẩm; `#[ignore]`; ca của P-B33 và `b33_native_close_latency` (đã có kết luận ca nhiễu ở P-B35); đổi mã sản phẩm của P-B16, P-B17, P-B34; nới ngoại lệ ở `duyet-pr.md` §1 (chủ dự án quyết định sau khi có số đo).

## Bàn giao

- Đã đọc 6/6 mục sửa góp ý + 5/5 mục phiếu + 1/1 mục Rust. Phiên tiếp tục đối chiếu 5/5 mục bước và quyết định TL #239.
- **Đã xong** — `f3f6aba` chốt mốc thấy tín hiệu riêng với ảnh tiến trình, kiểm lại marker khi ảnh vượt hạn, dùng chung bộ ghi C#. N1 đã được [TL #239](https://github.com/nguyenvanhoang0/Lilikan/pull/239) duyệt đúng phạm vi phụ thuộc thử Windows.
- **Kiểm** — Harness `rustc --test` vòng 2 đỏ 2 ca trên `52093fe`, xanh 19/19 sau sửa. B2/B3 đạt vòng 2.
- **Còn mở** — Hà duyệt vòng 3. Đuôi Windows ở #232. Người kiểm sau gộp.
- **Tiêu hao** — 6 phiên. Thiếu số hạn mức và đỉnh ngữ cảnh.

Kiểm lại `b34_5e` đạt 28/30, 2 `cham_khoi_dong`. `b34_5d` hết hạn 15.000 ms, ghi `prepared` 15.149 ms, thấy 15.157 ms. [Đo 5e](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49245096158/job/151500906857) · [Log 5d](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49246105962/job/151504332228)

Số đo vòng viết mã. 30 lượt/ca/phía, p50/p95/tối đa (ms) trên lượt xanh.

| Ca | Trước | Sau | Đỏ trước → sau |
|---|---:|---:|---|
| `b17_second_launch_does_not_start_a_recorder` | 6688/10773/13767 | 3854/4702/5457 | 1 `cham_khoi_dong` → 0 |
| `b17_reopens_the_minimized_maximized_window` | 3111/5739/8186 | 2451/3806/3979 | 0 |
| `b17_second_launch_does_not_cancel_the_acknowledged_close` | 21796/26229/29376 | 19585/22288/22346 | 0 → 1 `khong_tin_hieu`, 1 `cham_khoi_dong` |
| `b17_second_launch_times_out_a_webview_that_holds_its_reply` | 2606/3712/4166 | 2626/3001/3709 | 0 |
| `b17_close_ack_suppresses_queued_presentation` | 5367/6604/7238 | 5281/5705/5843 | 0 |
| `b17_close_ack_hides_a_visible_native_incident` | 4343/5261/5357 | 3979/4753/4764 | 0 |
| `b17_two_quick_launches_only_activate_the_primary` | 2580/3332/3757 | 2548/2775/2868 | 0 |
| `b17_startup_overlap_forwards_once_or_exits_at_the_deadline` | 2090/2133/2158 | 2715/2778/2839 | 0 |
| `b17_keeps_the_first_launch_until_the_webview_can_listen` | 2468/3281/3500 | 2424/2844/2887 | 0 |
| `b17_focuses_and_times_out_before_the_webview_is_ready` | 2558/3895/6211 | 2502/3802/8950 | 0 |
| `b17_resumes_a_launch_when_the_native_window_is_built` | 5154/6201/6511 | 4773/5135/5202 | 0 |
| `b17_an_external_vault_holder_still_produces_vault_locked` | 2680/3575/6397 | 2256/2978/4339 | 0 |
| `b34_5a_replacement_focuses_and_pings_after_ready` | 5559/7108/7518 | 4088/10817/10907 | 0 → 2 `cham_khoi_dong` |
| `b34_5b_replacement_keeps_the_original_deadline` | 5762/8175/8466 | 3870/4161/4308 | 0 |
| `b34_5c_replacement_can_be_installed_after_the_deadline` | 4921/8226/9659 | 3972/4546/4671 | 0 |
| `b34_5d_replacement_failure_releases_the_held_probe` | 2582/3975/4331 | 2419/2813/3259 | 0 |
| `b34_5e_two_launches_share_the_first_deadline` | 5186/7117/7470 | 4026/4487/4886 | 0 |
| `b34_5f_old_ready_cannot_unlock_a_ping_to_the_replacement` | 5709/7406/8595 | 3916/4596/5398 | 0 |
| `b34_5g_close_ack_cancels_the_replacement_probe` | 5291/6625/7542 | 3821/4694/4713 | 0 |
| `b34_5g_close_ack_invalidates_the_actual_queued_presenter` | 10006/13022/14736 | 7779/8359/8706 | 0 |

[Đo trước sửa](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49197942249/job/151348349760) · [Sau sửa 1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49201040666/job/151358439554) · [Sau sửa 2](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49201067815/job/151358528096) · [Sau sửa 3](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49201089351/job/151358598694)

**Câu hỏi cho chủ dự án** — N1 đã chốt ở [quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/219#issuecomment-7703354158).
