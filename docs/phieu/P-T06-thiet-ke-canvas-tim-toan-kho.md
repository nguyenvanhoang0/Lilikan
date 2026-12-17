# P-T06 · Thiết kế trên canvas: Tìm toàn kho

- **Tạo lúc** 2026-12-14 09:00 (UTC+07:00)
- **Ảnh hưởng đến** [phân tích tìm kiếm 14/12](../phat-trien/Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md) (§7 là quyết định), [docs/thiet-ke](../thiet-ke/README.md) (bảng M06 mới, A0, F5), P-B27 và P-B29 (phiếu dựng và nối màn tìm, còn là dự kiến), `app/src/lib/i18n/vi.json`.
- **Bản sửa của** Không có. Tách từ nhóm 5 của bản đầu [P-T05](P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md) ngày 14/12.

- **Làn** TL · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** [P-C12](P-C12-tim-co-dau-khong-dau-dung-unicode.md) (hợp đồng kết quả và vùng khớp phải chốt); **Mở khóa** việc giao [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md) (màn tìm; đã viết 15/12, trạng thái cho) và viết P-B29 (nối lệnh, chưa viết)

## Mục lục đọc

**4 mục · khoảng 600 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T06`.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md` | Mục tiêu | 17–20 | 70 |
| 2 | `docs/thiet-ke/van-ban/M06-Tim-kiem.md` | dòng 1–27 | 1–27 | 265 |
| 3 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 229–244 | 229–244 | 126 |
| 4 | `docs/phat-trien/Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md` | 3.2. Chỗ sai, cần sửa trước khi mở rộng | 92–100 | 182 |

## Mục tiêu

Vẽ lại màn Tìm toàn kho trên canvas gốc, thay bản M06 02/12 đã gỡ khỏi A0 (F5 ghi «Chưa có»), để P-B27 dựng đúng thiết kế. Làm sau khi P-C12 gộp, khi hợp đồng kết quả (vùng khớp, trạng thái chỉ mục) đã ổn định. Kiểm bằng: bảng M06 mới ghép vào A0 có các trạng thái dưới đây.

## Việc cần vẽ

