# P-G04 · Duyệt Wiki gợi ý tên hay gặp mà chưa có hồ sơ

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-42. A6, A7 có bước «Hồ sơ mới»; [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) để phần này ngoài miền. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 3, 4, 9.

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md); **Mở khóa** [P-E48](P-E48-man-duyet-wiki-sau-chuong.md)

## Mục lục đọc

**4 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G04`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A7-Duyet-Wiki-sau-chuong.md` | dòng 40–80 | 40–80 | 627 |
| 2 | `docs/phieu/P-K05-ung-vien-ten-wiki-trong-chuong.md` | dòng 28–80 | 28–80 | 1.457 |
| 3 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 128–148 | 128–148 | 116 |
| 4 | `app/src/lib/features/writing-checks/sample.ts` | dòng 1–60 | 1–60 | 879 |

## Mục tiêu

Tác giả viết mười Chương, chưa lập hồ sơ nào, bật Wiki rồi mở Duyệt Wiki ở Chương 10. Số chỗ đếm trong **Chương đang duyệt**. Bước «Hồ sơ mới» gợi ý «Chị Năm · 14 chỗ», «Hạnh · 9 chỗ». Bấm một cái là tạo hồ sơ và gắn các chỗ đó.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | «Hôm sau», «Rồi», «Nhưng» đứng đầu câu nhiều lần | không gợi ý: chỉ tính cụm viết hoa **giữa câu**; đã có thì chỗ đầu câu cộng vào số |
| 2b | «chị Năm», «ông Sáu» giữa câu, tiếng đầu viết thường | ghép với từ xưng hô thành «Chị Năm», «Ông Sáu», cộng cả dạng viết hoa ở đầu câu |
| 3 | «Chị Năm» và «Năm» | gợi ý cụm dài; cụm ngắn chỉ khi tự nó đủ số lần ở chỗ khác |
| 4 | Trùng tên, tên khác của hồ sơ đã có, kể cả ở Lưu trữ | không gợi ý |
| 5 | «Bỏ qua» một cụm ở Chương 10, duyệt Chương 11; rồi lấy lại | không hỏi lại trong cả Truyện; lấy lại thì có gợi ý lại; không tạo việc ở Cần xử lý |
| 6 | Hai lần gặp; mười hai cụm đủ điều kiện | không gợi ý; tối đa mười cụm, nhiều chỗ nhất trước |
| 7 | Tên người nước ngoài, có gạch nối; viết hoa cả câu («KHÔNG!») | nhận tên; bỏ câu viết hoa hết |
| 8 | Chương 20.000 tiếng | dưới 300 ms ở bản phát hành; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; `src-tauri/src/wiki.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `wiki_candidate_list`, hai loại quyết định của `wiki_candidate_decide`, phiếu cho phép); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (hai tham số ở Hợp đồng); tệp sinh. Không migration: «bỏ qua» dùng `wiki_suggestion_marks`.

## Hợp đồng

- Luật cố định, không AI, chỉ đọc. Tham số `ten_moi_so_lan = 3`, `ten_moi_toi_da = 10`, nhóm `[wiki]` (chưa có nhóm thì tạo; `thu`).
- Trả qua `wiki_candidate_list`, phần riêng `new_names`: cụm chữ, số chỗ, các vùng. Tạo hồ sơ và gắn chỗ đi qua `wiki_candidate_decide` như bước Hồ sơ mới.
- **Từ xưng hô:** danh sách ngắn cố định trong mã (ông, bà, chị, anh, em, cô, chú, bác, dì, cậu, mợ, thím, thầy, cụ, lão). Từ viết thường đứng ngay trước một tiếng viết hoa thì ghép thành một cụm. «Đầu câu» theo cùng luật với [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) Bất biến 4.
- **Bỏ qua, lấy lại** là hai loại quyết định mới của `wiki_candidate_decide`. Dấu ghi ở Chương đang duyệt (`wiki_suggestion_marks` bắt buộc có `doc_id`), khóa là chữ đã chuẩn hóa, tiền tố khác `cand:`; lúc đọc thì xét mọi Chương của Truyện. Phần `new_names` trả kèm các cụm đã bỏ qua.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-12; tiếng Việt, tiếng Anh.
- **Ngoài miền:** gợi ý khi đang gõ; đoán loại hồ sơ; gộp cách gọi khác nhau của một người; giữ dấu «bỏ qua» khi Chương ghi dấu bị xóa vĩnh viễn; đếm trên nhiều Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca. Chạy trên Chương mẫu ở `writing-checks/sample.ts` với danh sách hồ sơ trống: ra «Hạnh» và «Ông Sáu»; ghi kết quả vào Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E48](P-E48-man-duyet-wiki-sau-chuong.md)).

## Bàn giao

Điền trước khi mở PR.
