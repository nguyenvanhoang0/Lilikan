# P-D07 · Bộ dữ liệu mẫu đợt 4 cho vỏ giao diện và bộ thử

- **Tạo lúc** 2026-12-21 17:15 (UTC+07:00)
- **Ảnh hưởng đến** giao diện đợt 4 (8A-8 Quan hệ, 8B-8 Lịch, 8C-8 Mệnh đề, 9-7 Wiki × Timeline) dựng trên cầu mẫu; mẫu «Mùa gió chướng» ở `app/src/lib/samples/`; [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md) §1, §3 hàng 4-D.
- **Bản sửa của** Không có. Phiếu 4-D của Kế hoạch đợt 4, viết 21/12 theo lệnh chủ dự án 16:37. Khuôn [P-D06](P-D06-du-lieu-mau-dot-3.md).

- **Làn** D · **Bước** Đợt 4 (4-D) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M41](P-M41-menh-de-luot.md) (`m06_prop/0002`), [P-M42](P-M42-quan-he-truc-tiep.md) (`m03_rel/0003`, loại mẫu), [P-M43](P-M43-ddl-du-kien-theo-moc-bo-sung.md) (`m07_moc/0002`), [P-M46](P-M46-lich-hu-cau-co-ban.md) (`m05_cal/0002`, quy đổi); **Mở khóa** dựng 8A-8, 8B-8, 8C-8, 9-7 trên cầu mẫu

## Mục lục đọc

**6 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D07`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-D06-du-lieu-mau-dot-3.md` | Hợp đồng | 28–38 | 272 |
| 2 | `app/src/lib/samples/workspace.json` | dòng 1–60 | 1–60 | 145 |
| 3 | `app/src/lib/samples/workspace-round-three.test.js` | dòng 1–60 | 1–60 | 206 |
| 4 | `docs/phieu/P-M46-lich-hu-cau-co-ban.md` | Bất biến | 34–47 | 938 |
| 5 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | Bảng ca | 44–64 | 411 |
| 6 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | 7 · Ca nghiệm thu dùng dữ liệu mẫu | 138–150 | 371 |

## Mục tiêu

Mẫu «Mùa gió chướng» có thêm dữ liệu của bốn mô-đun đợt 4, liên kết chéo bằng ID có sẵn (6 hồ sơ Hạnh, Ông Sáu, Bến Gió, Sáu lái đò đã gộp, Đèn bão, Gió chướng; 2 Chương, 8 cảnh):

- **M3 Quan hệ:** 4 quan hệ: Hạnh và Ông Sáu với hai thái độ khác nhau ở hai nửa cạnh (mỗi thái độ một loại theo P-M42); một quan hệ nơi chốn của Hạnh với Bến Gió có khoảng tồn tại kết thúc ở Chương 2; một quan hệ dùng loại mẫu (`builtin_code`). Một quan hệ đã Lưu trữ.
- **M5 Lịch:** 1 lịch mẫu Âm dương neo ở đầu Truyện, dòng `main` của ngữ cảnh chính; 6 cảnh có giờ đầu (`start_mark` `["at", …]` và `start_world_min` khớp quy đổi của P-M46), 1 cảnh có cả giờ cuối, 1 cảnh hồi tưởng sớm hơn cảnh trước nó.
- **M6 Mệnh đề:** 2 mệnh đề (một đang mở, một đã đóng có đáp án cuối), người tham gia, 4 lượt thuộc ba loại (`witness`, `say`, `pretend`) có người trong lượt và phản ứng theo P-M41.
- **M7 Dữ kiện theo mốc:** các bản ghi tái hiện Bảng ca P-M47: nghề đổi ở một cảnh (ca 2), một giá trị «tác giả chưa quyết» (ca 4), hai giá trị người đang giữ Đèn bão chồng nhau thành Cần đối chiếu (ca 5).

Giao diện đợt 4 dựng trên cầu mẫu mà không phải tự bịa dữ liệu.

## Phạm vi sửa

`app/src/lib/samples/` (dữ liệu và bộ thử dữ liệu). Thư mục thuộc làn B (`SO_HUU.toml`): ngoại lệ của phiếu này như P-D06, chỉ dữ liệu mẫu, ghi lý do trong PR. Không sửa thành phần, cầu hay `types/gen`.

## Hợp đồng

- Giữ mọi quy tắc của P-D06 (hình dạng theo kiểu TS sinh hoặc cột DDL **sau** các migration ở Cần có trước; mã từ `danh_muc_ma.toml`; nối đuôi, giữ nguyên dữ liệu cũ; mọi ID tham chiếu có trong mẫu; trạng thái dẫn xuất dựng bằng dữ liệu, không thêm trường).
- `objects` cho đối tượng mới: `cal_calendar`, `rel_relation` (và loại tự đặt nếu có), `prop_proposition` theo `[kind]` của danh mục.
- Giờ cảnh: `start_world_min` tính đúng Bất biến 2 của P-M46 từ `start_mark`; bộ thử dữ liệu có một hàm nhỏ tính lại cho lịch Âm dương (bậc gom đều, không nhuận) và so khớp từng hàng.
- Bản ghi M7 dùng biên `chapter`, `scene`, `ongoing`, `unknown` (P-M47 Bất biến 10); `line_id` trống.
- Ngày giờ ghi (`created_utc_ms`…) trong khoảng 01/12–05/12/2026 (UTC+07:00) như P-D06.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [ ] Dữ liệu bốn mô-đun
- [ ] Bộ thử dữ liệu (ID tham chiếu, mã thuộc danh mục, số lượng, giờ cảnh khớp quy đổi)
- [ ] Bàn giao

## Nghiệm thu

- [ ] Số lượng và các ca đặc biệt ở Mục tiêu có trong mẫu.
- [ ] Bộ thử dữ liệu đỏ khi đổi một ID tham chiếu thành ID không có, và khi sửa `start_world_min` của một cảnh lệch 1 phút.
- [ ] `pnpm` lint, check, test và bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh.

## Không làm

Cầu mẫu cho lệnh (thuộc phiếu giao diện); suy ra quan hệ, gia phả, cấp bậc (8A-3, 8A-4); sự kiện thế giới (8B-3); mốc tiết lộ, ai biết (bước 2 của M7).

## Bàn giao
