# P-G05 · Quan hệ: ghi được cha mẹ nuôi, gia đình và xưng hô theo mốc, thêm «bạn» và «anh chị em» (lõi)

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Dữ kiện theo mốc.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-46, MD-48, MD-50.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E36](P-E36-lenh-tauri-quan-he.md), [P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md)

## Mục lục đọc

**8 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G05`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 60–130 | 60–130 | 269 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 1–110 | 1–110 | 364 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 146–260 | 146–260 | 410 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 30–125 | 30–125 | 302 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 170–258 | 170–258 | 298 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/relations.rs` | dòng 195–250 | 195–250 | 140 |
| 7 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 232–270 | 232–270 | 855 |
| 8 | `docs/phieu/P-M71-cay-gia-dinh-va-xung-ho.md` | dòng 30–102 | 30–102 | 1.505 |

## Mục tiêu

Hạnh đã có cha mẹ ruột. Từ Chương 18, Ông Sáu nhận nuôi Hạnh: ghi được, và ông bà nội ngoại của Hạnh vẫn đúng. Nay lõi trả `max_count_exceeded`, app khuyên gỡ bớt cha hoặc mẹ ruột. Lan cưới Sơn từ Chương 30: hỏi gia đình của Hạnh ở Chương 5 thì chưa có Lan.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai cha mẹ ruột, thêm cha nuôi, mẹ nuôi, cả khi khoảng «Chưa rõ» | ghi được; thêm cha ruột thứ ba thì `max_count_exceeded` |
| 2 | Đủ hai cha mẹ ruột, đổi cha nuôi thành ruột | `max_count_exceeded`, không ghi |
| 3 | Hạnh nhận nuôi chính Ông Sáu, đang là cha nuôi của mình | vẫn báo vòng |
| 4 | Hai anh em cùng cha khác mẹ, một người có thêm cha nuôi | vẫn là cùng cha khác mẹ: chỉ xét cha mẹ ruột |
| 5 | Gỡ rồi lấy lại, gộp hồ sơ, nhập gói có hai ruột và một nuôi | không báo quá số; cờ «quá số lượng» ở M7 cũng vậy |
| 6 | Gia đình, xưng hô ở Chương 5, Chương 30, và không gửi mốc | theo khoảng: chưa cưới thì không có cạnh vợ chồng và không suy ra «bác, thím»; ly hôn trước mốc thì «đã kết thúc»; không gửi mốc thì như nay |
| 7 | Nhận nuôi từ Chương 18, hỏi ở Chương 5; khoảng «Chưa rõ» | chưa là cha nuôi; «Chưa rõ» vẫn trả, kèm dấu chưa rõ |
| 8 | Thêm «bạn của», «anh chị em của» | hai loại mẫu không hướng; «anh chị em của» **không** vào cây gia đình, không suy xưng hô |
| 9 | Truyện đã gieo loại mẫu từ trước, gọi `seed_types` lần nữa | có thêm đúng hai loại; tác giả đã tự tạo loại cùng tên sau bỏ dấu thì không thêm |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` và bộ thử; `crates/lilikan-core/src/modules/m07_facts/relations.rs` (chỉ phép đếm quá số, phiếu cho phép); bảng loại ở đặc tả 30/11 §4.3 (hai dòng và một câu). Không migration, không lệnh Tauri.

## Hợp đồng

- Với loại dựng sẵn `parent`, tối đa 2 chỉ đếm biến thể **không phải** nuôi. Một chỗ quyết định «cạnh này có tính vào tối đa không», cả ghi, sửa biến thể, lấy lại, đọc và M7 cùng dùng. Luật không vòng giữ cho cả hai biến thể.
- `kinship`, `family_tree` nhận thêm mốc là Chương, có thể trống. Xét khoảng bằng đúng hàm mà đọc quan hệ theo mốc đang dùng, không viết phép so thứ hai. Cha mẹ ruột không xét khoảng.
- Hai loại mới ở họ 17: `friend` «bạn của», `sibling` «anh chị em của»; hai đầu là Nhân vật hoặc Sinh vật, không giới hạn số.
- Không đổi `rel.v1` ngoài tập loại.
- [P-M84](P-M84-codec-goi-quan-he.md) (#1199) đang sửa `m03_rel/` để thêm codec: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 500 quan hệ mỗi hồ sơ.
- **Ngoài miền:** hai vợ, hai sư phụ cùng lúc (chờ chủ dự án: chặn hay chỉ nhắc); ai lớn tuổi hơn; mốc theo Lịch; tạo hàng loạt.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 6 đỏ trước khi sửa.
- [ ] Bộ thử của P-M42, P-M52, P-M71 đạt; chỉ đổi kỳ vọng ở ca nói tối đa hai cha mẹ gồm cả nuôi, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md), [P-E38](P-E38-noi-man-quan-he.md)).

## Bàn giao

Điền trước khi mở PR.
