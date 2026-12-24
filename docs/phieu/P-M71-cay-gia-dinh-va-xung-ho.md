# P-M71 · Cây gia đình và xưng hô tự tính

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** `m03_rel`; tab Quan hệ và sơ đồ Phả hệ (8A-8).
- **Bản sửa của** Không có. Phần còn lại của hàng 8A-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 24/12 21:31. Trường Giới tính đã có ([P-M60](P-M60-gioi-tinh-cua-nhan-vat.md)); schema `wiki.v1` có trường `gender` từ 24/12, phiếu này làm phần bên cung cấp.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — (`gender` đã có trong schema `wiki.v1`, 24/12); [P-M42](P-M42-quan-he-truc-tiep.md) đã gộp #535, [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md) đã gộp #728; **Mở khóa** 8A-7, 8A-8 (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M71`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 6–40 | 6–40 | 172 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 19–60 | 19–60 | 136 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 66–118 | 66–118 | 203 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 1–120 | 1–120 | 422 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 168–197 | 168–197 | 128 |
| 6 | `docs/thiet-ke/bang/A18-Quan-he-Wiki.dc.html` | dòng 1630–1661 | 1630–1661 | 591 |

Hàng cuối là bản chạy thử của A18. Chỗ nào phiếu này khác bản chạy thử thì theo phiếu.


## Mục tiêu

Tác giả chỉ ghi: ông Lạc là cha của Hải và Sơn; Hải là cha của Hạnh; Sơn và Lan là vợ chồng, có con là Tú. Xem từ Hạnh, app tự tính: ông Lạc là **ông nội**, Sơn là **bác hoặc chú**, Lan là **bác hoặc thím**, Tú là **anh, chị hoặc em họ**, mỗi dòng kèm lý do «con của ông Lạc, anh hoặc em của Hải». Khi biết Sơn sinh sau Hải thì còn «chú», «thím», «em họ». Tác giả không nhập «chú» ở đâu cả, và sửa một quan hệ cha con là mọi dòng tính lại.

## Bất biến

1. **Không lưu.** Kết quả tính lúc đọc, từ hai loại mẫu `parent` và `spouse`, nhận theo `builtin_code` nên đổi tên loại không ảnh hưởng. Loại tác giả tự đặt không dùng để suy.
2. **Chỉ dùng quan hệ đang dùng** và hồ sơ không ở Lưu trữ. Không suy xuyên qua hồ sơ đã Lưu trữ.
3. **Không đoán.** Thiếu giới tính hay thứ bậc tuổi thì trả **mọi** từ còn có thể, theo thứ tự cố định của bảng dưới; không chọn thay tác giả, không suy giới tính từ tên. Giới tính «Khác» coi như chưa biết khi chọn từ.
4. **Vai theo cha mẹ, không theo tuổi.** Anh, chị hay em họ theo thứ bậc của cha mẹ hai bên. Hạnh lớn tuổi hơn Tú mà Sơn là anh của Hải thì Tú vẫn là anh hoặc chị họ.
5. **Mỗi người một vai**, là vai gần nhất theo thứ tự bảng dưới. Còn đường khác thì không trả, trừ khi hai đường **cùng hàng** của bảng (Tú là con của cả hai người em) thì gộp lý do.
6. **Con nuôi.** Quan hệ `parent` có biến thể «nuôi» cho cờ `adopted` ở cha, mẹ, con. Họ hàng qua đường nuôi vẫn tính, kèm cờ đó.
7. **Cùng cha khác mẹ.** Hai anh em có tập cha mẹ khác nhau mà chung một người thì cờ `half`. Chỉ biết một người ở cả hai bên thì không đánh cờ.
8. **Vợ chồng đã kết thúc.** Mọi khoảng của quan hệ `spouse` đều có biên cuối khác `ongoing` và khác `unknown` thì cờ `former`; không suy họ hàng bên vợ, chồng qua quan hệ đó.
9. **Không vòng vô hạn.** Dữ liệu có vòng hay hôn nhân trong họ vẫn trả kết quả, mỗi người một lần.
10. **Đời** của cây: người đang xem là 0, cha mẹ −1, con +1, vợ chồng và anh em cùng đời. Lấy theo đường ngắn nhất.

**Bảng vai**, theo thứ tự ưu tiên. «Lớn», «nhỏ» là thứ bậc so với cha, mẹ, hoặc so với người đang xem ở hàng anh em.

