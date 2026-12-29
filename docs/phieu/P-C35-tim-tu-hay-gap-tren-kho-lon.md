# P-C35 · Tìm từ hay gặp ra nhóm kết quả đầu trong 200 ms ở kho lớn

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm trong Truyện, ô tìm ở trang Ý tưởng, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. Từ số đo của [P-C28](P-C28-bo-do-kho-lon.md); [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 5. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 3 (TL 29/12).

- **Làn** C · **Bước** Đợt 5 (10-8, hiệu năng) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C28](P-C28-bo-do-kho-lon.md) đã gộp #1051); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C35`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` | dòng 9–45 | 9–45 | 954 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 70–130 | 70–130 | 267 |
| 3 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 163–316 | 163–316 | 553 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 338–440 | 338–440 | 447 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 165–290 | 165–290 | 421 |
| 6 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 74–79 | 74–79 | 94 |

## Mục tiêu

Ở kho 20 triệu từ, tác giả tìm «và» trong Truyện 3.000 Chương: nhóm kết quả đầu hiện trong 200 ms, số đếm hiện sau. Hôm nay mất khoảng 7,5 giây; ở kho 2 triệu từ cũng đã nửa giây.

## Bất biến

1. **Kết quả đúng như trước:** cùng tập kết quả, cùng thứ tự, cùng chỗ khớp trong 100 kết quả đầu mà màn đang xin.
2. Cụm hiếm và từ không có kết quả không chậm đi.
3. Số đếm không bao giờ nói sai: chưa đếm hết thì nói là chưa hết («Hơn 1.000 chỗ»), không ghi một số thiếu như số đủ; áp cho cả số Chương và số bản thảo khớp.
4. Không đổi luật khớp dấu, không đổi `bo_dau.py`, không đổi dạng tệp chỉ mục nếu không nêu ở kế hoạch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | «và», «va» ở cỡ vừa, lớn mười Truyện, lớn một Truyện | nhóm đầu p95 ≤ 200 ms trên máy đo; ghi cả ba |
| 2 | Từ có 4.000 chỗ khớp | 100 kết quả đầu giống từng byte cách cũ |
| 3 | Ô tìm ở trang Ý tưởng với «và» | chỉ duyệt nội dung ý; không lấy mọi kết quả của bản văn |
| 4 | Lọc theo Quyển, theo loại Doc, có và không phân biệt dấu | như cách cũ |
| 5 | Lưu một Chương trong lúc đang tìm | theo luật sẵn có khi chỉ mục đổi |
| 6 | Truyện 20.000 Chương | nhóm đầu đạt, hoặc nêu số đo và lý do chưa đạt |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`, `crates/lilikan-core/src/modules/m01_idea/search.rs` và bộ thử; `src-tauri/src/search/` và `app/src/lib/bridge/tauri-search.ts` chỉ khi dạng số đếm đổi (nêu ở kế hoạch); `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` (thêm số sau khi sửa). Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch**, kèm số đo tách phần: lấy hàng khớp, đối chiếu, đếm, xếp hạng. Câu truy vấn nay xếp hạng **mọi** đoạn khớp trước khi trả hàng đầu: đo riêng bước này; phải đổi thứ tự kết quả mới đạt thì dừng, báo TL. TL nghiêng về: trả nhóm đầu ngay khi đủ `limit`, phần đếm dừng ở một mức trần; không chạy đếm ở nền trong bản đầu.
- Ô tìm Ý tưởng nay gọi với `limit` lớn nhất rồi mới lọc ra ý: đưa điều kiện nguồn vào câu truy vấn. [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) thêm `source_parts` cho đúng việc này: phiếu đó gộp trước thì dùng, chưa thì thêm phần lọc ở đây, bên gộp sau lấy `main`.
- Mức trần là tham số mới ở `tham_so_mac_dinh.toml`: đề xuất ở kế hoạch, TL chốt số.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-08; tới 20 triệu từ, 20.000 Chương.
- **Ngoài miền:** tải thêm quá 100 kết quả (lệnh chưa có trang); tìm mọi Truyện một lượt; đổi cách xếp hạng; câu đọc của điểm nối Timeline khi lưu Chương có 500 neo (81–92 ms, [P-A79](P-A79-neo-khi-chu-trich-lap.md)).

## Tiến độ

- [ ] Kế hoạch và số đo tách phần
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 3 đỏ (vượt mức) trước khi sửa.
- [ ] Bộ thử tìm kiếm sẵn có đạt, không sửa kỳ vọng ngoài dạng số đếm.
- [ ] Bảng số đo trước, sau từ cùng một máy, đúng lệnh ở P-C28.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** đo trên một máy Windows 8 GB.

## Không làm

Đổi giao diện Tìm kiếm ngoài câu số đếm.

## Bàn giao

Điền trước khi mở PR.
