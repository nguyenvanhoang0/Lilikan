# P-B21 · Khung cửa sổ riêng thay khung Windows

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md), [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md); chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** [P-B22](P-B22-man-su-co-va-chua-mo-kho.md)

## Mục lục đọc

**5 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B21`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A19 §1 và A0 (Thư viện, trang Truyện, Studio ở Tập trung 1) trên canvas gốc.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/README.md` | 09/12 (2) · Khung cửa sổ riêng và các trạng thái sự cố (A19, A0) | 20–30 | 429 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.2. Vòng ghi và quyền sửa › khối Bất biến kết phiên | 252–259 | 527 |
| 3 | `src-tauri/tauri.conf.json` | toàn tệp | 1–18 | 37 |
| 4 | `src-tauri/capabilities/default.json` | toàn tệp | 1–7 | 29 |
| 5 | `app/src/app/App.svelte` | toàn tệp | 1–336 | 1.086 |

## Mục tiêu

Bỏ khung và ba nút mặc định của Windows; Lilikan tự vẽ dải khung theo canvas A19 §1 (đã gắn vào A0 ngày 09/12): dải 36 px màu thanh điều hướng của chủ đề, tiêu đề chỗ đang ở, vùng kéo, ba nút Ẩn, Phóng to / Thu gọn, Đóng. Giữ mọi thói quen của Windows: kéo, nhấp đúp, kéo lên mép để phóng to, bố cục ghép, Alt+Space, Alt+F4, Win+mũi tên. Yêu cầu của chủ dự án ngày 09/12.

## Bất biến

1. **Đóng một đường.** Nút Đóng gửi đúng yêu cầu đóng mà Alt+F4 gửi (sự kiện đóng của cửa sổ, qua cổng kết phiên 17 §5.2); không gọi hủy cửa sổ trực tiếp. Ví dụ: cùng một Doc chưa lưu, bấm Đóng và nhấn Alt+F4 cho cùng một chuỗi lệnh (`ed_doc_save`, ghi điểm, mẫu SD-02) theo cùng thứ tự.
2. **Nút Phóng to / Thu gọn theo trạng thái thật.** Biểu tượng và nhãn đổi theo trạng thái cửa sổ, kể cả khi đổi bằng Win+↑, kéo lên mép trên, nhấp đúp vùng kéo, bố cục ghép. Ví dụ: Win+↑ khi đang thường → nhãn "Thu gọn", biểu tượng hai ô chồng.
3. **Vùng kéo.** Cả dải trừ ba nút. Nhấp đúp vùng kéo: Phóng to / Thu gọn. Chuột phải vùng kéo hoặc Alt+Space: menu cửa sổ của Windows. Vùng kéo không lấn vào vùng trang: chọn chữ, kéo thả trong trang không bị đổi thành kéo cửa sổ.
4. **Bàn phím và trình đọc màn hình.** Ba nút không nằm trong vòng Tab của trang (`tabindex="-1"`), có tên đúng trạng thái qua `t()`: "Ẩn", "Phóng to" hoặc "Thu gọn", "Đóng"; nhóm tên "Điều khiển cửa sổ". Tiêu đề cửa sổ của hệ thống (thanh tác vụ, Alt+Tab) bằng chữ trên dải khung.
5. **Tiêu đề.** Đường dẫn trang nối bằng " · ", thêm " — Lilikan". Ví dụ: Studio ở Chương 12 của Mùa gió chướng → "Thư viện · Mùa gió chướng · Chương 12 · Cầu Bến Gió — Lilikan". Dài thì cắt ở giữa, giữ phần cuối (theo chốt ở dòng Cần chốt).
6. **Mép màn hình.** Phóng to thì vùng bấm ba nút chạm mép trên và vùng bấm Đóng chạm góc trên phải (đẩy chuột vào góc là trúng). Cửa sổ thường: viền đổi cỡ 6 px ngoài phần vẽ, bóng và bo góc 8 px theo Windows 11.
7. **Tập trung 1, 2.** Dải khung ẩn; hiện khi chuột chạm mép trên 4 px hoặc nhấn Alt; ẩn lại sau 0,6 giây rời chuột. Esc vẫn chỉ thoát Tập trung.
8. **Không có khung đen.** Nền cửa sổ đặt màu `--bg` của chủ đề đang dùng từ lúc tạo cửa sổ, trước khi trang tải xong.

## Bảng ca

