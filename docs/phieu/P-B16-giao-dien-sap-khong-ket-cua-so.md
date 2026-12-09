# P-B16 · Giao diện sập không làm kẹt cửa sổ và kho

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N0, N13) · **Trạng thái** cho_duyet · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md), [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md), [P-C10](P-C10-ghi-bu-ket-cuc-lan-chay.md) (cùng chạm `diagnostics/`) · **Mở khóa** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md), [P-B21](P-B21-man-su-co-theo-a19.md), [P-B23](P-B23-khung-cua-so-rieng.md)

## Mục lục đọc

**10 mục · khoảng 6.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B16`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.2. Vòng ghi và quyền sửa › khối Bất biến kết phiên | 252–259 | 527 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 1 (07/12) | 83–112 | 727 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 3 (07/12) | 137–161 | 372 |
| 4 | `docs/phieu/P-B13-huy-dong-vo-hieu-yeu-cau-cho.md` | Bàn giao | 47–80 | 798 |
| 5 | `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` | 2. Lệnh Tauri | 27–57 | 990 |
| 6 | `app/src/lib/bridge/runtime.ts` | toàn tệp | 1–58 | 252 |
| 7 | `src-tauri/src/main.rs` | toàn tệp | 1–117 | 312 |
| 8 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | P-B16 · Giao diện sập không làm kẹt cửa sổ | 64–118 | 713 |
| 9 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | Tham số, chữ và quyết định cần chốt | 173–188 | 305 |
| 10 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | toàn tệp | 1–64 | 1.352 |

## Mục tiêu

Khi tiến trình WebView2 của Lilikan sập hoặc bị tắt, tác giả vẫn thoát được app và mở lại được kho, chỉ mất phần chưa qua nhịp lưu. Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12: tắt nhóm "WebView2 Manager" trong Task Manager làm cửa sổ đen, bấm X không đóng, tiến trình chính vẫn giữ khóa kho nên lần mở sau báo `vault.locked`.

## Nguyên nhân (đọc mã `main` 274fcaa)

- `app/src/lib/bridge/runtime.ts`: yêu cầu đóng chờ giao diện chốt phần đang sửa rồi mới hủy cửa sổ (17 §5.2, bất biến kết phiên). Giao diện đã chết thì không bao giờ trả lời, cửa sổ ở lại mãi.
- `src-tauri/src/main.rs`: không nghe sự kiện tiến trình WebView2 lỗi, không có đường đóng dự phòng phía Rust.
- Khóa kho (`fs2`, `n1_vault/storage/mod.rs`) đúng thiết kế: nhả khi tiến trình chính chết. Không sửa.

## Bất biến

Thiết kế: canvas A19 mục 2 (chốt 09/12). Tham số `[cua_so]` ở `tham_so_mac_dinh.toml`; dưới đây ghi giá trị mặc định để làm ví dụ, mã đọc từ tham số. "Đã nhận" là tin giao diện gửi adapter ngay khi nhận yêu cầu đóng, trước khi lưu.

1. **Hạn chờ là hạn "đã nhận", không phải hạn lưu xong.** Giao diện còn sống thì gửi "đã nhận" trước mọi việc lưu; sau đó adapter chờ cổng kết phiên tới khi xong, không giới hạn. Nhưng **mỗi yêu cầu đóng mới sau khi lượt trước đã được nhận** (Alt+F4 lần nữa, X, đóng từ thanh tác vụ) mở một hạn "đã nhận" mới; giao diện còn sống thì nhận lại ngay và lưu tiếp, giao diện treo thì hết hạn đóng dự phòng như bất biến 2 (quyết định 09/12, duyệt vòng 1 #119 C1). Ví dụ: yêu cầu đóng ở 0 ms, "đã nhận" ở 40 ms, lưu xong ở 8.000 ms → cửa sổ hủy ở khoảng 8.000 ms, kết cục `clean`; không có đóng dự phòng. Ví dụ treo: "đã nhận" ở 40 ms rồi giao diện treo, Alt+F4 lúc 8.000 ms → hạn mới tới 11.000 ms → 11.000 ms đóng dự phòng, `forced_close` (ca 12).
2. **Không có "đã nhận" thì đóng dự phòng đúng hạn.** Không nhận được "đã nhận" sau `xac_nhan_dong_toi_da` (3.000 ms) kể từ yêu cầu đóng → adapter ẩn cửa sổ, ghi kết cục lần chạy `forced_close` (`Recorder::finish`, mã có sẵn trong `run_outcome`), hủy cửa sổ, thoát tiến trình; khóa kho nhả theo tiến trình. Từ lúc chuyển sang đóng dự phòng, chỉ adapter quyết định thoát: "đã nhận" tới muộn bị bỏ qua, giao diện không được tự hủy cửa sổ; thoát khi bộ ghi xác nhận hoặc hết hạn chung 500 ms (ca 13, duyệt vòng 1 #119 C2). Ví dụ: giao diện treo, yêu cầu đóng ở 0 → ở 2.999 ms cửa sổ còn; ở 3.000 ms cửa sổ ẩn; mở lại ngay thì `vault_open` thành công, không gặp `vault.locked`.
3. **Tự tải lại có giới hạn theo tiến trình.** Bộ đếm tính **lần dựng lại giao diện**, không tính sự kiện sập: mỗi lần thử dựng lại (tải lại trang hoặc tạo WebView thay thế), thành hay hỏng, đều là một lượt (quyết định 09/12, câu hỏi duyệt vòng 1 #119). Lượt thứ k ≤ `tai_lai_giao_dien_toi_da` (2) thì dựng lại ngay, không hỏi; hết lượt thì không dựng lại, mở thông báo sự cố "Giao diện Lilikan gặp lỗi lặp lại" (ở phiếu này là hộp thoại Windows, A19 hình 2c bên phải; [P-B21](P-B21-man-su-co-theo-a19.md) thay bằng cửa sổ sự cố). Bộ đếm sống trong tiến trình, mở app mới về 0. Ví dụ: sập lúc 10:00 và 10:05 → hai lần tải lại; sập lúc 10:07 → hộp sự cố; Thoát Lilikan → kết cục `crash`; Mở lại một lần nữa → tải lại (đếm thành 4, lần sập sau lại hiện hộp). Ví dụ dựng hỏng: sập lúc 10:00 → tạo WebView thay thế hỏng (lượt 1) → thử lại hỏng (lượt 2) → hộp sự cố; một sự kiện sập mà ra hộp là đúng (ca 14).
4. **Mọi đường đóng khi giao diện chết đều có hạn.** Alt+F4, chuột phải nút thanh tác vụ › Đóng cửa sổ, nút X của khung Windows đều là yêu cầu đóng và đi qua bất biến 2. Ví dụ: WebView2 đã sập, chưa kịp tải lại, tác giả bấm Alt+F4 → 3.000 ms sau tiến trình thoát.
5. **Sự cố đọc được, không đổi dữ liệu.** `cfg_incident_get` (lệnh mới, `lenh_nen_v0.toml`) trả cho lần tải trang hiện tại: trang có phải được tải lại sau sập không và đây là lần thứ mấy; kết cục lần chạy trước của máy. Chỉ đọc. Ví dụ: sau ca bất biến 2, lần mở sau trả kết cục trước `forced_close`; sau lần tải lại thứ nhất trả `reloaded = 1`; lần chạy bình thường trả `reloaded = 0`, kết cục trước `clean`.
6. **Không mất phần đã lưu bền, không gửi lại từ trang chết.** Sau sập và tải lại, nội dung Doc là revision bền mới nhất; lượt lưu đang chờ trong trang chết không được gửi lại bởi trang mới. Ví dụ: r7 bền, r8 đang gửi khi sập (lõi chưa nhận) → trang mới mở r7, phần gõ của r8 mất (chấp nhận, như A19 hình 2b).

## Bảng ca

Giả lập giao diện không trả lời bằng cách giữ tin "đã nhận" (đồng hồ thử của [P-A14](P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md) phía Rust, [P-B19](P-B19-dong-ho-va-giu-lenh-cho-bo-thu-giao-dien.md) phía giao diện); giả lập WebView2 sập bằng sự kiện lỗi tiến trình gửi vào bộ xử lý của adapter.

| # | Sự kiện × điểm ngắt × thứ tự | Kết quả bắt buộc |
|---|---|---|
| 1 | Yêu cầu đóng; "đã nhận" ở 40 ms; lưu giữ tới 8.000 ms | Không đóng dự phòng; hủy sau lưu xong; kết cục `clean` |
| 2 | Yêu cầu đóng; giữ "đã nhận" mãi | 2.999 ms còn cửa sổ; 3.000 ms ẩn, `forced_close`, thoát; khóa kho nhả |
| 3 | Yêu cầu đóng; "đã nhận" về ở 2.999 ms | Đi đường thường như ca 1, không đóng dự phòng |
| 4 | Yêu cầu đóng thứ hai trong lúc đang chờ "đã nhận" | Một bộ hẹn giờ duy nhất, tính từ yêu cầu đầu |
| 5 | WebView2 sập lần 1, rồi lần 2 | Hai lần tải lại; `cfg_incident_get` trả `reloaded` 1 rồi 2 |
| 6 | Sập lần 3 | Không tải lại; hộp sự cố; Thoát → kết cục `crash`, tiến trình thoát |
| 7 | Sập khi có lượt lưu đang gửi (r8), r7 bền | Trang mới mở r7; nhật ký lệnh không có `ed_doc_save` của r8 từ trang mới |
| 8 | Lần mở sau ca 2 | `cfg_incident_get` trả kết cục trước `forced_close` |
| 9 | WebView2 đã sập, Alt+F4 trước khi tải lại xong | Như ca 2 |
| 10 | Như ca 2, hàng đợi chẩn đoán đầy, bộ ghi không xác nhận | 3.000 ms ẩn cửa sổ; thoát ở 3.500 ms (sau `cho_ghi_ket_cuc_toi_da`); lần mở sau kết cục trước là `unknown` (ghi bù P-C10), kho mở được |
| 11 | Như ca 2, hàng đầy lúc 3.000 ms, có chỗ lúc 3.020 ms, bộ ghi xác nhận lúc 3.040 ms | Thoát ở khoảng 3.040 ms; lần mở sau kết cục trước là `forced_close` |
| 12 | Yêu cầu đóng ở 0; "đã nhận" ở 40 ms; giữ lưu, giao diện không trả lời nữa; yêu cầu đóng thứ hai ở 8.000 ms | Hạn mới: 10.999 ms còn cửa sổ; 11.000 ms đóng dự phòng, `forced_close`, khóa kho nhả |
| 13 | Như ca 2; "đã nhận" muộn ở 3.100 ms, lưu thành công; giữ xác nhận của bộ ghi | Giao diện không hủy cửa sổ; tiến trình còn sống tới khi bộ ghi xác nhận hoặc 3.500 ms; kết cục `forced_close` (hoặc `unknown` nếu hết hạn) |
| 14 | Sập một lần; tạo WebView thay thế hỏng hai lần | Hai lượt dựng lại; hộp sự cố; không có lượt dựng thứ ba |

## Phạm vi sửa

`src-tauri/src/`, `app/src/lib/bridge/`, `app/src/lib/workspace/`, `app/tests/`; trong `crates/lilikan-core/src/foundation/n6_framework/diagnostics/`: hàm đọc kết cục lần chạy trước và đường kết thúc có chờ xác nhận trong hạn (quyết định 09/12); tệp sinh trong `app/src/lib/types/gen/`, `app/src/lib/bridge/gen/`. Chữ hộp sự cố gốc: khóa `incident.ui_crash_repeated.*` TL đã thêm vào `app/src/lib/i18n/vi.json` (09/12); adapter đọc chữ từ tệp này, không viết chuỗi trong Rust, không sửa tệp này. Tham số đã có trong `[cua_so]`.

## Hợp đồng

Một lệnh mới: `cfg_incident_get` (query, đã thêm vào `lenh_nen_v0.toml` 09/12). Đóng dự phòng và tải lại giao diện nằm trong adapter Tauri; tin "đã nhận" là sự kiện nội bộ adapter–giao diện, không phải lệnh.

## Dữ liệu

Không ghi bảng mới. Kết cục `forced_close` và `crash` ghi qua `Recorder::finish` có sẵn. Phần đã lưu bền giữ nguyên; điểm Viết tiếp là điểm đã ghi gần nhất.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; tiến trình WebView2 sập, bị tắt hoặc không trả lời yêu cầu đóng; tiến trình chính còn sống.
- Ngoài miền: tiến trình chính bị tắt (đã có ở P-B10 ca Người kiểm 2); tiến trình chính treo hẳn (A19 mục 3, để sau); máy chưa cài hoặc hỏng hẳn WebView2 lúc khởi động (câu hỏi đợt 2).

## Quyết định của TL (09/12, theo canvas A19)

- **Không phải phiếu UI/UX** (quyết định 09/12): chữ của hộp thoại TL đã thêm sẵn vào `vi.json` (khóa `incident.ui_crash_repeated.*`, chép đúng A19); phiếu chỉ đọc khóa, không đổi chữ, không vẽ màn. Tài khoản nào cũng nhận.

- Hạn chờ: `[cua_so] xac_nhan_dong_toi_da` = 3.000 ms, là hạn "đã nhận" (bất biến 1, 2).
- **Ghi kết cục khi thoát dự phòng hoặc sau sập (duyệt kế hoạch #119, 09/12): cố ghi trong hạn, quá hạn thì thôi.** Đường thoát `forced_close` và `crash` có **một hạn chung** `[chan_doan] cho_ghi_ket_cuc_toi_da` (500 ms) tính từ lúc bắt đầu gửi kết cục; trong hạn đó, hàng đợi đầy thì tiếp tục chờ chỗ rồi gửi, gửi được thì chờ bộ ghi xác nhận đã ghi bền. Có xác nhận thì thoát ngay; hết hạn ở bất kỳ bước nào thì thoát, không chờ thêm (quyết định 09/12, duyệt kế hoạch vòng 2 #119). Kết cục bị bỏ không mất dữ liệu của tác giả: lần mở sau P-C10 ghi bù `unknown`. Ví dụ: hàng trống, xác nhận sau 20 ms → `forced_close`, thoát ở khoảng 3.020 ms; hàng đầy lúc 3.000 ms, có chỗ lúc 3.020 ms, xác nhận lúc 3.040 ms → `forced_close`, thoát ở khoảng 3.040 ms (ca 11); hàng đầy suốt hạn → thoát ở 3.500 ms, lần sau `unknown` (ca 10). Đường đóng thường (`clean`) giữ nguyên như P-C10.
- **Duyệt vòng 1 #119 (09/12):** yêu cầu đóng mới sau lượt đã nhận mở hạn mới (bất biến 1, ca 12); từ lúc đóng dự phòng chỉ adapter quyết định thoát (bất biến 2, ca 13); bộ đếm tính lần dựng lại giao diện, gồm cả tạo WebView thay thế hỏng (bất biến 3, ca 14).
- **Duyệt vòng 2 #119 (09/12), cách kiểm ca 2, 10, 11:** kết cục và hạn chung 500 ms phải đi qua `Recorder` thật: giữ hàng đợi hoặc giữ xác nhận ở chính bộ ghi, không dùng móc thử bỏ qua `finish_incident`. Mốc "ẩn ở 3.000 ms" kiểm ở mức đơn vị (`Lifecycle` hết hạn ở 3.000 ms thì ra lệnh ẩn; 2.999 ms thì chưa); ca tích hợp chỉ cần kiểm lệnh ẩn được gọi trước khi chờ bộ ghi, tiến trình còn sống trong lúc chờ và thời điểm thoát (3.040 ms, 3.500 ms). Không cần lớp bọc để đo `hide()` trên MockRuntime.
- **Tệp sinh:** kiểu TS do `cargo test` sinh cho `cfg_incident_get` (`app/src/lib/types/gen/`, `app/src/lib/bridge/gen/`) commit cùng PR, không tính là ngoài phạm vi ([phien-code.md](../quy-trinh/phien-code.md) §4).
- Tự tải lại ngay, không hỏi; tối đa `[cua_so] tai_lai_giao_dien_toi_da` = 2 lần mỗi tiến trình; lần thứ 3 mở thông báo sự cố.
- Màn tác giả thấy (A19 hình 2a–2d, cửa sổ sự cố WebView riêng) tách sang [P-B21](P-B21-man-su-co-theo-a19.md). Phiếu này chỉ làm hộp thoại Windows dự phòng cho lần sập thứ 3, đủ để thoát.
- Chữ "Đang lưu trước khi đóng…" nằm trên dải khung riêng: thuộc [P-B23](P-B23-khung-cua-so-rieng.md).

## Tiến độ

- [x] Viết ca đỏ: giả lập giao diện không trả lời yêu cầu đóng (bridge Tauri mô phỏng như ca Node của P-B10 vòng 2)
- [x] Đóng dự phòng phía Rust: quá hạn chờ thì hủy cửa sổ và thoát, nhả khóa kho
- [x] Nghe sự kiện tiến trình WebView2 lỗi, tải lại giao diện tối đa 2 lần, lần 3 hộp sự cố gốc
- [x] `cfg_incident_get`
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Ca: giao diện không trả lời yêu cầu đóng, sau hạn chờ cửa sổ bị hủy và tiến trình thoát
- [x] Ca: giao diện trả lời trong hạn, các ca kết phiên của P-B10 (B10-1 đến B10-10) và P-B13 vẫn đạt
- [ ] **Người kiểm:** trên Windows tắt nhóm "WebView2 Manager" giữa lúc gõ: app không còn cửa sổ đen kẹt; mở lại (hoặc tự tải lại) vào đúng Chương, chỉ mất phần chưa qua nhịp lưu (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi khóa kho, vòng lưu. Màn 2a–2d và cửa sổ sự cố: [P-B21](P-B21-man-su-co-theo-a19.md). Khung riêng: [P-B23](P-B23-khung-cua-so-rieng.md). Mở lần hai khi kho đang mở: [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md).

## Bàn giao

- **Đã đọc:** 6/6 mục bước + 10/10 mục phiếu.
- **Đọc thêm:** Bất biến, Bảng ca và Quyết định của TL sau #124 để đối chiếu ca 12–14. Tra cổng đóng Tauri, bộ ghi N6 và móc thử P-B19 để kiểm thứ tự thoát và gửi IPC.
- **Đã xong:** lượt đóng sau ACK có hạn riêng, lượt chồng khi đang chờ giữ hạn đầu. Adapter kiểm mã lượt trước khi hủy và giữ quyền thoát khi đóng dự phòng. Mỗi lượt dựng tự động thành hay hỏng dùng một suất. Node kiểm bridge, Tauri MockRuntime kiểm IPC và tiến trình con, Chromium kiểm sập renderer khi IPC lưu đang bị giữ.
- **Kiểm:** `cargo test -p lilikan b16_a_new_close_after_acknowledgement` đỏ trên mã trước sửa vì lượt hai trả `None`. `node --test --test-name-pattern=B16-13 src/lib/workspace/writing-session.test.js` đỏ vì bridge gọi hủy trực tiếp. Ca 4 ở `01c897b` nhận cả hai yêu cầu nhưng tiến trình còn giữ kho khi đến hạn đầu. Đường thoát cũ xếp hàng sang luồng UI và làm ca 10 đỏ ở phép so thời điểm thoát. Các ca trên đạt sau sửa. Rust 426 đạt, Node 37/37, Playwright 139/139. Kiểm tĩnh Windows GNU, kiểu, lint, định dạng và các bộ kiểm Python đạt.
- **Còn mở:** ca Người kiểm trên Windows thật. Ca 10–11 dùng điểm giữ ở ranh giới bộ ghi trong thử tích hợp. Bộ thử lõi kiểm hàng đợi và xác nhận thật cùng hạn. CI theo dõi trên PR.
- **Tiêu hao:** 5 phiên làm phiếu. Chưa có số đo hạn mức 5 giờ và ngữ cảnh cao nhất.

### Câu hỏi cho chủ dự án

Áp dụng quy tắc mới của #124: sau hai lượt dựng tự động, lượt dựng tay tiếp theo báo `reloaded = 3`. Ví dụ còn ghi 4, cần đồng bộ câu chữ nếu giữ quy tắc đếm lượt thực.
