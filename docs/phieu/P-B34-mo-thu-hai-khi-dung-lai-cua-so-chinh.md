# P-B34 · Lượt mở thứ hai đến lúc P-B16 dựng lại cửa sổ chính vẫn có hạn 3 giây

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N13) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) · **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B34`; không mở cả tệp. Đọc đủ 5/5 mục trước khi viết kế hoạch, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md` | Bất biến | 24–34 | 483 |
| 2 | `docs/phieu/P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md` | Bảng ca | 35–53 | 639 |
| 3 | `src-tauri/src/window_recovery/activation.rs` | dòng 172–275 | 172–275 | 332 |
| 4 | `src-tauri/src/window_recovery/windows.rs` | dòng 304–378 | 304–378 | 216 |
| 5 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 33–43 | 741 |

## Mục tiêu

Lượt mở thứ hai (B) đến lúc P-B16 đang dựng lại cửa sổ chính (cửa sổ cũ đã bị hủy, cửa sổ thay thế chưa có) không còn bị bỏ rơi: lượt được giữ, hạn tuyệt đối 3.000 ms tính từ lúc nhận B, và khi cửa sổ thay thế có thì A lên trước hoặc nháy thanh tác vụ, hạn của B vẫn chạy.

**Căn cứ.** Duyệt vòng 4 của [PR #127](https://github.com/nguyenvanhoang0/Lilikan/pull/127): `activate_existing` chỉ bắt đầu hạn khi `can_probe_on_activation()`, còn đường `recreate` (`windows.rs`) gọi `replacement_finished(true)` mà không nối lại lượt đang giữ. Cả bốn vòng của P-B17 tìm ra bốn lỗ khác nhau của cùng vòng đời kích hoạt (1a, 3a, chờ READY, dựng lại cửa sổ). Gốc chung: "cửa sổ chính có thể dùng" chưa là một mốc dùng chung cho khởi động và dựng lại. Phiếu này làm mốc đó, không vá thêm một nhánh riêng.

## Bất biến

Dùng lại thuật ngữ của P-B17: A là tiến trình cũ, B là lần mở thứ hai, hạn T là 3.000 ms tính từ lúc A nhận B.

1. **Một mốc "cửa sổ chính có thể dùng".** Khi cửa sổ native chính được cài (lúc khởi động hoặc là cửa sổ thay thế của P-B16), cùng một hàm nối lại lượt đang giữ. Không có đường thứ hai. Ví dụ: B đến ở 0 ms lúc khởi động, cửa sổ có ở 700 ms; B đến ở 0 ms lúc dựng lại, cửa sổ thay có ở 700 ms → cùng đường, cùng kết quả.
2. **Hạn gắn với lúc nhận B, không với cửa sổ.** Cửa sổ thay thế có sau B+X ms thì phần hạn còn lại là 3.000 − X ms; không tính lại từ 3.000. Nếu đã qua 3.000 ms thì xử lý hết hạn đúng một lần ngay khi cửa sổ có. B và C đến trong lúc cửa sổ vắng dùng chung hạn của B.
3. **READY và ping gắn với từng cửa sổ.** READY của cửa sổ đã bị hủy không mở đường gửi ping cho cửa sổ thay thế; ping chỉ gửi tới cửa sổ hiện tại sau READY của chính nó. Lúc cửa sổ vắng không gửi ping nào. Ví dụ: READY của cửa sổ cũ đến trễ ở B+300 ms, cửa sổ thay có ở B+700 ms → 0 ping trong khoảng này; ping đầu tiên chỉ sau READY của cửa sổ thay.
4. **Dựng lại thất bại thì lượt giữ bị hủy.** Khi P-B16 chuyển sang hộp sự cố Windows (`replacement_failed`), lượt đang giữ của P-B17 bị bỏ, không hẹn thêm hộp thứ hai. Hộp của P-B16 là hộp duy nhất.
5. **Giữ nguyên các bất biến của P-B17** (1–5), đặc biệt: ACK đóng hợp lệ hủy lượt thăm dò và hộp chờ; READY hay ACK ping đến sau hạn không khởi động lại lượt cũ hay cộng thêm thời gian.

## Bảng ca

| # | Tình huống (cửa sổ chính đang được P-B16 dựng lại) | Kết quả bắt buộc |
|---|---|---|
| 5a | B ở T=0; cửa sổ thay có ở T+500; READY ở T+2.000; ACK ping ở T+2.500 | Cửa sổ có thì A lên trước hoặc nháy thanh tác vụ; một ping sau READY; 0 hộp ở T+3.000 |
| 5b | Như 5a nhưng ACK ping bị giữ qua T+3.000 | Ở T+2.999 có 0 yêu cầu hộp, ở T+3.000 có đúng 1 (hạn không tính lại từ lúc cửa sổ có) |
| 5c | B ở T=0; cửa sổ thay chỉ có ở T+3.100 | Khi cửa sổ có: lên trước hoặc nháy, xử lý hết hạn đúng một lần, đúng một hộp |
| 5d | B ở T=0; dựng lại thất bại ở T+1.000 (P-B16 `replacement_failed`) | Lượt của P-B17 bị hủy; 0 hộp từ P-B17; hộp sự cố của P-B16 giữ nguyên |
| 5e | B ở T=0, C ở T+200 trong lúc cửa sổ vắng | Một hạn chung tính từ B; ở T+2.999 có 0 hộp, T+3.000 đúng 1 |
| 5f | READY của cửa sổ cũ đến ở T+300, cửa sổ thay có ở T+700 | 0 ping từ T+300 tới khi cửa sổ thay gửi READY của nó |
| 5g | ACK đóng đến ở T+1.500 sau khi cửa sổ thay có | Hủy lượt thăm dò và hộp chờ (như 3a): 0 hộp, 0 lần tải lại |
| 5h | Hồi quy | Ca 1, 1a, 2, 3, 3a, 4, 4a–4d, 5, 6 của P-B17 vẫn đạt |

Mỗi ô từ 5a đến 5g có ca đỏ trên mã của P-B17 trước khi sửa; riêng 5g đỏ nếu bỏ hủy khi dựng lại. 5h là ca hồi quy.

## Phạm vi sửa

`src-tauri/src/window_recovery/` (`activation.rs`, `windows.rs`, và `src-tauri/src/window_recovery.rs` nếu cần), `src-tauri/src/tests/` cho ca fixture dựng lại cửa sổ. Chủ dự án cho phép sửa `app/src/app/window-activation.ts` để gửi định danh vòng đời trong READY nội bộ. Không chạm hợp đồng lệnh, SQL.

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-06; một người dùng Windows, một bản cài; lượt mở thứ hai trong lúc P-B16 dựng lại cửa sổ chính, với vòng lặp native phản hồi.
- Ngoài miền: nhiều người dùng Windows; tiến trình chính cũ treo hẳn; WebView2 thoát lần nữa trong lúc đang dựng lại (đã thuộc bộ đếm sập của P-B16).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch trên PR nháp): bất biến nói lại kèm ví dụ số, ca đỏ cho từng ô của Bảng ca
- [x] Ca đỏ 5a–5g trên mã của P-B17
- [x] Mốc "cửa sổ chính có thể dùng" dùng chung cho khởi động và dựng lại; ca đạt
- [x] Bàn giao

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | Bảng ca 5a–5g trên fixture Windows | Đạt, đã đỏ trước khi sửa |
| 2 | Bảng ca 5h | Vẫn xanh |