| Ca | Thao tác | Trạng thái cửa sổ | Kết quả |
|---|---|---|---|
| B21-1 | Bấm Ẩn | thường | Cửa sổ ẩn xuống thanh tác vụ; bấm biểu tượng → hiện lại đúng cỡ, vị trí |
| B21-2 | Bấm Phóng to | thường | Phóng to; nút thành "Thu gọn" |
| B21-3 | Win+↑, rồi Win+↓ | thường | Phóng to rồi về thường; nhãn nút đổi theo cả hai lần |
| B21-4 | Nhấp đúp vùng kéo | phóng to | Về thường |
| B21-5 | Kéo vùng kéo lên mép trên màn hình | thường | Phóng to; nhãn "Thu gọn" |
| B21-6 | Trỏ 0,6 giây vào nút Phóng to | thường | Hiện bố cục ghép của Windows 11 (nếu chốt làm, xem Cần chốt) |
| B21-7 | Bấm Đóng, Doc đã lưu | bất kỳ | Như Alt+F4: cổng kết phiên, cửa sổ hủy |
| B21-8 | Bấm Đóng, lưu lỗi | bất kỳ | Hộp xác nhận đóng như P-B10 C1 |
| B21-9 | Alt+Space | có focus | Menu cửa sổ của Windows |
| B21-10 | Kéo chọn chữ từ trang lên tới sát dải | thường | Chọn chữ, cửa sổ không dời |
| B21-11 | Chuột chạm mép trên | Tập trung 1 | Dải hiện; rời chuột 0,6 giây → ẩn |
| B21-12 | Đổi chủ đề sang Tối, Ngà | bất kỳ | Dải đổi màu theo `--rail`, `--railInk`; Ngà dùng nét màu chữ |
| B21-13 | Chuyển focus sang app khác | bất kỳ | Chữ và nét dải còn 55 % |
| B21-14 | Kéo cửa sổ sang màn hình DPI khác | thường | Dải giữ 36 px DIP, nét sắc |

## Phạm vi sửa

`src-tauri/tauri.conf.json`, `src-tauri/capabilities/`, `src-tauri/src/` (chỉ phần cửa sổ: tắt khung, nền, vùng nút cho bố cục ghép), `app/src/app/`, `app/src/lib/ui/`, `app/src/lib/i18n/vi.json`, `app/tests/`. Phần adapter đi kèm phiếu UI/UX vì gắn với vị trí nút trên canvas (ghi lý do trong PR).

## Hợp đồng

Không thêm lệnh lõi. Ẩn, phóng to, kéo cửa sổ dùng API cửa sổ của Tauri; quyền mới (`core:window:allow-minimize`, `allow-toggle-maximize`, `allow-start-dragging`…) thêm vào `capabilities/default.json`.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; Windows 10, 11; tỉ lệ màn hình 100–200 %; một hoặc hai màn hình; năm chủ đề; chế độ tương phản cao.
- Ngoài miền: Windows 7, 8; màn hình cảm ứng chỉ dùng tay (vẫn bấm được, không thiết kế riêng).
- **Cần chốt trước `san_sang`:** tiêu đề cửa sổ hiện tên Truyện, Chương trên thanh tác vụ và Alt+Tab, người khác thấy được khi chia sẻ màn hình. Đề xuất: hiện như A19, thêm thiết lập ẩn sau nếu cần.
- **Cần chốt trước `san_sang`:** bố cục ghép khi trỏ nút Phóng to (Windows 11) cần adapter trả vùng nút phóng to cho Windows (WM_NCHITTEST, HTMAXBUTTON). Đề xuất: làm trong phiếu này; không làm được trên Tauri 2 thì ghi Bàn giao, vẫn còn Win+Z.

## Tiến độ

- [ ] Tắt khung, đặt nền theo chủ đề, quyền cửa sổ
- [ ] Dải khung: tiêu đề, vùng kéo, ba nút, trạng thái không focus
- [ ] Nhãn và biểu tượng Phóng to / Thu gọn theo sự kiện đổi cỡ
- [ ] Tập trung: ẩn và hiện dải
- [ ] Ảnh chụp đặt cạnh A19 §1 và A0
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca B21-1 đến B21-5, B21-7 đến B21-13 có bộ thử (Playwright cho phần trang; phần cửa sổ thật ghi Người kiểm)
- [ ] **Người kiểm:** trên Windows 11 ở 125 % và 150 %: kéo, nhấp đúp, Win+mũi tên, Alt+Space, bố cục ghép, hai màn hình, tương phản cao; ảnh chụp cạnh A19
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Màn sự cố, dải thông báo, màn Chưa mở kho ([P-B22](P-B22-man-su-co-va-chua-mo-kho.md)); xử lý giao diện sập ([P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md)).

## Bàn giao

(Người làm điền khi xong)
