# P-B89 · Tauri Windows: hết đỏ chập chờn ở lúc thay cửa sổ (b34) và đuôi thoát (b33)

- **Tạo lúc** 2026-12-23 08:53 (UTC+07:00)
- **Ảnh hưởng đến** quy tắc tạm CI Windows ở [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (gỡ khi phiếu này xong).
- **Bản sửa của** Không có. Tách phần còn lại của [P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md) (#380) để phần làm ấm và nới hạn chờ của bộ thử vào `main` trước (chủ dự án đồng ý 23/12 08:51).

- **Làn** B · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Thường · **Dấu** Cơ chế · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md) (fixture ghi giai đoạn, bước làm ấm, job lặp 30 lượt); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B89`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md` | Bất biến | 24–30 | 118 |
| 2 | `src-tauri/src/tests/reopen/replacement.rs` | dòng 80–260 | 80–260 | 543 |

TL điền lại mục lục khi P-B52 gộp.

## Mục tiêu

30 lượt liền của bộ thử Tauri trên Windows không đỏ ở nhóm b17, b33, b34, b35, b37. Sau đó gỡ được quy tắc tạm cho chạy lại.

## Nguyên nhân

Số đo trên nhánh #380 (`045db28`, 30 job cùng ảnh Windows, 21/12):

- **b34 5e, 5f:** 29 lượt xanh, job 25 đỏ cả hai ca. Cửa sổ thay đã cài xong như các lượt xanh (579 và 669 ms) nhưng trong 15.000 ms không có mốc trang tải xong của Tauri, cũng không có tín hiệu của trang. Chưa phân biệt được: điều hướng chưa bắt đầu, điều hướng treo, hay WebView2 xong mà Tauri không báo.
- **b33:** một lượt ở vòng trước còn sống tới trần 5.000 ms sau `before_exit`. Chưa tái hiện, chưa rõ nguyên nhân.
- **b37:** marker `a-error` công bố chưa nguyên tử, theo dõi ở [issue #518](https://github.com/nguyenvanhoang0/Lilikan/issues/518).

## Bất biến

Theo Bất biến 1–4 của P-B52: không nới hạn sản phẩm, không bỏ ca, bằng chứng trước rồi mới sửa, lỗi của Lilikan thì dừng và báo TL.

## Phạm vi sửa

`src-tauri/src/tests/`; `.github/workflows/kiem.yml` chỉ cho job lặp có điều kiện đã có. Đo cần chèn mã ngoài bộ thử thì làm ở nhánh tạm, không gộp.

## Hợp đồng

- **Bước 1, chẩn đoán b34:** cho 5e và 5f ghi trên cùng đồng hồ các mốc gắn listener, WebView2 bắt đầu và kết thúc điều hướng kèm trạng thái, `Finished` của Tauri, IPC của trang, lúc cha thấy marker. Chọn cách sửa theo mốc đầu tiên bị thiếu.
- **Bước 2, sửa** kèm một ca hồi quy tập trung cho đúng mốc đó.
- **b37:** làm theo issue #518, ghi tệp tạm rồi đổi tên một lần.
- **b33:** chỉ sửa khi tái hiện được; không tái hiện trong 30 lượt thì ghi số đo và báo TL.

## Miền hỗ trợ

MHT-04, MHT-05; tải của máy chạy CI Windows nằm trong miền của bộ thử, ngoài miền của sản phẩm.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Chẩn đoán b34
- [ ] Sửa b34, b37
- [ ] 30 lượt, Bàn giao

## Nghiệm thu

- [ ] Bảng mốc của 5e, 5f ở ít nhất một lượt đỏ và một lượt xanh, nêu mốc bị thiếu.
- [ ] Ca hồi quy cho mốc đó đỏ trước khi sửa, xanh sau khi sửa.
- [ ] Người ghi `a-error` bị giữ giữa hai phần: tiến trình cha chưa thấy marker; công bố xong thì đọc đủ nội dung.
- [ ] 30 lượt liền không đỏ ở năm nhóm ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hạn sản phẩm; tách job CI ([P-C22](P-C22-tach-job-tauri-windows-va-dem-goi-linux.md)); gỡ quy tắc tạm (TL làm khi đóng phiếu).

## Bàn giao
