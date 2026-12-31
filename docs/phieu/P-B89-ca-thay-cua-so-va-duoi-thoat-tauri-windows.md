# P-B89 · Tauri Windows: hết đỏ chập chờn ở lúc thay cửa sổ (b34) và đuôi thoát (b33)

- **Tạo lúc** 2026-12-23 08:53 (UTC+07:00)
- **Ảnh hưởng đến** quy tắc tạm CI Windows ở [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (gỡ khi phiếu này xong).
- **Bản sửa của** Không có. Tách phần còn lại của [P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md) (#380) để phần làm ấm và nới hạn chờ của bộ thử vào `main` trước (chủ dự án đồng ý 23/12 08:51). Sửa 24/12 (TL) theo mô phỏng #707, chủ dự án đồng ý 08:26: thành phiếu Cơ chế có Bảng ca, thu nghiệm thu về hai chặng của phiếu, tách b37 sang P-B93, chỗ gắn mốc WebView2, điều kiện job lặp. Sửa 28/12 (TL) theo mô phỏng #981, chủ dự án đồng ý 28/12 14:00: chỗ gắn listener trước khi điều hướng, thư mục WebView2 lạnh của cửa sổ thay, số thế hệ ở mốc của trang, job lặp cùng phiên bản Rust. Nhận thêm đoạn tải trang của cửa sổ A ban đầu, chủ dự án đồng ý 29/12 17:24.

- **Làn** B · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Mô phỏng** #981 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md) đã gộp #380); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B89`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md` | Bất biến | 24–30 | 118 |
| 2 | `src-tauri/src/tests/reopen/replacement.rs` | dòng 40–70 | 40–70 | 73 |
| 3 | `src-tauri/src/tests/reopen/replacement_fixture.rs` | dòng 51–68 | 51–68 | 42 |
| 4 | `src-tauri/src/window_recovery/windows.rs` | dòng 161–232 | 161–232 | 209 |
| 5 | `docs/quy-trinh/phieu-viec.md` | dòng 140–144 | 140–144 | 258 |
| 6 | `src-tauri/src/webview2/lib.rs` | dòng 1–53 | 1–53 | 225 |
| 7 | `src-tauri/src/tests/incident.rs` | dòng 2125–2205 | 2125–2205 | 294 |
| 8 | `src-tauri/src/tests/reopen/page.html` | dòng 29–112 | 29–112 | 411 |

TL điền lại mục lục khi P-B52 gộp.

## Mục tiêu

30 lượt liền của bộ thử Tauri trên Windows không đỏ ở ba chặng của phiếu: từ lúc cài cửa sổ thay tới lúc trang thay sẵn sàng (b34); từ lúc dựng xong **cửa sổ A ban đầu** tới lúc trang tải xong (b17); và đuôi thoát sau `before_exit` (b33). Lượt đỏ ở chặng khác phải có nhật ký giai đoạn và được phân loại, không tính cho phiếu này. Mục tiêu 30/30 cả nhóm b17, b33, b34, b35, b37 thuộc việc gỡ quy tắc tạm.

## Nguyên nhân

Số đo trên nhánh #380, hai chuỗi 30 job cùng ảnh Windows: 21/12 (`045db28`) xanh 29; 23/12 (`5da380ef`) xanh 21, trong chín job đỏ chỉ job 13 (ca 5b) thuộc phiếu này, tám job kia kẹt lúc chờ cửa sổ A ban đầu hoặc thiếu mốc vào chỗ giữ bộ ghi (P-B52 đang chẩn đoán).

- **b34:** chuỗi 21/12, job 25 đỏ ở 5e và 5f; chuỗi 23/12, job 13 đỏ ở 5b, cùng chặng. Cửa sổ thay đã cài xong như các lượt xanh (579 và 669 ms) nhưng trong 15.000 ms không có mốc trang tải xong của Tauri, cũng không có tín hiệu của trang. Chưa phân biệt được: điều hướng chưa bắt đầu, điều hướng treo, hay WebView2 xong mà Tauri không báo.
- **b17, chuyển từ P-B52 ngày 29/12** ([quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8182357523)): hai lần tự nhiên, A mất 19,7 và 21,2 giây giữa «dựng xong WebView» và «trang tải xong», bình thường tới `prepared` sau khoảng 2,2 giây. Ngăn xếp duy nhất chụp sau khi trang đã tải xong nên chưa cho biết kẹt ở đâu; không luồng nào của Lilikan đang chạy hay chờ khóa. Cùng chặng với b34, nên đo bằng cùng bộ mốc.
- **b33:** một lượt ở vòng trước còn sống tới trần 5.000 ms sau `before_exit`. Chưa tái hiện, chưa rõ nguyên nhân.

## Bất biến

1. **Theo Bất biến 1–4 của P-B52:** không nới hạn sản phẩm, không bỏ ca, bằng chứng trước rồi mới sửa, lỗi của Lilikan thì dừng và báo TL.
2. **Mốc của cửa sổ nào tính cho cửa sổ đó.** Mỗi mốc mang số thế hệ; tín hiệu của trang A cũ đến muộn không tính cho trang thay.
3. **Thiếu bằng chứng thì «chưa kết luận»**, không tính đạt và không lấy mẫu khác bù. Thay mẫu tối đa ba lần, hết lượt thì báo «thiếu bằng chứng».
4. **Hạn chờ 15 giây của bộ thử không đổi** khi chưa có phân bố đo: lượt xanh chậm nhất là 1.201,5 ms.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Cửa sổ thay không bắt đầu điều hướng, listener chứng minh được đã gắn trước | báo «chưa bắt đầu» |
| 2 | Điều hướng bắt đầu mà không kết thúc | báo «treo», kèm mốc cuối |
| 3 | WebView2 báo kết thúc mà Tauri không báo | báo «thiếu `Finished`» |
| 4 | Điều hướng kết thúc với trạng thái lỗi | báo kèm mã trạng thái, không coi là tải xong |
| 5 | Mốc của trang A cũ đến sau khi cài cửa sổ thay | không tính cho cửa sổ thay |
| 6 | Vắng mốc bắt đầu, không chứng minh được listener có trước | «chưa kết luận» |
| 7 | b33 thoát chậm, thiếu mốc của bộ ghi | «chưa kết luận», không tính đạt |

## Phạm vi sửa

`src-tauri/src/tests/`; `.github/workflows/kiem.yml` chỉ cho job lặp có điều kiện đã có. Cửa sổ thay dựng trong mã sản phẩm (`window_recovery/windows.rs`), bộ thử chỉ được gọi sau khi `build()` xong: đo thì chèn listener ở **nhánh tạm**, ghi cả thời điểm gắn, không gộp. Gắn ngay sau `build()` là **muộn**: Wry đã gọi `Navigate` trong lúc dựng (`wry-0.55.1/src/webview2/mod.rs` dòng 531). Trên nhánh tạm được dựng trang trống trước, gắn listener, rồi mới điều hướng tới trang thật; được thêm hàm COM tạm ở `src-tauri/src/webview2/lib.rs` với ngoại lệ `unsafe_code` ghi rõ lý do. Cách này đổi thứ tự khởi động, nên kèm một chuỗi đối chứng dùng cách dựng như sản phẩm.

## Hợp đồng

- **Bước 1, chẩn đoán b34 và b17:** cho mọi ca gọi `install` (5a, 5b, 5c, 5e, 5f, 5g) và cho cửa sổ A ban đầu của nhóm `b17` ghi trên cùng đồng hồ các mốc gắn listener, WebView2 bắt đầu và kết thúc điều hướng kèm trạng thái, `Finished` của Tauri, IPC của trang, lúc cha thấy marker. Chọn cách sửa theo mốc đầu tiên bị thiếu.
  - Lấy mốc điều hướng từ sự kiện gốc của WebView2: `NavigationStarting`, `NavigationCompleted` kèm `NavigationId`, `IsSuccess`, `WebErrorStatus` và số thế hệ cửa sổ. Không suy từ Tauri: Wry 0.55.1 phát `Started` từ `ContentLoading` và phát `Finished` cả khi điều hướng lỗi (`src/webview2/mod.rs` dòng 647–668).
  - Khi quá 15 giây, ghi thêm danh sách tiến trình `msedgewebview2.exe` con (số luồng, thời gian CPU) và ngăn xếp luồng giao diện, trước khi dọn tiến trình.
- **Giả thuyết cần loại trừ, chưa có bằng chứng ở Lilikan:** tiến trình con WebView2 treo khi nối Crashpad trên Windows Server 2025 (WebView2Feedback #5790, báo ở ô Tìm kiếm của Windows; bản đọc được ngày 04/11 chưa có xác nhận của Microsoft hay hạn vá).
- **Không nâng Tauri trong phiếu này.** Bản sửa `dataDirectory` bị bỏ qua (tauri #16054) nằm ở 2.13.0. Ở 2.11.6 trường này đặt trong `fixture.rs` không có tác dụng, nhưng thư mục WebView2 vẫn tách theo mã ứng dụng riêng của từng ca. Hệ quả: cửa sổ A đầu tiên dùng thư mục `{role}-webview`, còn **cửa sổ thay dùng một thư mục khác, chưa được làm ấm**. Ghi điều này vào bảng đo và đo riêng thời gian tạo controller của cửa sổ thay. Số đo chỉ ra cần nâng thì báo TL.
- **Bước 2, sửa** kèm một ca hồi quy tập trung cho đúng mốc đó.
- **Job lặp:** bỏ điều kiện tên nhánh `lam/P-B52-`, chỉ chạy với PR nháp có `[đo Windows]` ở tiêu đề; đi theo job Tauri (windows-latest) đã tách ở P-C22: cùng `RUSTUP_TOOLCHAIN` đã ghim và `cargo test --no-fail-fast -p lilikan`, không dùng bản Rust mới nhất.
- **Mốc của trang có số thế hệ:** `b17-test://checkpoint` mang thêm `generation`, và `a-replacement-page-ready` chỉ ghi khi khớp thế hệ hiện hành (Bất biến 2, ca 5). Ca cũ không gửi trường này vẫn chạy như trước.
- **b37** (marker `a-error`) tách sang [P-B93](P-B93-cong-bo-loi-trang-nguyen-tu.md), không chờ phiếu này.
- **b33:** hàm phân loại «thiếu `before_exit` thì chưa kết luận» (ca 7) tách riêng, kiểm bằng đầu vào dựng sẵn, luôn phải đạt dù có tái hiện hay không. Lỗi thật thì chỉ sửa khi tái hiện được; không tái hiện trong 30 lượt thì ghi số đo và báo TL.

## Miền hỗ trợ

MHT-04, MHT-05; tải của máy chạy CI Windows nằm trong miền của bộ thử, ngoài miền của sản phẩm.

**Ngoài miền:** lỗi của chính WebView2 mà app không can thiệp được (ghi số đo, báo TL); hai chặng P-B52 đang chẩn đoán (chờ cửa sổ A ban đầu, đường vào chỗ giữ bộ ghi).

## Tiến độ

- [x] Bộ phân loại mốc, số thế hệ của mốc trang, ca 7 của b33, job lặp
- [x] Chẩn đoán b34, b17: `StorSvc` trên máy ảo CI, tắt thì hết đỏ
- [x] Sửa: tắt `StorSvc` ở `quiet-windows` (Quyết định TL 30/12)
- [x] 30 lượt, Bàn giao

## Nghiệm thu

- [x] Bảy ca của Bảng ca đạt.
- [x] Bảng mốc của ca đỏ ở cửa sổ thay ở ít nhất một lượt đỏ và một lượt xanh, nêu mốc bị thiếu.
- [x] Ca hồi quy cho mốc đó đỏ trước khi sửa, xanh sau khi sửa.
  - Không có ca này. Nguyên nhân là dịch vụ của máy ảo CI, bộ thử không dựng lại được. [Quyết định TL 30/12](https://github.com/nguyenvanhoang0/Lilikan/pull/1275#issuecomment-8223122762) nhận hai chuỗi 30 lượt, bật và tắt dịch vụ, thay cho ca hồi quy.
- [x] 30 lượt liền không đỏ ở hai chặng của phiếu; mỗi lượt đỏ ở chặng khác có nhật ký giai đoạn và tên chặng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1275 đã duyệt Đạt.

## Không làm

Đổi hạn sản phẩm; tách job CI ([P-C22](P-C22-tach-job-tauri-windows-va-dem-goi-linux.md)); gỡ quy tắc tạm (TL làm khi đóng phiếu).

## Bàn giao

**Trạng thái: chờ duyệt.** Đã đọc 8/8, thêm `incident.rs`, `fixture.rs`, `process.rs`, `stack.rs`, `wait.rs` (phiếu sửa chính các tệp này).

**Nguyên nhân: dịch vụ `StorSvc` (Storage Service) của Windows trên máy ảo CI.** Ba chuỗi 30 lượt ở #1286:

| | Bật, `6bcff92f` | Tắt, `c872d12f` | Tắt, dựng cửa sổ như sản phẩm, `b656984e` |
|---|---|---|---|
| Lượt đỏ | 8 trên 30 | **0 trên 30** | **0 trên 30** |
| Tải trang trên 10 giây | 8 trên 988 | 0 trên 990 | không đo |
| Tải chậm nhất | 21,7 giây | 8,6 giây | không đo |
| `b33_native_close_latency` đỏ | 3 | 0 | 0 |

**Mốc của cửa sổ thay**, mili giây từ lúc gọi điều hướng, chuỗi `6bcff92f`:

| Mốc | Đỏ: lượt 30, `b89_05_late_mark_…` | Xanh: lượt 2, ca 5a |
|---|---|---|
| WebView2 bắt đầu | 1.558 | 119 |
| WebView2 xin trang | **19.849** | 493 |
| WebView2 kết thúc | 21.675 | 536 |
| Trang sẵn sàng | 21.682 | 546 |

Hạn của lượt đỏ là 16.569, nên lúc đó thiếu mốc xin trang.

**Đã sửa:** `quiet-windows` tắt thêm `StorSvc`, áp cho mọi job Windows; lỗi ở bước này chỉ cảnh báo. Không nới hạn chờ, không đổi sản phẩm.

**Giữ lại để đo lần sau:** `navigation.rs` phân loại ca 1–6 (`B89_NAVIGATION`), phép kiểm `before_exit` của ca 7, job lặp `[đo Windows]`. Đã gỡ phần ghi tải của máy; bản đó còn ở nhánh của #1286.

**CI thường đỏ hai lần khi `StorSvc` còn bật:**

- `b656984e`: `b17_an_external_vault_holder_still_produces_vault_locked`, `vault_open` không trả lời trong 15 giây, chưa tới lúc dựng WebView.
- `b466c0f0`: `b33_native_close_latency`, con sống quá 5.000 ms sau `before_exit`. Đây là đuôi thoát của phiếu, không gặp trong cả ba chuỗi.

**Còn mở:** đuôi thoát của b33 gặp lại khi dịch vụ đã tắt thì tách phiếu riêng ([TL 30/12](https://github.com/nguyenvanhoang0/Lilikan/pull/1275#issuecomment-8225835757)). Đóng #1286 sau khi #1275 gộp, giữ nhánh.

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 30/12):** PR #1275 đã gộp vào `main` qua PR ghép #1601. Quy tắc tạm cho nhóm ca Tauri Windows ở duyet-pr.md đã bỏ. #1286 đóng, giữ nhánh.