- [ ] **Người kiểm:** trên Windows, mở Lilikan lần hai lúc WebView2 vừa thoát (tắt tiến trình `msedgewebview2.exe` của Lilikan rồi mở lại ngay); cửa sổ thay thế hiện lại, không có hộp sự cố giả (chờ người kiểm)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi cách P-B16 đếm sập hay hộp sự cố của nó. Không đổi cách B tìm cửa sổ nhận (hạn 1.000 ms). Không thêm phụ thuộc. Không vá riêng nhánh dựng lại mà bỏ mốc dùng chung.

## Bàn giao

(Người làm điền, tối đa khoảng 400 chữ, chỉ trạng thái hiện tại; lịch sử từng vòng ở bình luận PR)
- Đã đọc: 12/12 mục `bat-dau`, 5/5 mục `tiep-tuc`, 5/5 mục phiếu, 1/1 mục `ma-rust`, 1/1 mục `ma-ts`. Đọc các mục làm việc của P-B34 và quyết định trên PR #127, #146 để chốt phạm vi và Bảng ca. Tra `SO_HUU.toml`, `docs/AGENTS.md` và mẫu PR để nhận phiếu. Tra danh mục, `[cua_so]` và hợp đồng liên quan để dùng lại tham số, sự kiện và lệnh. Đọc `duyet-pr.md` mục 1–7, phần L3, để tự duyệt.
- Đã xong: Khởi động và dựng lại cùng dùng `resume_activation`, giữ hạn từ lần mở đầu. READY mang định danh vòng đời qua `app/src/app/window-activation.ts` theo phạm vi chủ dự án đã cho phép. P-B16 hủy lượt đang giữ khi chuyển sang hộp sự cố của nó.
  - Điều kiện 1: Chạy hết tác vụ mở khi cửa sổ vắng. Ca 5e xác nhận C chạy trước B và đúng một hạn ở B+3.000 ms.
  - Điều kiện 2: Giữ READY cũ qua mốc cài cửa sổ thay. Mã chỉ gửi một ping sau READY của cửa sổ thay, kể cả khi nhận thêm READY cũ sau mốc cài.
  - Điều kiện 3: Kiểm ACK đóng ở B+1.500 ms và ACK khi presenter đang chờ sau hạn. Cả hai cho 0 hộp, 0 lần tải lại. Ca đối chứng thiếu ACK cho 1 hộp.
- Kiểm: 5a–5g đỏ đúng điểm ngắt trên mã P-B17 rồi xanh trên fixture Windows. Hồi quy 5h xanh. Bộ Rust, DDL, hợp đồng, `tools/check_*.py` và `pnpm check`, `lint`, `format:check` đạt.
- Còn mở: Ca thao tác tay trong Nghiệm thu (chờ người kiểm).
- Tiêu hao: 2 phiên. Phiên Codex không có số đo % hạn mức 5 giờ và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án:**

- Không có.
