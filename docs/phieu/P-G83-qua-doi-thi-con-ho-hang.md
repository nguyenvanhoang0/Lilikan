# P-G83 · Vợ chồng, cha mẹ nuôi: qua đời thì họ hàng vẫn gọi như cũ, chấm dứt mới hết (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** cây gia đình, xưng hô, quan hệ của hồ sơ.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 48 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). Nguyên văn: «qua đời thì còn, chấm dứt mới hết». MD-319. TL sửa 1/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0730.md). TL sửa 31/12 theo mô phỏng [#1795](https://github.com/nguyenvanhoang0/Lilikan/pull/1795). Hai ca thử ở Nghiệm thu từ báo cáo duyệt [#1811](https://github.com/nguyenvanhoang0/Lilikan/pull/1811).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5, N10), Hợp đồng · **Mô phỏng** #1795 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md) đã gộp #1499) ([P-G78](P-G78-me-ke-em-chong-co-ten-goi.md) đã gộp #1811); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**9 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G83`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 20–110 | 20–110 | 312 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/package/wire.rs` | dòng 40–110 | 40–110 | 268 |
| 3 | `docs/phieu/P-G06-quan-he-ket-thuc-truoc-truyen.md` | dòng 29–60 | 29–60 | 595 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 1–215 | 1–215 | 678 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 222–380 | 222–380 | 664 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/direct/family/types.rs` | dòng 118–165 | 118–165 | 179 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/coverage.rs` | dòng 1–45 | 1–45 | 275 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/commands.rs` | dòng 85–105 | 85–105 | 78 |
| 9 | `crates/lilikan-core/src/contracts/rel.rs` | dòng 60–80 | 60–80 | 91 |

## Mục tiêu

Chú Tám mất ở Chương 20. Từ Chương 21 Hạnh vẫn gọi vợ chú là «thím», và cây gia đình ghi bà là vợ của chú Tám đã mất. Ở nhà khác, cô chú ly hôn ở Chương 20: từ Chương 21 người kia không còn là «thím». Nay cả hai trường hợp đều mất tiếng gọi, và vợ của người đã mất thành «vợ cũ».

## Bất biến

1. Khoảng không ghi lý do thì đọc y như nay: là **chấm dứt**. Không tự đổi dữ liệu cũ.
2. «Một người qua đời» chỉ giữ tiếng gọi và đường nối. Quan hệ **vẫn kết thúc** ở mốc đó: không tính vào «đang cùng lúc», không chặn người còn lại lấy vợ, lấy chồng.
3. App không tự suy ai đã mất từ dữ kiện hay từ bài viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu, nhìn ở Chương 20 và 21 | như Mục tiêu |
| 2 | Nhìn từ chính người vợ ở Chương 21, lý do qua đời; chấm dứt | «chồng», có dấu `ended_by_death`; «chồng cũ» như nay |
| 3 | Chồng Hạnh mất, nhìn từ Hạnh: cha mẹ, em trai của chồng | vẫn «cha chồng», «mẹ chồng», «em chồng» |
| 4 | Chồng Hạnh mất, Hạnh lấy Minh ở Chương 30 | có cả hai nhà; không có câu nhắc «cũng đang là chồng của» |
| 5 | Vợ đầu của chú Tám mất **trước truyện** ([P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md)), chú lấy vợ hai | cả hai là «thím», người đầu có dấu đã mất. Không ghi lý do thì như P-G06: chỉ một «thím» |
| 6 | Mẹ kế mất; cha mất | vẫn «mẹ kế» ([P-G78](P-G78-me-ke-em-chong-co-ten-goi.md) ca 5 chỉ còn áp cho chấm dứt) |
| 6b | Vợ đầu của cha Hạnh mất **trước** khi cha lấy mẹ Hạnh; chồng đầu đã mất của mẹ | không phải «mẹ kế», «cha dượng»: trả đường đi để màn ghi «vợ đã mất của cha». Chỉ gọi «mẹ kế» qua cạnh qua đời khi biết chắc hôn nhân đó bắt đầu **sau** hôn nhân của cha mẹ ruột; trước, hay chưa rõ, thì đường đi. «Biết chắc» là **cả hai** hôn nhân có mốc đầu xếp được; không ghi khoảng, đầu chưa rõ, hay «trước truyện» là chưa rõ |
| 7 | Cha **nuôi** qua đời; thôi nhận nuôi | vẫn «cha nuôi», kể cả khi mất **trước truyện**: có trong cây, kèm dấu đã mất; thôi nhận nuôi thì như nay |
| 8 | Ly hôn ở Chương 20, người kia mất ở Chương 30; cưới lại rồi một người mất (hai khoảng) | đã chấm dứt trước thì hết; xét **khoảng muộn nhất đã qua** của quan hệ |
| 8b | Ca 1, 5, 8 khi xem «Mọi lúc», không chọn Chương | xét khoảng cuối theo thứ tự kể, cùng kết quả với Chương cuối Truyện |
| 9 | Ghi lý do cho quan hệ không phải vợ chồng hay cha mẹ nuôi | nhận và giữ, chỉ để hiện; không đổi luật nào |
| 10 | Ghi lý do cho khoảng chưa kết thúc, hoặc kết thúc «Chưa rõ» | chưa kết thúc: `input.invalid`; «Chưa rõ»: nhận |
| 11 | Đổi lý do rồi Hoàn tác; gộp hồ sơ rồi bỏ gộp; gỡ quan hệ rồi lấy lại | lý do đi theo, về đúng giá trị cũ |
| 12 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ; bản app cũ đọc gói mới | đủ; trống; không hỏng |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` gồm phần gói, và bộ thử; `contracts/rel.rs`, `docs/phat-trien/hop-dong/` (mô tả, schema, bản giả của `rel.v1`; `lenh_nen_v0.toml`, chỉ trường mới), phiếu cho phép; **một** migration ở `docs/phat-trien/sqlite/workspace/m03_rel/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (mã lý do); `crates/lilikan-core/src/modules/m07_facts/relations.rs` và `tests/states/relation_cases.rs` (chỉ dựng kiểu); `src-tauri/src/relation.rs` nếu cần; `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Cột `end_reason` ở `rel_spans`, chữ, trống được, không `CHECK IN`. Mã duy nhất ở bản này: `death`. Trống là chấm dứt.
- `RelSpan` thêm `end_reason`, trường tùy chọn, ở mọi lệnh đang nhận và trả khoảng (`rel_create`, `rel_update`, `rel_spans_set`, `seen`); dạng phẳng trong nhật ký gộp và dạng trong gói thêm trường này, vắng khi trống.
- Cây gia đình: cạnh đã qua vì `death` thì **đi tiếp được** như cạnh còn hiệu lực; cạnh đã qua vì lý do khác giữ luật nay. Người đi tới bằng đường có cạnh như vậy không mang `former`, mà mang cờ mới `ended_by_death`. `FamilyEdge` cũng có cờ này.
- [P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md) đã gộp thì lượt chuyển mốc phải giữ lý do kết thúc; thêm một ca.
- Thứ tự chọn đường: chắc chắn còn hiệu lực, chưa rõ, qua đời, rồi chấm dứt. Vai tính được qua đường còn hiệu lực luôn thắng.
- Chặng của `path` ở P-G78 (`ended`) thêm cùng cờ, để màn ghi «vợ của chú Tám (đã mất)» thay vì «vợ cũ».
- Chữ ở màn là «Chấm dứt» và «Một người qua đời» ([P-E38](P-E38-noi-man-quan-he.md)).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** nói rõ ai trong hai người đã mất; tự kết thúc các quan hệ khác của người đã mất.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai chỗ bộ thử P-G78 còn hở (`family/paths.rs`): ca «nhận nuôi trước Truyện không bao giờ là đường đi» phải đỏ khi bỏ bộ lọc `before_story`; thêm ca có **hai** đường mẹ kế đang ẩn, chọn đúng đường chắc chắn.
- [x] Mọi ca của Bảng ca; ca 1, 2, 3, 5, 7 đỏ trước khi sửa. Bộ thử của P-M71, P-G06, P-G78 đạt, không đổi kỳ vọng: chưa ghi lý do thì ca 3 của P-G06 như cũ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Họ hàng bên thông gia; xưng hô theo vùng.

## Bàn giao

- **Đã đọc** 9/9. Đọc thêm: phần còn lại của `m03_rel/direct/` và `package/`; báo cáo mô phỏng #1795; Bảng ca của P-G78.
- **Đã xong:** khoảng của quan hệ nhớ `end_reason` (migration `m03_rel/0009`, lệnh, `seen`, nhật ký gộp, gói, `rel.v1`; vắng khi trống). Cây gia đình và xưng hô đi tiếp qua cạnh `death`, mang `ended_by_death` thay cho `former`, `ended`. Quyết định theo khoảng muộn nhất đã qua; «Mọi lúc» cùng kết quả với Chương cuối.
- **Kiểm:** ca gia đình đỏ trên luật cũ; gỡ thử từng luật, luật nào cũng có ca đỏ. Ca 4, 9 và vế gỡ rồi lấy lại là hồi quy. Bộ thử P-M71, P-G06, P-G78 không đổi kỳ vọng. Bộ kiểm đầy đủ: thân PR.
- **Cho P-E38:** `end_reason` là trường tùy chọn, không gửi là chấm dứt. Cờ ở chặng của `path` vắng khi sai; ở `RelKin`, `RelFamilyEdge` thì luôn có. Cầu mẫu chưa có lệnh quan hệ nào nên không sửa.
- **Cho P-G77:** phiếu đó chưa gộp nên ca giữ lý do khi chuyển mốc để lại cho nó. Đường chuyển mốc đang có (`text_move.rs`) chỉ đổi cột Chương, lý do còn nguyên.
- **Ca 12, bản app cũ đọc gói mới:** gói không có lý do thì giống hệt trước. Gói có lý do thì bản cũ từ chối ở bước hậu kiểm và quay lui, không ghi gì (suy từ mã, chưa chạy bản cũ).
- **Chạm #1923** ở `direct/`: bên gộp sau lấy `main`; nhớ thứ tự cột của `read_span`.
- **Sửa vòng 1:** dữ liệu mẫu của app có cột mới. Vai còn nhờ người đã mất đứng trước vai đã chấm dứt; có nhiều vai như thế thì giữ vai còn hiệu lực muộn nhất.
- **Tiêu hao:** 2 phiên; không đo được hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp):

1. «Đường còn hiệu lực luôn thắng» gặp P-G78 «chồng cũ nay là anh của chồng vẫn là chồng cũ». Đã chọn: vợ góa của chú lấy cha Hạnh thì là «mẹ kế»; còn chồng đã mất của Hạnh vẫn là «chồng» dù Hạnh lấy em trai người đó.
2. Gộp hồ sơ: hai quan hệ cùng khoảng mà khác lý do thì giữ cả hai, không coi là trùng.
3. Chuyển người giữ cắt ngắn khoảng cũ thì bỏ lý do cũ, vì nó nói về biên vừa bị cắt. Hoàn tác trả lại đủ.
4. Gói mang mã lý do lạ (bản app mới hơn): nhận, giữ nguyên, đọc như chấm dứt. Lệnh thì chỉ nhận mã có trong danh mục.
5. Một người có cả ba vai: dượng nhờ người cô đã mất, chồng cũ của Hạnh, anh của chồng Hạnh đang sống. Đã chọn «chồng cũ»: có vai còn hiệu lực thì bỏ vai nhờ người đã mất, rồi theo luật P-G78.