| Vai | Từ có thể |
|---|---|
| cha mẹ | cha, mẹ |
| con | con trai, con gái |
| vợ chồng | chồng, vợ |
| anh em ruột | anh trai, chị gái, em trai, em gái |
| ông bà | ông nội, bà nội, ông ngoại, bà ngoại |
| cháu của ông bà | cháu nội, cháu ngoại |
| anh em của cha | bác (lớn), chú (nhỏ, nam), cô (nhỏ, nữ) |
| anh em của mẹ | cậu (nam), bác (nữ, lớn), dì (nữ, nhỏ) |
| vợ chồng của người ở hai hàng trên | bác → bác, chú → thím, cô → dượng, cậu → mợ, dì → dượng |
| con của anh em của cha, mẹ | anh họ, chị họ, em họ |
| con của anh em | cháu |
| vợ chồng của anh em | chị dâu, anh rể, em dâu, em rể |
| cha mẹ của vợ, chồng | bố chồng, mẹ chồng, bố vợ, mẹ vợ |
| vợ chồng của con | con dâu, con rể |

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, chưa biết ai lớn hơn | đúng tập từ như Mục tiêu, kèm lý do |
| 2 | Ca 1, Sơn nhỏ hơn Hải | chú, thím, em họ |
| 3 | Mỗi hàng của bảng vai, đủ giới tính và thứ bậc | đúng một từ |
| 4 | Ca 3, bỏ giới tính của người được gọi; rồi đặt «Khác» | đủ các từ còn có thể, như nhau ở hai lần |
| 5 | Chưa biết giới tính của người ở giữa (cha hay mẹ) | ông nội, ông ngoại; bác, chú, cậu |
| 6 | Hạnh lớn hơn Tú, Sơn lớn hơn Hải | anh hoặc chị họ |
| 7 | Con nuôi: vai con; vai em họ qua đường nuôi | cờ `adopted` ở cả hai |
| 8 | Hai anh em chung cha, khác mẹ; chỉ ghi chung cha, chưa ghi mẹ | cờ `half`; không cờ |
| 9 | Sơn và Lan hết hôn nhân ở Chương 10 | xem từ Sơn: Lan là vợ, `former`; xem từ Hạnh: Lan không có vai |
| 10 | Lan vừa là vợ của Sơn vừa là em của mẹ Hạnh | vai «anh em của mẹ», một dòng |
| 11 | Lưu trữ quan hệ cha con, hoặc Lưu trữ hồ sơ Hải | Sơn, Tú không còn vai với Hạnh |
| 12 | Đổi tên loại «cha/mẹ của»; có loại tự đặt «cha nuôi của» | vẫn tính; loại tự đặt không tính |
| 13 | Hôn nhân anh em họ; dữ liệu có vòng cha con (chèn thẳng ở bộ thử) | mỗi người một lần, kết thúc |
| 14 | Cây từ Hạnh | đủ người nối qua cha mẹ và vợ chồng, đúng đời |
| 15 | Hồ sơ không có quan hệ nào; hồ sơ không phải nhân vật; ID không có | rỗng; rỗng; `notfound.object` |
| 16 | Hồ sơ đã gộp | như ID hiện hành |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (tệp mới, ví dụ `direct/family.rs`) và bộ thử của nó. Thêm `gender` vào thẻ hồ sơ: `contracts/wiki.rs`, `m02_wiki/wiki_reader.rs`, `gia/wiki.v1.json`, và chỗ dựng `ProfileCard` trong bộ thử của M3, M6, M7, M10 (chỉ thêm trường). Không migration, không lệnh Tauri, không đổi `rel.v1`.

## Hợp đồng

- `kinship(tx, wiki, ctx, ego, seniority) -> Vec<Kin>`; `Kin { profile_id, role, terms, adopted, half, former, via }`. `role` là enum theo hàng của bảng; `terms` là danh sách enum từ, tên tiếng Anh theo nghĩa (ví dụ `PaternalUncleYounger` cho «chú»), không trả chữ tiếng Việt: chữ do giao diện lấy qua `t()`. `via` là chuỗi ID quan hệ đã dùng, từ người đang xem tới người đó. Xếp theo bảng rồi ID.
- `seniority` là hàm bên gọi truyền vào, nhận hai hồ sơ, trả lớn hơn, nhỏ hơn hoặc chưa biết. Lõi chưa có năm sinh nên bên gọi hiện truyền «chưa biết»; khi có Lịch thì chỉ thay hàm này.
- `family_tree(tx, wiki, ctx, ego) -> FamilyTree { nodes: [(profile_id, generation)], edges: [relation_id] }`.
- `ProfileCard` thêm `gender: Option<Gender>` theo schema `wiki.v1`; `Gender { Male, Female, Other }` khai ở `contracts/wiki.rs`, nghĩa như `profile_gender` của P-M60 (đi theo chuyển hướng, không ra một mã duy nhất thì trống). `profile_get` đọc cả lô bằng một câu, không gọi `profile_gender` cho từng hồ sơ.
- Giới tính đọc qua `wiki.v1`, không import M2. Nạp cả họ một lần, không truy vấn theo từng người.
- Đọc không chặn khi `wiki.rel` tắt, như các hàm đọc khác của P-M42.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; họ tới 500 người.
- **Ngoài miền:** vai vế theo mốc (người chưa sinh, chưa cưới ở Chương đang xem); cụ, kỵ, cháu cố và họ xa hơn bảng; cách gọi vùng miền; vai vế sư môn (Nâng cao); cách nhân vật thật sự gọi nhau trong lời thoại.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Nạp họ, tính vai, chọn từ
- [ ] Cây và đời, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười sáu ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Mỗi từ trong bảng vai có ít nhất một ca ra đúng từ đó một mình.
- [ ] `profile_get` trả đúng `gender` cho bốn hồ sơ: Nữ, đã đổi tên lựa chọn, lựa chọn tự thêm (trống), đã gộp (theo hồ sơ đích); kết quả đạt `wiki.v1.schema.json`.
- [ ] Các ca của P-M42, P-M53 vẫn đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện và khóa dịch (8A-8); lệnh Tauri (8A-7); kiểm chênh tuổi cha con (cần Lịch); thêm năm sinh vào hồ sơ.

## Bàn giao
