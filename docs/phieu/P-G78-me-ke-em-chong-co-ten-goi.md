# P-G78 · Mẹ kế, em chồng, em vợ có tên gọi; người không có từ thì có đường đi (lõi)

- **Tạo lúc** 2027-01-01 04:55 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, cây gia đình, bảng xưng hô.
- **Bản sửa của** Không có. Phần 2 của [P-G56](P-G56-thu-tu-cac-con-va-xung-ho.md), tách 1/1: không cần màn nên làm trước [P-E38](P-E38-noi-man-quan-he.md). MD-320 ở [đối chiếu mục đích 1/1 2:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0222-quan-he.md); TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). TL sửa 31/12 theo mô phỏng [#1756](https://github.com/nguyenvanhoang0/Lilikan/pull/1756). TL sửa 31/12 theo mô phỏng [#1764](https://github.com/nguyenvanhoang0/Lilikan/pull/1764). TL sửa 1/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0530.md).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Mô phỏng** #1764 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-G83](P-G83-qua-doi-thi-con-ho-hang.md), [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**5 mục · khoảng 4.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G78`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 1–449 | 1–449 | 1.612 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/family/terms.rs` | dòng 1–159 | 1–159 | 506 |
| 3 | `docs/phieu/P-M71-cay-gia-dinh-va-xung-ho.md` | dòng 32–84 | 32–84 | 1.035 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/family/types.rs` | dòng 1–165 | 1–165 | 474 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/commands/read_models.rs` | dòng 1–196 | 1–196 | 837 |

## Mục tiêu

Cha Hạnh lấy vợ kế ở Chương 30. Trong cây gia đình có người đó, mà app không nói là gì của Hạnh. Xong phiếu này: «mẹ kế»; em trai của chồng là «em chồng»; ai không có từ thì có đường đi để màn ghi «vợ của em chồng».

## Bất biến

1. Người đang có vai thì vai không đổi: vai cũ luôn thắng vai mới.
2. Không đoán: chưa biết ai lớn hơn thì trả hai từ như nay.
3. Chỉ đọc, không ghi thêm dữ liệu nào.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Cha Hạnh lấy vợ kế ở Chương 30; nhìn từ Hạnh ở Chương 31; ở Chương 29 | — | «mẹ kế»; chưa có vai. Chồng sau của mẹ là «cha dượng». **Chỉ khi Hạnh đã ghi mẹ ruột (cha ruột) là người khác** |
| 1b | Đã ghi Hải là cha Hạnh, Hải và Lan là vợ chồng, chưa ghi ai là mẹ | không gọi Lan là «mẹ kế», vì rất có thể là mẹ ruột ghi thiếu: trả đường đi «vợ của cha» |
| 2 | Cha lấy dì ruột của Hạnh | — | vẫn «dì», kèm đường đi phụ «vợ của cha» |
| 3 | Anh chị em của chồng, của vợ | — | «anh chồng», «chị chồng», «em chồng», «anh vợ», «chị vợ», «em vợ»; chưa biết ai lớn hơn thì hai từ |
| 4 | Vợ của em chồng, cụ, con riêng của mẹ kế | — | không có từ: trả **đường đi bằng mã**, màn ghép chữ «vợ của em chồng» |
| 5 | Cha đã ly hôn mẹ kế từ Chương 40, nhìn ở Chương 41 | — | không còn vai «mẹ kế»; đường đi có dấu ở chặng đã kết thúc, để màn ghi «vợ cũ của cha» |
| 6 | Hai đường đi dài bằng nhau tới một người | — | luôn chọn cùng một đường, theo thứ tự cố định |
| 7 | Hồ sơ trong đường đi vào Lưu trữ | — | theo luật sẵn có của cây gia đình |
| 8 | 5.000 quan hệ | — | không chậm hơn nay quá 20%; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` và bộ thử; `src-tauri/src/relation.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `rel_family_get`, `rel_kinship_get`), phiếu cho phép; tệp sinh. Không migration, không giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Đường đi là danh sách chặng { `role`: `father`, `mother`, `parent`, `child`, `spouse`, `sibling`; `ended`: có hay không; `gender?` và `profile_id` của người ở cuối chặng: màn chọn được «vợ» hay «chồng», và lấy tên gọi của người ở giữa từ bảng xưng hô («em chồng») để ghép «vợ của em chồng»; người đó còn hai từ thì ghi cả hai }, tính từ người đang nhìn. Lên rồi xuống qua cùng cha mẹ thì gộp thành một chặng `sibling`, chỉ khi hai chặng cùng `ended`; tối đa **bốn chặng sau khi gộp**, quá thì trống.
- Gắn vào đâu: `path` ở từng người của `rel_family_get`, trống khi người đó đã có vai; `extra_path` ở từng người của `rel_kinship_get`, chỉ dùng cho ca 2 (vai «mẹ kế», «cha dượng» bị vai cũ che); có nhiều đường thì chọn theo ca 6.
- Vai mới thêm vào **cuối** bảng thứ tự vai, mẹ kế trước, anh chị em của vợ chồng sau. Ca 3 so tuổi với người vợ, người chồng ở giữa. Ca 6: chắc chắn trước, chưa rõ sau, đã kết thúc sau cùng; rồi ít chặng hơn; rồi theo mã quan hệ.
- Con riêng của mẹ kế sau khi ly hôn vẫn có đường đi, chặng vợ chồng mang `ended`.
- `rel_family_get` nay đọc đồ thị ba lần: được gộp còn một lần để giữ ca 8.
- Từ mới là giá trị mới của kiểu `Term` ở `family/types.rs`, chọn ở `terms.rs`; lõi không chứa chữ tiếng Việt.
- [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md) (#1743) còn nháp, sẽ vẽ câu «vợ của em chồng» trên dữ liệu mẫu: P-E38 nối vào trường này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** nhà thông gia; xưng hô theo vùng; họ hàng bên người đã mất ([P-G83](P-G83-qua-doi-thi-con-ho-hang.md) làm tiếp; ở phiếu này mọi cạnh đã qua là chấm dứt).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [x] Bộ thử của P-M71 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1811 đã duyệt Đạt.

## Không làm

Thứ tự các con (P-G56).

## Bàn giao

- **Đã đọc** 5/5. Đọc thêm: báo cáo mô phỏng #1756, #1764; P-G83 (để chặng thêm được cờ qua đời); `direct/coverage.rs`, bộ thử của P-G05, P-G06.
- **Đã xong:** hai vai mới `step_parent`, `spouse_sibling` ở cuối bảng vai, xét sau cả vai cũ đã kết thúc (chồng cũ nay là anh của chồng thì vẫn là chồng cũ). `path` ở từng người của `rel_family_get`, `extra_path` ở `rel_kinship_get`. `rel_family_get` đọc đồ thị một lần qua `family_view`. Phần tìm đường ở `direct/family/paths.rs`.
- **Kiểm:** 14 ca mới đỏ trên phép tính cũ, 38 ca cũ xanh; ca «vai cũ đã kết thúc vẫn thắng» là hồi quy. Ca qua hai lệnh (`commands_carry_both_paths`) thêm sau khi có mã nên không có lượt đỏ. Bộ kiểm đầy đủ xanh, trừ ba ca chỉ mục chỉ đọc ở `n5_search` đỏ vì máy chạy bằng root (đỏ y hệt trên `main`, xanh khi chạy bằng người dùng thường). Bộ thử P-M71 không đổi kỳ vọng; bản giả Wiki của nó nhận thêm hồ sơ lạ cho ca đo.
- **Ca 8** (5.000 quan hệ, 3.336 người, trung vị 15 lượt, bản dev, ba lần đo): `rel_family_get` 116 ms còn 78 ms; `rel_kinship_get` 25 ms, không đổi. Chạy lại: `cargo test -p lilikan-core --lib five_thousand_relations -- --ignored --nocapture`.
- **Cho P-E38:** `rel_kinship_get` chưa biết thứ bậc tuổi nên «em chồng» ở giữa đường đi còn hai từ. Chặng chưa mang dấu nhận nuôi.
- **Tiêu hao:** 1 phiên; không đo được hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp):

1. Vợ của cha **nuôi**: phiếu chỉ nói cha mẹ ruột. Đã chọn: không gọi «mẹ kế», trả đường đi, vì rất có thể là mẹ nuôi ghi thiếu.
2. Cha và mẹ kế đã ly hôn nhưng có con chung: theo ca 6 đường chắc chắn thắng, nên đường đi là «mẹ của em» chứ không phải «vợ cũ của cha». Ở ca 1b có con chung thì hai đường bằng nhau, chọn theo mã quan hệ. Giữ vậy không?
3. Đường chắc chắn dài quá bốn chặng mà có đường yếu hơn trong bốn chặng: đã trả đường yếu hơn, không để trống.

**Đóng phiếu (TL, 1/1):** PR #1811 đã gộp vào `main` qua PR ghép #1840. Mẹ kế, em chồng, em vợ có tên gọi; người không có từ thì có đường đi.
