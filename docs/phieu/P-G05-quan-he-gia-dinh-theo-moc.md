# P-G05 · Quan hệ: ghi được cha mẹ nuôi, gia đình và xưng hô theo mốc, thêm «bạn» và «anh chị em» (lõi)

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Dữ kiện theo mốc.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-46, MD-48, MD-50. TL sửa 30/12 theo mô phỏng [#1292](https://github.com/nguyenvanhoang0/Lilikan/pull/1292). Vòng 2 [#1302](https://github.com/nguyenvanhoang0/Lilikan/pull/1302): TL chốt nốt. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 4, 5.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Mô phỏng** #1302 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-E36](P-E36-lenh-tauri-quan-he.md), [P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md)

## Mục lục đọc

**18 mục · khoảng 6.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G05`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 146–260 | 146–260 | 410 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 30–125 | 30–125 | 302 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 170–258 | 170–258 | 298 |
| 4 | `docs/phieu/P-M71-cay-gia-dinh-va-xung-ho.md` | dòng 30–102 | 30–102 | 1.505 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 1–130 | 1–130 | 501 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 1–234 | 1–234 | 852 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/relations.rs` | dòng 73–250 | 73–250 | 618 |
| 8 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 232–256 | 232–256 | 569 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 65–122 | 65–122 | 206 |
| 10 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/batch.rs` | dòng 28–125 | 28–125 | 365 |
| 11 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/types.rs` | dòng 78–110 | 78–110 | 87 |
| 12 | `crates/lilikan-core/src/contracts/rel.rs` | dòng 75–120 | 75–120 | 165 |
| 13 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 90–133 | 90–133 | 157 |
| 14 | `crates/lilikan-core/src/modules/m03_rel/tests/direct/types.rs` | dòng 7–111 | 7–111 | 264 |
| 15 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 147–171 | 147–171 | 66 |
| 16 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 156–193 | 156–193 | 154 |
| 17 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 187–227 | 187–227 | 133 |
| 18 | `crates/lilikan-core/tests/relations_at.rs` | dòng 1–80 | 1–80 | 246 |

## Mục tiêu

Hạnh đã có cha mẹ ruột. Từ Chương 18, Ông Sáu nhận nuôi Hạnh: ghi được, và ông bà nội ngoại của Hạnh vẫn đúng. Nay lõi trả `max_count_exceeded`, app khuyên gỡ bớt cha hoặc mẹ ruột. Lan cưới Sơn từ Chương 30: hỏi gia đình của Hạnh ở Chương 5 thì chưa có Lan.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai cha mẹ ruột, thêm cha nuôi, mẹ nuôi, cả khi khoảng «Chưa rõ» | ghi được; thêm cha ruột thứ ba thì `max_count_exceeded` |
| 2 | Đủ hai cha mẹ ruột, đổi cha nuôi thành ruột | `max_count_exceeded`, không ghi |
| 3 | Hạnh nhận nuôi chính Ông Sáu, đang là cha nuôi của mình | vẫn báo vòng |
| 4 | Hai anh em cùng cha khác mẹ, một người có thêm cha nuôi | vẫn là cùng cha khác mẹ: chỉ xét cha mẹ ruột |
| 5 | Gỡ rồi lấy lại, gộp hồ sơ, khi có hai ruột và một nuôi | không báo quá số; cờ «quá số lượng» ở M7 cũng vậy |
| 5b | Quan hệ đang vượt số sẵn sau khi gộp hồ sơ: sửa ghi chú | ghi được |
| 5c | Chuyển loại tự đặt «cha nuôi của» sang «cha/mẹ của» | biến thể trống, tức ruột, như nay, trừ khi loại tự đặt cũng có biến thể «nuôi»: có thể báo quá số |
| 6 | Gia đình, xưng hô ở Chương 5, Chương 30, và không gửi mốc | theo khoảng: chưa cưới thì không có cạnh vợ chồng và không suy ra «bác, thím»; ly hôn trước mốc thì «đã kết thúc»; không gửi mốc thì như nay; cả khi khoảng theo cảnh, hai khoảng rời nhau (cưới Chương 1–10, cưới lại từ 40, hỏi 20: «đã kết thúc»), Timeline tắt |
| 7 | Nhận nuôi Chương 18–25, hỏi ở Chương 5, ở Chương 30; khoảng «Chưa rõ» | chưa là cha nuôi; «đã kết thúc», không suy tiếp qua đường đó, giống vợ chồng cũ (chủ dự án chốt 30/12 14:09); cây gia đình vẫn đi qua cạnh đó như hôn nhân cũ, cạnh mang cờ; «Chưa rõ» vẫn trả, kèm dấu chưa rõ |
| 8 | Thêm «bạn của», «anh chị em của» | hai loại mẫu không hướng; «anh chị em của» **không** vào cây gia đình, không suy xưng hô |
| 9 | Truyện đã gieo loại mẫu từ trước, gọi `seed_types` lần nữa | có thêm đúng hai loại; tác giả đã tự tạo loại cùng tên sau bỏ dấu thì không thêm |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` và bộ thử; `crates/lilikan-core/src/modules/m07_facts/relations.rs` (chỉ phép đếm quá số, phiếu cho phép); `crates/lilikan-core/src/contracts/rel.rs` (một hàm thuần, không đổi kiểu); `crates/lilikan-core/tests/relations_at.rs` (một ca); bảng loại ở đặc tả 30/11 §4.3 (hai dòng và một câu). Không migration, không lệnh Tauri.

## Hợp đồng

- Với loại dựng sẵn `parent`, tối đa 2 chỉ đếm biến thể **không phải** nuôi. Một hàm thuần ở `contracts/rel.rs` quyết định «cạnh này có tính vào tối đa không» từ mã loại và biến thể; ghi, sửa biến thể, lấy lại, **chuyển loại** (`removal/batch.rs`), gộp và M7 cùng dùng. `edit_relation` đọc quan hệ trong kho, chỉ kiểm khi cạnh đổi từ «không tính» sang «có tính» và đang dùng; đang gỡ thì để lượt lấy lại kiểm. Luật không vòng giữ cho cả hai biến thể.
- `kinship`, `family_tree` nhận thêm mốc là Chương, có thể trống. Tách phép xét khoảng của `direct/places.rs` thành hàm chung của M3, nhận dãy đơn vị kể để hiểu biên theo cảnh (cách đọc ở `ranks/read.rs`, chạy cả khi Timeline tắt), trả **bốn** kết quả: chưa tới, chắc chắn, chưa rõ, đã qua. Hàm của M7 giữ nguyên vì M3 không import được; thêm một ca ở `crates/lilikan-core/tests/relations_at.rs` so hai hàm ở Chương một đơn vị («chưa tới», «đã qua» đều ứng với «ngoài khoảng» của M7). Nơi chốn giữ chữ ký và kết quả như nay, chưa hiểu biên theo cảnh. Có hiệu lực ở bất kỳ cảnh nào của Chương thì tính là có. Nhiều khoảng thì lấy theo thứ tự: chắc chắn, chưa rõ, đã qua, chưa tới. Bắt đầu Chương 5, kết thúc chưa rõ, hỏi đúng Chương 5: chắc chắn, như M7. Biên cảnh khi Timeline tắt: chưa rõ. `kinship`, `family_tree` nhận bên cung cấp Timeline; phép xét cần cả đơn vị **đầu và cuối** của Chương. Cha mẹ ruột không xét khoảng.
- Mỗi người và mỗi cạnh trả về mang `certain`, cùng tên với cây nơi chốn; mỗi **cạnh** của cây mang thêm `former` («đã kết thúc»), để P-E36 không phải tự tính; người có một đường chắc chắn thì là chắc chắn.
- Hai loại mới ở họ 17: `friend` «bạn của», `sibling` «anh chị em của»; hai đầu là Nhân vật hoặc Sinh vật, không giới hạn số. Chỉ hai loại này so tên bỏ dấu khi gieo; loại cũ giữ phép so nay, để loại «Yếu» của tác giả không chặn mất «yêu».
- Không đổi `rel.v1` ngoài tập loại.
- [P-M84](P-M84-codec-goi-quan-he.md) (#1199) đang sửa `m03_rel/` để thêm codec: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 500 quan hệ mỗi hồ sơ.
- **Ngoài miền:** hai vợ, hai sư phụ cùng lúc (chủ dự án chốt 30/12: chỉ nhắc, P-G06); ai lớn tuổi hơn; mốc theo Lịch; tạo hàng loạt.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 4, 6 đỏ trước khi sửa.
- [x] Bộ thử của P-M42, P-M52, P-M53, P-M68, P-M71 đạt; chỉ đổi kỳ vọng ở ca nói tối đa hai cha mẹ gồm cả nuôi và ở `seeds_once` (thêm hai loại), kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1354 đã duyệt Đạt.

## Không làm

Màn ([P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md), [P-E38](P-E38-noi-man-quan-he.md)).

## Bàn giao

- **Đã đọc 18/18 mục phiếu, 12/12 mục bước, 1/1 mục `ma-rust`.** Đọc thêm: phần còn lại của `m03_rel/direct*`, `ranks/read.rs`, `catalog.rs` và bộ thử của chúng, vì chữ ký và phép đếm đổi ở đó; mô phỏng #1302.
- **Đã xong:**
  - `counts_toward_limit` ở `contracts/rel.rs` là chỗ duy nhất quyết định cạnh nào chiếm chỗ. Ghi, đổi biến thể, lấy lại, chuyển loại, gộp và cờ của M7 cùng dùng.
  - `direct/coverage.rs` xét khoảng, trả bốn kết quả. Nơi chốn dùng lại, giữ kết quả cũ.
  - `kinship`, `family_tree` nhận thêm Timeline và Chương. `Kin`, người và cạnh của cây có `certain`; cạnh có thêm `former`.
  - Hai loại mẫu `friend`, `sibling`.
- **Bộ thử:** ca 1, 2, 3, 5, 5b, 5c, 8, 9 ở `tests/direct/adoption.rs`; ca 4, 6, 7, 8 ở `tests/direct/family/moments.rs`; ca so với M7 và cờ quá số ở `tests/relations_at.rs`. Trả mã về luật cũ thì 20 ca đỏ. Ca 3 là hồi quy, xanh trên mã cũ. Ca 2 kiểm riêng bằng cách bỏ phép kiểm ở `edit_relation`.
- **Kỳ vọng cũ đã đổi:** chỉ `seeds_once` (thêm hai loại). Hàm dựng của bộ thử P-M71 đổi theo chữ ký mới, câu kiểm giữ nguyên.
- **Ngoài đúng chữ của Phạm vi sửa:** `relations_at.rs` thêm hai ca thay vì một, vì cờ của M7 chỉ dựng được ở đó. Đặc tả §4.3 thêm «không tính nuôi» vào dòng cha/mẹ, nếu không bảng trái với luật mới.
- **Chỗ cần biết:** quan hệ đang gỡ vẫn không sửa được biến thể (`input.invalid`), như trước. Đổi nuôi sang ruột chỉ kiểm quá số, không kiểm vòng, vì đổi biến thể không sinh vòng mới. Mốc không có vị trí kể trả `input.invalid` ở `chapter_id`, như cây nơi chốn.
- **Trùng tệp:** ghép thử với #1199 không xung đột. Bên gộp sau lấy `main`.
- **Câu hỏi cho TL:**
  1. Không gửi mốc thì `certain` luôn là đúng, kể cả khoảng «Chưa rõ», vì phiếu ghi «như nay». Cây nơi chốn thì trả chưa chắc. Có cần giống nhau không?
  2. Nhận nuôi đã kết thúc: không suy tiếp họ hàng, theo lựa chọn của TL, còn chờ chủ dự án xác nhận.
- **Tiêu hao:** 1 phiên. Không có số đo hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1354 đã gộp vào `main` qua PR ghép #1415. Chủ dự án chốt 30/12 14:09: nhận nuôi đã kết thúc vẫn hiện, không suy tiếp họ hàng; vợ chồng, sư phụ thứ hai chỉ nhắc ([P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md)). Mục Nên sửa (ca «Yếu») cũng vào P-G06.