- **Màn tìm**: ô truy vấn, «Trong» (Truyện), Khớp có dấu hoặc Không dấu, nhóm kết quả Wiki và Bản thảo, đoạn trích có tô vùng khớp. Vùng khớp là vùng tô sáng đầu tiên theo thứ tự trong đoạn; hai lượt khớp chồng nhau thì tô vùng gộp (đã chốt ở #209).
- **Trạng thái chỉ mục**: đã cập nhật (kèm giờ), đang cập nhật (`search_status.updating`), đang dựng lại sau khi phục hồi, trống.
- **Xem nhanh chỉ đọc** và «Mở ở đoạn này»; «Trở lại vùng viết» giữ truy vấn (đã có ở M06 02/12).
- **Trạng thái đích** theo P-C15: `khop`, `da_doi` (mở gần đoạn cũ), `bi_xoa` (Doc đã xóa hoặc ở Lưu trữ), `ban_cu_da_don` (bản cũ đã bị dọn). Mỗi trạng thái một câu và một việc làm tiếp. Mã `trang_thai` do P-C15 chốt; nếu khác thì theo P-C15.
- **Sửa bốn chỗ sai của bản B5 đã vẽ** (phân tích §3.2, đã kiểm trên canvas `1797218864-414a`):
  1. «Từ mốc, Đến mốc» lọc theo số Chương (thứ tự kể) trong khi mốc là thời gian thế giới. Bỏ lọc theo mốc khỏi mức Nâng cao, hoặc lọc đúng trục và ghi rõ trục; chọn cách hẹp nhất.
  2. «Loại mục» của Wiki trộn nhãn (Nhân vật, Địa điểm, Vật phẩm, Thuật ngữ, Sự kiện, Tổ chức, Bí mật) với dữ liệu của mô-đun khác (Quan hệ thuộc M3, Trạng thái thuộc M7). Chỉ để nhãn của M2, đúng danh sách ở `09` M2.
  3. Timeline «Cảnh, Mốc, Arc, Lịch» gán sai chủ (Mốc và Lịch thuộc M5, trạng thái tại mốc thuộc M7). Mô-đun nguồn chưa có hợp đồng đọc thì mục ẩn như khi mô-đun tắt.
  4. «Có mặt cùng» chưa phân biệt Có mặt và Được nhắc, cấp Chương và cấp cảnh. Ở v0 chỉ giữ khả năng đã có dữ liệu; phần còn lại thuộc [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md).
- **Giờ cập nhật chỉ mục**: `search_meta.built_utc_ms` có sẵn trong DDL, `search_status` chưa trả. Ghi vào bảng đối chiếu thành dòng Cần chốt với đề xuất hẹp nhất là trả thêm trường này.
- **Số đếm và dải mật độ**: đếm mọi kết quả không giới hạn có rủi ro với `tim_p95` 200 ms; ghi một dòng Cần chốt cho P-C15 và P-B27, không tự vẽ cách giải.
- **Một bảng đối chiếu dữ liệu**: chữ hay số ↔ trường của `search_query`, `search_status`. Chỗ chưa đủ ghi dòng **Cần chốt**, không dừng chờ.

## Phạm vi sửa

Canvas gốc (bảng riêng `B5-Tim-toan-kho` và `canvas.json`; ghép vào A0 chờ chủ dự án quyết). Chép về `docs/thiet-ke/`, F5 và `vi.json` là việc của TL. Không chạm mã.

## Hợp đồng

Không đổi lệnh, mã lỗi hay schema.

## Tiến độ

- [x] Màn tìm và trạng thái chỉ mục
- [x] Xem nhanh, trạng thái đích, bảng đối chiếu, Bàn giao

## Nghiệm thu

- [x] `B5-Tim-toan-kho` có đủ các trạng thái ở trên (bảng riêng).
- [x] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa. Chủ dự án chốt 15/12 16:17; AI ghi lại lời chốt, không tự quyết.

## Không làm

Mã giao diện và nối lệnh (P-B27, P-B29); mức Chuyên sâu (tìm cảnh, trạng thái theo mốc, mệnh đề, ai biết gì: [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md)); tìm mục gói thư viện chưa dùng (v0 không tìm thấy); đổi hợp đồng; Ý tưởng, Duyệt nhanh và các trang còn trống khác ở F5; thay thế hay tìm trong Wiki linh hoạt.

## Bàn giao

- **Phiên bản canvas trước và sau:** `1797318727-f84a` (B5 vẽ lại 15/12) → `1797322230-7240` (TL rà chiều 15/12). Sau đó có một lần sửa khác của người khác (`1797322240-944c`), TL không đọc lại.
- **Đã vẽ:** bảng `B5-Tim-toan-kho` (bảng riêng, chưa ghép vào A0): bốn cấp của truy vấn, Cơ bản và Nâng cao với «＋ Thêm điều kiện», kết quả theo Đoạn, Chương, Quyển có mẫu số, Hồ sơ Wiki theo ID, xem nhanh chỉ đọc, hai nút mở, bốn trạng thái chỉ mục, năm tình huống đích (khớp P-C15 và `target_status`), bảng đối chiếu dữ liệu, ranh giới P-T07, bảng chỗ chỉnh. Bốn chỗ sai của bản 14/12 đã sửa: khoảng mốc bỏ, nhãn Wiki đọc từ danh mục, mục Timeline sai chủ bỏ, «Có mặt cùng» chuyển P-T07.
- **Sửa 15/12 chiều (TL):** thêm phạm vi «Thư viện · Bản thảo độc lập» (lõi đã có); ẩn Trạng thái Chương, Bản, Thẻ ở v0 vì chưa có dữ liệu lọc đúng (lọc sau khi cắt giới hạn làm số đếm sai, trái 17 §6.9); nhãn «Hệ thống, quy tắc» theo `wiki_type_catalog`; «Vùng tô» thành Đủ (`match_utf16`), «2 chỗ khớp trong đoạn này» tách thành Cần chốt riêng; cỡ trang là lựa chọn của giao diện; `find_by_name` chỉ khớp tên và bí danh đã xác nhận, gộp theo ID, tối đa 20.
- **Dòng Cần chốt (trên B5):** giờ cập nhật chỉ mục; «N đoạn trong M Chương (trên X)» và mẫu số (đề xuất `search_query` trả thêm tổng đoạn, số Chương có khớp, số Chương của phạm vi); lọc Loại bản thảo và Truyện ở lõi trước khi cắt giới hạn; Toàn kho (đề xuất TL: chưa làm đợt này vì bí mật và quyền đọc tính theo ngữ cảnh); «2 chỗ khớp» (đề xuất bỏ); `segment_key` thành «Đoạn k». Hợp đồng `search_query` chưa đổi; mở rộng nó và làm Toàn kho chờ chủ dự án quyết.
- **Chữ cần chép vào `vi.json`:** chưa chép, TL chép sau khi chốt; nhãn loại Wiki đọc từ danh mục.
- **Bản sao trong repo:** đã chép `B5` vào `docs/thiet-ke/bang/` và sinh `van-ban/` ngày 15/12 (canvas `1797323672-45cb`, [README thiết kế](../thiet-ke/README.md)). Trang Tìm kiếm của A0 đã ghép từ B5 bản 15/12 sáng; lượt rà chiều của TL (phạm vi Thư viện, điều kiện ẩn) mới có ở B5. Ô «ghép vào A0» để chủ dự án quyết.
- **Chốt 15/12 16:17:** chủ dự án chốt thiết kế B5. TL còn: chép chữ vào `vi.json`, cập nhật A0 và F5.
