# P-G03 · Tên nhân vật đã xác nhận: chữ trở về thì liên kết trở về, và biết được nhắc ở Chương nào

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-40, MD-41 (phần 1). [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) để việc tự gắn lại ngoài phạm vi; đo trên lõi thật: thay hết «Ông Sáu» rồi Hoàn tác thì 4 trên 4 liên kết vẫn mất. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 1.

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) đã gộp #1238); **Mở khóa** [P-E47](P-E47-ten-wiki-trong-vung-viet.md), [P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md)

## Mục lục đọc

**9 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G03`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 79–166 | 79–166 | 390 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 203–350 | 203–350 | 510 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/anchor_save.rs` | dòng 1–42 | 1–42 | 171 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 72–290 | 72–290 | 639 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 210–267 | 210–267 | 204 |
| 6 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 68–125 | 68–125 | 193 |
| 7 | `app/src/lib/features/wiki-usage/PlaceGroups.svelte` | dòng 1–60 | 1–60 | 254 |
| 8 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–60 | 32–60 | 780 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 55–110 | 55–110 | 166 |

## Mục tiêu

Chương 12 có bốn chỗ «Ông Sáu» đã xác nhận. Thay hết thành «Ông Tám», lưu, bấm Hoàn tác, lưu: bốn liên kết trở lại như cũ. Mở hồ sơ Ông Sáu thấy «Nhắc tới ở 8 Chương · gần nhất Chương 15»; bấm ra danh sách, bấm nữa thì tới đúng chỗ.

## Bất biến

1. Chỉ gắn lại khi **cùng đoạn, cùng vị trí, đúng nguyên chữ** đã xác nhận. Khác một trong ba thì để ở phần mất chỗ như nay; không đi tìm chữ ở chỗ khác.
2. Gắn lại giữ nguyên quyết định và hồ sơ; không tạo quyết định mới, không đụng chỗ đã từ chối.
3. Hai neo mất cùng một chỗ, hoặc chỗ đó đã có neo khác: không gắn, giữ mất chỗ.
4. Số Chương chỉ tính liên kết **đã xác nhận** và còn chỗ; khớp chữ không tính (17 §6.9). Đọc từ neo, không lưu bảng thứ hai.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua đường lưu thật; sáu lượt gõ và lưu xen giữa | như Mục tiêu |
| 2 | Xóa cả đoạn rồi Hoàn tác | đoạn cùng ID trở lại thì liên kết trở lại |
| 3 | Thay thành «Ông Tám», gõ thêm trước tên, rồi tự gõ lại «Ông Sáu» | không gắn: vị trí đã khác |
| 4 | Khôi phục phiên bản cũ; phục hồi, nhập gói | theo cùng luật |
| 5 | Neo của Timeline, ghi chú ở cùng đoạn | không đổi hành vi |
| 6 | Đọc «nhắc tới ở» của hồ sơ có ở 40 Chương, một Chương ở Lưu trữ, một bản thảo | theo thứ tự kể; Lưu trữ không tính; bản thảo đứng riêng |
| 7 | Hồ sơ đã gộp; hồ sơ Dùng chung có ở hai Truyện | gồm liên kết của hồ sơ đã gộp; nhóm theo Truyện |
| 8 | Chưa có liên kết nào | không hiện dòng |
| 9 | Truyện 3.000 Chương, 5.000 liên kết của một hồ sơ | số câu SQL không tăng theo số Chương |
| 10 | Chương 20.000 tiếng, 500 liên kết mất chỗ | lưu không chậm quá 10%; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (`text_links`, `anchor_save`, `wiki_reader`, `commands`) và bộ thử; `crates/lilikan-core/src/foundation/n3_editor/anchor.rs`, `anchor/scan.rs` và bộ thử (phiếu cho phép); `src-tauri/src/wiki.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh đọc, phiếu cho phép); `app/src/lib/bridge/`; `app/src/lib/features/wiki-browse/` (một dòng và danh sách); `app/tests/`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch**, nêu vị trí và chữ cũ lấy từ đâu khi neo đã mất.
- **`scan.rs` nay bỏ qua neo đã mất**, nên điểm nối lúc lưu không bao giờ được gọi cho chúng. Phép thử lại chỉ bật cho chủ **và vai neo** đăng ký; vai khác giữ như nay. [P-G01](P-G01-ghi-chu-gan-doan.md), [P-K20](P-K20-nguon-cua-ho-so.md) dùng lại cơ chế này cho vai của mình, theo cùng luật.
- Lệnh đọc `wiki_profile_mentions`: từng Chương, số chỗ, và chỗ đầu tiên để mở; mới nhất theo **thứ tự kể**.
- Màn chép khuôn `PlaceGroups.svelte`, không import chéo thư mục. Wiki tắt: không hiện.
- Không gọi là «có mặt»: chữ trên màn là «Nhắc tới ở … Chương».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12.
- **Ngoài miền:** Có mặt, Được nhắc, Góc nhìn theo cảnh (chờ chủ dự án); thay chữ khi đổi tên hồ sơ ([P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md)).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa; ca 1, 2, 4 đi qua đường lưu thật của N3.
- [ ] Các ca của P-M93 đạt; chỉ đổi kỳ vọng ở ca đưa chữ về như cũ, nếu có.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Vẽ gạch trong vùng viết ([P-E47](P-E47-ten-wiki-trong-vung-viet.md)).

## Bàn giao

Điền trước khi mở PR.
