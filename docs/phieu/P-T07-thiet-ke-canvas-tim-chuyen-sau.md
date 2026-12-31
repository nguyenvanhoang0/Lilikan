# P-T07 · Thiết kế trên canvas: Tìm kiếm mức Chuyên sâu

- **Tạo lúc** 2026-12-14 10:55 (UTC+07:00)
- **Ảnh hưởng đến** [phân tích tìm kiếm 14/12](../phat-trien/Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md) (§5, §7), bảng B5 trên canvas gốc (thêm mức Chuyên sâu), [docs/thiet-ke](../thiet-ke/README.md), `app/src/lib/i18n/vi.json`, phiếu dựng mức Chuyên sâu (chưa viết).
- **Bản sửa của** Không có. Tách từ phân tích tìm kiếm 14/12 sau quyết định của chủ dự án. Sửa 28/12 (TL) theo báo cáo định kì 27/12 15:30, chủ dự án đồng ý 28/12 08:38: ghi lại đúng thứ còn chờ. TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md).

- **Làn** TL · **Bước** Đợt 6 (cùng N5 bước 2) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** `lich.v1` trên dữ liệu thật  và hợp đồng đọc Mệnh đề  của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), cả hai đã có phiếu ([P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) `wiki.v1`, [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) `timeline.v1`, [P-M56](P-M56-hop-dong-doc-rel-v1.md) `rel.v1`, [P-M59](P-M59-hop-dong-doc-moc-v1.md) `moc.v1` đã gộp) ([P-M92](P-M92-hop-dong-doc-prop-v1.md) đã gộp #1122) ([P-M98](P-M98-lich-v1-tren-du-lieu-that.md) đã gộp #1168); **Mở khóa** phiếu dựng mức Chuyên sâu

## Mục lục đọc

**3 mục · khoảng 600 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T07`.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md` | 5. Thứ tự đề xuất | 125–132 | 141 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 475–482 | 475–482 | 242 |
| 3 | `docs/phat-trien/Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md` | 2.4. Mệnh đề (M6) và Dữ kiện theo mốc (M7) | 58–64 | 186 |

## Mục tiêu

Vẽ mức **Chuyên sâu** của trang Tìm kiếm theo N5 (TK-05, TK-06, TK-07) và phần tìm có cấu trúc mà hai mức đầu chưa có, sau khi hợp đồng đọc của M3, M5, M7 đã chốt. Chủ dự án chốt 14/12 không vẽ trước hợp đồng, vì phiếu dựng sẽ nối vào màn không có dữ liệu thật. Hợp đồng của M3, M7 đã chạy trên dữ liệu thật; hai mục ở Cần có trước nay đã xong. TL chuyển sang đợt 6 (31/12): phần tìm cảnh theo Arc, góc nhìn, nhân vật dựng ở N5 bước 2, vẽ trước lúc đó là quá sớm. Phiếu ở `cho` tới khi mở N5 bước 2.

## Việc cần vẽ

- **Tìm cảnh (TK-06):** tiêu đề, tóm tắt, nội dung đã neo, Arc, góc nhìn, nhân vật, vật phẩm, địa điểm, sự kiện liên quan; kết quả gom theo cảnh, một đoạn thuộc hai cảnh vẫn là một kết quả; nhóm «Có liên kết ở cấp chương» khi chỉ khớp ở cấp Chương; Có mặt khác Được nhắc.
- **Tìm theo quan hệ (TK-05):** nhân vật được nhắc ở Chương nào, vật phẩm thuộc về ai, ý tưởng đã dùng ở đâu (09 N5); nguồn là `rel.v1`. «Ý tưởng đã dùng ở đâu» vẽ theo dữ liệu thật của lệnh `idea_use_list` (nơi dùng, loại dùng, Truyện). Tìm ý tưởng xuyên kho qua hợp đồng đọc thì chưa có và đợt 4 không làm: phần đó ghi **Cần chốt**, không chặn phiếu.
- **Trạng thái theo mốc (TK-07):** bốn cách hỏi (Tại một mốc, Có lúc trong khoảng, Suốt khoảng, Thay đổi trong khoảng); mỗi kết quả ghi hồ sơ, thuộc tính và giá trị, phần khoảng khớp, dòng thời gian, căn cứ. Nói rõ trục (thứ tự kể hay thời gian thế giới) và dòng thời gian đã chọn. `moc.v1` nay chỉ hỏi theo thứ tự kể; trục thời gian thế giới vẽ được nhưng ghi rõ chờ 9-4.
- **Giới hạn tiết lộ:** áp trước khi đếm; màn ghi rõ khi số kết quả bị giới hạn. Mức tiết lộ của M7 để đợt sau (Kế hoạch đợt 4), nên chỉ vẽ chỗ báo «số kết quả bị giới hạn»; dữ liệu nối khi M7 bước 2 có. Mệnh đề (câu hỏi, đáp án, ngụ ý) tối thiểu tìm được và mở đúng trang Mệnh đề.
- **Một bảng đối chiếu dữ liệu** với các hợp đồng đọc mới. Chỗ thiếu ghi dòng **Cần chốt**, không dừng chờ.
- **Đầu vào từ [báo cáo tìm kiếm 14/12 tối](../phat-trien/Lilikan-Bao-cao-Tim-kiem-va-khai-thac-du-lieu-thao-luan-ngoai-phieu-2026-12-14.md) (chủ dự án chốt 14/12).** Kết quả nêu cấp khớp và cấp kết quả theo [17 §6.9](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#69-neo-tự-động-cấp-tổng-hợp-và-quan-hệ-chưa-xác-định) (bốn cấp của truy vấn). Chỉ hiện bộ lọc thuộc truy vấn đang dùng; thông tin chung của cả danh sách (phạm vi, mốc) đưa lên tiêu đề thay vì lặp ở từng dòng, nhưng thông tin nhận diện, mốc và căn cứ vẫn giữ để không hiểu sai. Số đếm theo quy tắc «Số đếm và tổng hợp» của 17 §6.9. Không vẽ thống kê, biểu đồ, lưu truy vấn, gói lọc hay Mục theo dõi (hoãn, ghi ở báo cáo).

## Phạm vi sửa

Canvas gốc (bảng B5, `canvas.json`). Chép về `docs/thiet-ke/`, F5 và `vi.json` là việc của TL.

## Hợp đồng

Không đổi hợp đồng trong phiếu này; hợp đồng đọc mới là việc của TL trước khi phiếu sẵn sàng.

## Tiến độ

- [ ] Tìm cảnh và trạng thái theo mốc
- [ ] Giới hạn tiết lộ, bảng đối chiếu, Bàn giao

## Nghiệm thu

- [ ] Mức Chuyên sâu có trên B5, mỗi bộ lọc ghi cơ chế (tìm chữ qua chỉ mục hay truy vấn có cấu trúc) và mô-đun chủ.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa. AI không tự tick ô này.

## Không làm

Mã giao diện và nối lệnh; viết hợp đồng đọc (việc của TL); hai mức Cơ bản và Nâng cao ([P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md)); tìm chéo ngôn ngữ của M10; tìm trong Đăng kỳ.

## Bàn giao

- Phiên bản canvas trước và sau:
- Đã vẽ:
- Dòng Cần chốt:
- Chữ cần chép vào `vi.json`:
