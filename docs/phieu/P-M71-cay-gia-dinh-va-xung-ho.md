# P-M71 · Cây gia đình và xưng hô tự tính

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** `m03_rel`; tab Quan hệ và sơ đồ Phả hệ (8A-8).
- **Bản sửa của** Không có. Phần còn lại của hàng 8A-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 24/12 21:31. Trường Giới tính đã có ([P-M60](P-M60-gioi-tinh-cua-nhan-vat.md)); schema `wiki.v1` có trường `gender` từ 24/12, phiếu này làm phần bên cung cấp. Sửa 25/12 (TL) theo mô phỏng #805, chủ dự án đồng ý 08:26: nhiều đường quan hệ cho một người, vai khi chưa biết người ở giữa là cha hay mẹ, cờ `half` chỉ khi biết đủ cha mẹ, hôn nhân không có khoảng.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #805 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — (`gender` đã có trong schema `wiki.v1`, 24/12); [P-M42](P-M42-quan-he-truc-tiep.md) đã gộp #535, [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md) đã gộp #728; **Mở khóa** 8A-7, 8A-8 (Kế hoạch đợt 4)

## Mục lục đọc

**8 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M71`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 6–40 | 6–40 | 172 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 19–60 | 19–60 | 136 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 66–118 | 66–118 | 203 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 60–235 | 60–235 | 624 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 247–276 | 247–276 | 116 |
| 6 | `docs/thiet-ke/bang/A18-Quan-he-Wiki.dc.html` | dòng 1630–1661 | 1630–1661 | 591 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 88–130 | 88–130 | 126 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 76–106 | 76–106 | 80 |

Hàng cuối là bản chạy thử của A18. Chỗ nào phiếu này khác bản chạy thử thì theo phiếu.


## Mục tiêu

Tác giả chỉ ghi: ông Lạc là cha của Hải và Sơn; Hải là cha của Hạnh; Sơn và Lan là vợ chồng, có con là Tú. Xem từ Hạnh, app tự tính: ông Lạc là **ông nội**, Sơn là **bác hoặc chú**, Lan là **bác hoặc thím**, Tú là **anh, chị hoặc em họ**, mỗi dòng kèm lý do «con của ông Lạc, anh hoặc em của Hải». Khi biết Sơn sinh sau Hải thì còn «chú», «thím», «em họ». Tác giả không nhập «chú» ở đâu cả, và sửa một quan hệ cha con là mọi dòng tính lại.

## Bất biến

1. **Không lưu.** Kết quả tính lúc đọc, từ hai loại mẫu `parent` và `spouse`, nhận theo `builtin_code` nên đổi tên loại không ảnh hưởng. Loại tác giả tự đặt không dùng để suy.
2. **Chỉ dùng quan hệ đang dùng** và hồ sơ không ở Lưu trữ. Không suy xuyên qua hồ sơ đã Lưu trữ.
3. **Không đoán.** Thiếu giới tính hay thứ bậc tuổi thì trả **mọi** từ còn có thể, theo thứ tự cố định của bảng dưới; không chọn thay tác giả, không suy giới tính từ tên. Giới tính «Khác» coi như chưa biết khi chọn từ.
4. **Vai theo cha mẹ, không theo tuổi.** Anh, chị hay em họ theo thứ bậc của cha mẹ hai bên. Hạnh lớn tuổi hơn Tú mà Sơn là anh của Hải thì Tú vẫn là anh hoặc chị họ.
5. **Mỗi người một vai**, là vai gần nhất theo thứ tự bảng dưới. Còn đường khác thì không trả, trừ khi hai đường **cùng hàng** của bảng (Tú là con của cả hai người em; anh em ruột qua cha và qua mẹ) thì gộp: giữ mọi đường, từ là hợp của các đường, theo thứ tự bảng.
6. **Con nuôi.** Quan hệ `parent` có biến thể «nuôi» cho cờ `adopted` ở cha, mẹ, con. Họ hàng qua đường nuôi vẫn tính, kèm cờ đó; nhiều đường thì cờ chỉ bật khi **mọi** đường đều qua nuôi. Nhận bằng `rel_relations.variant` đúng chữ «nuôi»; biến thể lạ coi như ruột.
7. **Cùng cha khác mẹ.** Cả hai bên đều đã ghi đủ hai cha mẹ và chung **đúng một** người thì cờ `half`. Một bên ghi thiếu thì không đánh cờ, vì rất có thể cùng cả hai.
8. **Vợ chồng đã kết thúc.** Quan hệ có **ít nhất một** khoảng và mọi khoảng của quan hệ `spouse` đều có biên cuối khác `ongoing` và khác `unknown` thì cờ `former`; không suy họ hàng bên vợ, chồng qua quan hệ đó. Không có khoảng nào nghĩa là suốt Truyện, không phải đã kết thúc.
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
| 5 | Chưa biết giới tính của người ở giữa (cha hay mẹ) | ông nội, ông ngoại; bác, chú, cậu, cùng một vai `ParentSibling` |
| 6 | Hạnh lớn hơn Tú, Sơn lớn hơn Hải | anh hoặc chị họ |
| 7 | Con nuôi: vai con; vai em họ qua đường nuôi | cờ `adopted` ở cả hai |
| 8 | Hai anh em chung cha, khác mẹ; chỉ ghi chung cha, chưa ghi mẹ | cờ `half`; không cờ, kể cả khi một bên đã ghi đủ cha mẹ |
| 9 | Sơn và Lan hết hôn nhân ở Chương 10 | xem từ Sơn: Lan là vợ, `former`; xem từ Hạnh: Lan không có vai. Hôn nhân không ghi khoảng: không `former` |
| 10 | Lan vừa là vợ của Sơn vừa là em của mẹ Hạnh | vai «anh em của mẹ», một dòng |
| 11 | Lưu trữ quan hệ cha con, hoặc Lưu trữ hồ sơ Hải | Sơn, Tú không còn vai với Hạnh |
| 12 | Đổi tên loại «cha/mẹ của»; có loại tự đặt «cha nuôi của» | vẫn tính; loại tự đặt không tính |
| 13 | Hôn nhân anh em họ (Tú là con của một người anh và một người em của Hải); dữ liệu có vòng cha con (chèn thẳng ở bộ thử) | mỗi người một lần, kết thúc; Tú có hai đường, từ gộp «anh họ, em họ» |
| 14 | Cây từ Hạnh | đủ người nối qua cha mẹ và vợ chồng, đúng đời |
| 15 | Hồ sơ không có quan hệ nào; hồ sơ không phải nhân vật; người đang xem ở Lưu trữ; ID không có; Wiki tắt | rỗng ba ca đầu; `notfound.object`; `contract.provider_off` như `place_tree` |
| 16 | Hồ sơ đã gộp | như ID hiện hành |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (tệp mới, ví dụ `direct/family.rs`) và bộ thử của nó. Thêm `gender` vào thẻ hồ sơ: `contracts/wiki.rs`, `m02_wiki/wiki_reader.rs`, `gia/wiki.v1.json`, và chỗ dựng `ProfileCard` trong bộ thử của M3, M6, M7, M10 (chỉ thêm trường). Không migration, không lệnh Tauri, không đổi `rel.v1`.

## Hợp đồng

- `kinship(tx, wiki, ctx, ego, seniority) -> Vec<Kin>`; `Kin { profile_id, role, terms, adopted, half, former, via }`. `role` là enum theo hàng của bảng, trừ hai hàng «anh em của cha», «anh em của mẹ» dùng chung `ParentSibling` (bên nội hay ngoại nằm ở từ); `terms` là danh sách enum từ, tên tiếng Anh theo nghĩa (ví dụ `PaternalUncleYounger` cho «chú»), không trả chữ tiếng Việt: chữ do giao diện lấy qua `t()`. Mỗi **chữ** hiện ra là một giá trị: «bác» chỉ có một, dù dùng cho nhiều nghĩa. `via: Vec<Vec<Uuid>>`, mỗi đường một chuỗi ID quan hệ từ người đang xem tới người đó, xếp theo ID. Xếp theo bảng rồi ID.
- `seniority` là hàm bên gọi truyền vào, nhận hai hồ sơ, trả lớn hơn, nhỏ hơn hoặc chưa biết. Lõi chưa có năm sinh nên bên gọi hiện truyền «chưa biết»; khi có Lịch thì chỉ thay hàm này.
- `family_tree(tx, wiki, ctx, ego) -> FamilyTree { nodes: [(profile_id, generation)], edges: [relation_id] }`.
- `ProfileCard` thêm `gender: Option<Gender>` theo schema `wiki.v1`; `Gender { Male, Female, Other }` khai ở `contracts/wiki.rs`, nghĩa như `profile_gender` của P-M60 (đi theo chuyển hướng, không ra một mã duy nhất thì trống). Riêng giới tính, `profile_get` đọc cả lô bằng một câu, không gọi `profile_gender` cho từng hồ sơ.
- Giới tính đọc qua `wiki.v1`, không import M2. Nạp cả họ một lần, đọc thẻ theo lô tối đa 500, không truy vấn theo từng người.
- Đọc không chặn khi `wiki.rel` tắt, như các hàm đọc khác của P-M42.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; họ tới 500 người.
- **Ngoài miền:** vai vế theo mốc (người chưa sinh, chưa cưới ở Chương đang xem); cụ, kỵ, cháu cố và họ xa hơn bảng; cách gọi vùng miền; vai vế sư môn (Nâng cao); cách nhân vật thật sự gọi nhau trong lời thoại.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Nạp họ, tính vai, chọn từ
- [x] Cây và đời, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười sáu ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Mỗi giá trị enum từ có ít nhất một ca ra đúng từ đó một mình.
- [x] `profile_get` trả đúng `gender` cho bốn hồ sơ: Nữ, đã đổi tên lựa chọn, lựa chọn tự thêm (trống), đã gộp (theo hồ sơ đích); kết quả đạt `wiki.v1.schema.json`.
- [x] Các ca của P-M42, P-M53 vẫn đạt.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #923, duyệt vòng 2 Đạt, gộp `e636960` 26/12)

## Không làm

Giao diện và khóa dịch (8A-8); lệnh Tauri (8A-7); kiểm chênh tuổi cha con (cần Lịch); thêm năm sinh vào hồ sơ.

## Bàn giao

- **Đã đọc 6/6 mục bước + 8/8 mục phiếu**. Ngoài mục lục, đối chiếu hàng phối ngẫu và ô nghiệm thu CI theo báo cáo, phần cuối profile_gender để dùng chung ánh xạ, DDL rel_spans để dựng ca nhiều khoảng. Xem các đoạn bị góp ý trong terms.rs, family.rs, wiki_reader.rs, bộ thử và xung đột direct.rs.
- **Đã xong** M3 tính vai, đường và đời khi đọc. Anh chị bên mẹ giữ thứ tự cậu, bác, dì. Phối ngẫu theo hàng riêng bác, thím, dượng, mợ. Cây giữ cạnh hôn nhân cũ, suy vai dừng tại đó. Đường ngắn bằng nhau lấy lần gặp đầu khi duyệt rộng theo ID cạnh. M2 dùng chung ánh xạ ở catalog.rs theo góp ý, một truy vấn giới tính mỗi lô. Thẻ giữ Other và bỏ trường khi chưa rõ. Giữ cả removal và family sau rebase.
- **Kiểm** `cargo test -p lilikan-core both_sides` đỏ hai ca B1 trước sửa, trả mợ trước bác cho cả trống và Khác. Sau sửa `cargo test -p lilikan-core --lib family` đạt 25/25, gồm ca kề về tuổi, khoảng đóng kèm ongoing, đảo thứ tự chèn và thẻ Wiki. fmt, Clippy, SQLite, hợp đồng, ba check_*.py và ba lệnh pnpm đạt. Kết quả bộ Rust đầy đủ ghi ở PR.
- **Còn mở** Chỉ gộp khi CI trên đầu nhánh đạt. Để trống ô CI theo B2, [lượt Windows B33 bị lỗi](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51886089090/job/160434591392).
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn. Các quyết định về cây, thứ tự và thẻ đã có ca kiểm.
