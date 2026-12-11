# P-B17 · Mở Lilikan lần hai đưa cửa sổ đang mở lên trước

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N13) · **Trạng thái** dang_lam · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md); **Mở khóa** [P-B22](P-B22-man-chua-mo-kho-theo-a19.md) (màn 4b dùng câu `vault.locked` mới)

## Mục lục đọc

**7 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B17`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | Mở tài liệu và Viết tiếp | 260–281 | 701 |
| 2 | `docs/phieu/P-A09-mo-kho-va-viet-tiep.md` | Hợp đồng | 22–25 | 66 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Bàn giao › khối B05-R3. | 68–68 | 77 |
| 4 | `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` | 2. Lệnh Tauri | 27–57 | 990 |
| 5 | `src-tauri/src/main.rs` | toàn tệp | 1–136 | 373 |
| 6 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | P-B17 · Mở Lilikan lần hai | 119–146 | 482 |
| 7 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 33–43 | 741 |

## Mục tiêu

Tác giả mở Lilikan khi một tiến trình Lilikan đang chạy thì thấy cửa sổ đang có được đưa lên trước, không có cửa sổ thứ hai chỉ để báo "Kho đang mở ở một cửa sổ Lilikan khác". Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12 (lần chạy thứ hai chỉ có mốc `first_window`, màn Chưa mở kho với `vault.locked`).

## Bất biến

Thiết kế: canvas A19 mục 3 (chốt 09/12). Dùng plugin single-instance của Tauri. "Tiến trình cũ" là tiến trình Lilikan đang chạy của cùng người dùng Windows.

1. **Lần mở thứ hai không tạo cửa sổ.** Có tiến trình cũ thì lần mở thứ hai báo cho nó rồi thoát, không tạo cửa sổ, không mở kho, không ghi lần chạy chẩn đoán có mốc `first_window`. Ví dụ: mở lần hai từ lối tắt → số cửa sổ Lilikan vẫn là 1; `diagnostics.sqlite3` không thêm dòng phiên.
2. **Cửa sổ cũ lên trước, giữ đúng trạng thái.** Tiến trình cũ khôi phục cửa sổ nếu đang ẩn (về đúng kích thước, vị trí; đang phóng to thì vẫn phóng to), giữ chế độ (Tập trung, toàn màn hình) và đưa lên trước. Windows không cho lên trước thì nút thanh tác vụ nháy, đó là kết quả đúng. Ví dụ: cửa sổ phóng to rồi ẩn → mở lần hai → cửa sổ hiện lại phóng to.
3. **Không cắt ngang việc đóng.** Cửa sổ cũ đang qua cổng kết phiên thì vẫn đóng như cũ; lần mở thứ hai chỉ đưa nó lên trước. Đang có hộp xác nhận đóng (P-B10) thì focus về hộp. Ví dụ: đang lưu trước khi đóng 5 giây, mở lần hai ở giây 2 → cửa sổ lên trước, tới giây 5 đóng, không còn tiến trình nào.
4. **Cửa sổ cũ kẹt thì báo, có hạn.** Tiến trình cũ hỏi giao diện còn sống; không có trả lời sau `[cua_so] hoi_giao_dien_toi_da` (3.000 ms) thì mở thông báo "Lilikan đang mở nhưng không phản hồi" với hai lựa chọn Đợi thêm (mặc định) và Mở lại giao diện (A19 hình 3a; ở phiếu này là hộp thoại Windows, [P-B21](P-B21-man-su-co-theo-a19.md) thay bằng cửa sổ sự cố). Mở lại giao diện tải lại trang theo đường của P-B16 nhưng không tính vào bộ đếm sập. Ví dụ: giao diện treo, mở lần hai ở 0 → ở 2.999 ms chưa có hộp; ở 3.000 ms hộp hiện; chọn Đợi thêm → không đổi gì.
5. **`vault.locked` chỉ còn cho chương trình khác.** Không có tiến trình Lilikan cũ mà kho vẫn bị giữ (Lilikan của người dùng Windows khác, công cụ đồng bộ) thì `vault_open` trả `vault.locked`; câu hiện là "Kho đang bị một chương trình khác giữ." (`loi.vault.locked`, TL đã sửa 09/12).

## Bảng ca

| # | Cửa sổ cũ đang | Kết quả bắt buộc |
|---|---|---|
| 1 | Bình thường | Không cửa sổ mới, lần mở thứ hai thoát; cửa sổ cũ lên trước (bất biến 1, 2) |
| 2 | Ẩn xuống thanh tác vụ, trước đó phóng to | Khôi phục phóng to, lên trước |
| 3 | Đang qua cổng kết phiên | Lên trước; việc đóng không bị hủy, đóng xong không còn tiến trình |
| 4 | Kẹt (giữ trả lời của giao diện) | 2.999 ms chưa yêu cầu hộp; 3.000 ms yêu cầu một hộp. Đợi thêm giữ trang; Mở lại giao diện tải lại trang và giữ bộ đếm sập của P-B16. Lượt mở đến trong lúc chờ dùng chung hạn của lượt đầu |
| 5 | Không có tiến trình cũ, kho bị chương trình khác giữ | `vault.locked`, câu mới |
| 6 | Bình thường; hai lần mở thứ hai cách nhau 200 ms | Vẫn một cửa sổ; không hộp nào |

Ca bắt buộc (09/12, sau duyệt vòng 1 #113): tiến trình thứ hai thoát trước khi khởi động bộ ghi chẩn đoán; `diagnostics.sqlite3` không có dòng `diag_runs` của nó và dòng của tiến trình đầu vẫn `outcome` trống. Khi P-B17 gộp, bỏ dòng ngoài miền "hai tiến trình Lilikan chạy chồng lấn" ở P-C10.

## Phạm vi sửa

`src-tauri/`, `app/src/app/` (chỉ nối focus về hộp xác nhận đóng đã có, không đổi hiển thị), `app/tests/`. Chữ: khóa `loi.vault.locked` (câu mới) và `incident.ui_not_responding.*` TL đã thêm vào `vi.json` (09/12); không sửa tệp này.

## Hợp đồng

Không thêm lệnh. Giữ `vault.locked` cho trường hợp kho bị chương trình khác giữ; mô tả trong `loi.toml` đã sửa 09/12. Thêm phụ thuộc `tauri-plugin-single-instance` vào `src-tauri/Cargo.toml` (ghi lý do trong PR).

## Dữ liệu

Không ghi bảng.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; một người dùng Windows, một bản cài.
- Ngoài miền: nhiều người dùng Windows cùng mở một thư mục kho; kho trên ổ mạng; tiến trình chính cũ treo hẳn (lần mở thứ hai không nhận được trả lời, A19 mục 3, để sau); mở lần hai kèm đường dẫn kho khác (luồng F7, để sau).

## Quyết định của TL (09/12, theo canvas A19)

- **Không phải phiếu UI/UX** (quyết định 09/12): chữ của hộp thoại TL đã thêm sẵn vào `vi.json` (khóa `loi.vault.locked`, `incident.ui_not_responding.*`, chép đúng A19); phiếu chỉ đọc khóa, không đổi chữ, không vẽ màn. Tài khoản nào cũng nhận.

- Plugin single-instance của Tauri (đưa cửa sổ lên trước và chuyển tham số có sẵn; khóa tệp kho chỉ biết "bị giữ", không biết ai giữ).
- Cửa sổ cũ kẹt: bất biến 4, hạn `[cua_so] hoi_giao_dien_toi_da` = 3.000 ms, nút mặc định Đợi thêm vì Mở lại giao diện làm mất phần chưa lưu.
- Màn 4b "Kho đang bị giữ" vẽ ở [P-B22](P-B22-man-chua-mo-kho-theo-a19.md); phiếu này chỉ sửa câu báo.

### Quyết định áp dụng từ 11/12

Ca 4 giữ lần mở thứ hai qua tiến trình thật và điểm ngắt phản hồi WebView. CI thay hàm hiện hộp thoại để chọn Đợi thêm và Mở lại giao diện qua callback của adapter. Người kiểm bấm hộp thoại thật trên Windows. Lượt mở thứ ba đến khi đang chờ dùng chung hạn của lượt đầu và một hộp. [Kế hoạch 10–14/12](../phat-trien/Lilikan-Ke-hoach-10-14-12.md#quyết-định-áp-dụng-mặc-định)

## Tiến độ

- [x] Viết ca: lần mở thứ hai khi đã có tiến trình chạy
- [x] Đưa cửa sổ cũ lên trước, lần mở thứ hai thoát không mở cửa sổ
- [x] Ghi Bàn giao

## Nghiệm thu

- [ ] **Người kiểm:** trên Windows mở Lilikan, rồi mở lần nữa từ lối tắt: cửa sổ cũ lên trước, không có cửa sổ thứ hai, `diagnostics.sqlite3` không có lần chạy mới chỉ có `first_window` (chờ người kiểm)
- [ ] **Người kiểm, ca 4:** khi WebView kẹt, mở Lilikan lần nữa. Kiểm hộp thoại thật, Đợi thêm là nút mặc định, Đợi thêm giữ trang và Mở lại giao diện tải lại trang.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không mở nhiều cửa sổ cho cùng một kho (bước 10, khung phụ).

## Bàn giao

- **Đã đọc** 12/12 mục Bắt đầu, 5/5 mục Tiếp tục, 7/7 mục phiếu và hai mục Rust/TypeScript. Đọc thêm danh sách tự duyệt L3, khung Bàn giao, sổ sở hữu, mẫu PR, đoạn mã bộ ghi và quyết định #113 để chốt phạm vi và ca thử.
- **Đã xong** Mã `8ea696c`. Plugin nhận lần mở thứ hai trước setup. Windows CI xác nhận A đã mở kho và giữ dòng `diag_runs.outcome = NULL`, B thoát, kích hoạt đúng cửa sổ và giữ trạng thái phóng to. Ca đóng dùng báo nhận thật và giữ phản hồi `session_end` qua lượt mở B ở giây 2, rồi nhả ở giây 5. Ca 4 dùng B thật, giữ phản hồi WebView và kiểm biên 2.999/3.000 ms từ tín hiệu nhận B. Khi nhiều lượt mở cùng chờ phản hồi, chúng dùng chung hạn đầu tiên và một hộp thoại.
- **Kiểm** Rust Linux 428 ca, Playwright 141 ca, Svelte, lint, định dạng, SQLite, hợp đồng và các `check_*.py` đạt. Windows đạt ca 1, 2, 3, 5, 6. Ca 4 qua hai mốc thời gian. Bộ kiểm Windows hết hạn tại bước tìm nút **Đợi thêm**. Job giao diện Windows còn đỏ ở bộ thử P-B19 đã lỗi trên bản trước khi thêm mã P-B17. [CI](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48309345490)
- **Còn mở** Dừng ở lượt thứ ba của cùng nhóm lỗi tự động hóa hộp thoại. Cần xác nhận hai lựa chọn và tải lại giữ số đếm sập qua luồng native. Ca Người kiểm còn chờ. Ghi chú ngoài miền của P-C10 cần cập nhật khi P-B17 gộp.
- **Tiêu hao** 2 phiên. Môi trường thiếu số đo % hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Chuẩn nghiệm thu ca 4 trên CI có cần thao tác trực tiếp với nút TaskDialog qua UI Automation, hay có thể kiểm quyết định của adapter bằng điểm ngắt và giao thao tác hộp thoại thật cho Người kiểm?
