# P-K45 · Quan hệ hiểu mốc ở giữa Chương: bậc, nơi ở, người giữ đồ tính đúng khi ghi từ một cảnh (lõi)

- **Tạo lúc** 2027-01-02 04:36 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Hệ bậc và kỹ năng, Nơi chốn, hộp Chia Chương.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 4:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0422-quan-he.md), MD-397, MD-398, MD-399; [kiểm định mã nguồn 2/1 3:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0348.md), mục 1, 2. TL sửa 1/1 theo mô phỏng [#1958](https://github.com/nguyenvanhoang0/Lilikan/pull/1958). TL sửa 31/12 theo mô phỏng [#1958](https://github.com/nguyenvanhoang0/Lilikan/pull/1958).

- **Làn** D · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10), Hợp đồng · **Mô phỏng** #1958 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md), [P-F37](P-F37-giao-do-va-hang-chu-giu-o-luoi.md)

## Mục lục đọc

**9 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K45`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct/coverage.rs` | dòng 1–46 | 1–46 | 276 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/transfer.rs` | dòng 176–330 | 176–330 | 462 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 137–313 | 137–313 | 734 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 69–123 | 69–123 | 250 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 280–389 | 280–389 | 387 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 50–81 | 50–81 | 143 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/text_move.rs` | dòng 24–60 | 24–60 | 168 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 343–396 | 343–396 | 223 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/commands/ranks.rs` | dòng 478–531 | 478–531 | 203 |

## Mục tiêu

Hạnh đột phá Trúc Cơ ở cảnh cuối Chương 31, rời Bến Gió đi Kinh thành ở cảnh hai Chương 9. Hỏi tại Chương 31 thì Hạnh ở Trúc Cơ. Hỏi Bến Gió ở Chương 30 thì không còn Hạnh.

## Bất biến

1. Hỏi tại một **Chương** là tính tới **hết** Chương đó; hỏi tại một **cảnh** là tính tới cảnh đó. Một luật cho bậc, kỹ năng, quan hệ, nơi chốn.
2. Không bao giờ để hai người cùng giữ một món, một người ở hai nơi mà không báo. Chưa chắc thì từ chối hoặc nói chưa rõ, không tự chọn.
3. Timeline bật hay tắt không đổi dữ liệu. Tắt thì app biết ít hơn nên có thể từ chối vì chưa chắc, nhưng không bao giờ nhận điều mà khi bật sẽ bị từ chối.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Lên bậc, học kỹ năng ở cảnh hai của Chương; hỏi tại chính Chương đó, tại cảnh một, tại Chương sau | — | đã lên; chưa; đã lên. Nay hỏi tại Chương ra bậc cũ |
| 2 | Hai lần lên bậc trong cùng một Chương | — | tại Chương: lần sau cùng |
| 3 | Hạnh ở Bến Gió từ Chương 1; thêm Kinh thành từ **một cảnh** của Chương 9 | — | từ chối như khi thêm từ Chương 9: kiểm «tối đa một» coi biên ở cảnh như ở Chương chứa cảnh đó. Áp cho «đang ở», «đang giữ», «sở hữu» |
| 3b | Như ca 3, Timeline **tắt**: không biết cảnh thuộc Chương nào | — | `uncertain_span`, không nhận bừa: bật thì từ chối, tắt cũng không được thành nhận |
| 3c | Rời Bến Gió ở cảnh một, tới Kinh thành ở cảnh hai của **cùng** Chương 9 | — | nhận: hai biên cùng Chương thì so theo thứ tự kể của cảnh. Timeline tắt: như ca 3b |
| 3d | Khoảng có đầu ở cảnh Chương 9, cuối ở Chương 8 | — | `input.invalid`, như khi cả hai là Chương |
| 4 | Đã kết thúc Bến Gió ở Chương 8, Kinh thành từ một cảnh Chương 9; cây nơi chốn ở Chương 3, 9, 30 | — | Bến Gió; Kinh thành; Kinh thành, đều chắc chắn |
| 5 | Cha Hạnh giữ Lá thư tới hết Chương 8, Ông Sáu từ một cảnh ở Chương 12; chuyển cho Chú Ba từ Chương 5, Timeline **bật** | — | dừng ở Chương 11, như nay |
| 6 | Như ca 5, Timeline **tắt** | — | `uncertain_span`: có lần giữ của bất kỳ ai mà chưa xếp được chỗ thì từ chối, kể cả khi đã biết người đang giữ. Nay Chú Ba giữ chồng lên Ông Sáu, không báo |
| 7 | Cảnh dự kiến chưa có bản văn | — | chưa rõ, như nay |
| 8 | Kho chưa có Chương nào, đã ghi bậc cho 30 người với mốc «chưa biết từ khi nào» | — | `rel_rank_holders_get` để trống mốc: trả đủ người, nghĩa là «trước Chương đầu». `rel_skill_learners_get` của [P-G89](P-G89-ba-cho-nho-timeline-quan-he.md) cũng vậy; lệnh đó chưa có thì bên gộp sau thêm |
| 9 | Số ở lượt xem trước khi chia Chương: có quan hệ đã gỡ, mệnh đề ở Lưu trữ | — | không đếm; lượt chia vẫn dời cả mục đó như nay |
| 10 | Kho cũ đã lỡ có hai nơi cùng lúc vì ca 3 | — | mở được; `rel_list` và danh sách người ở mỗi nơi đọc ra đủ hai, không tự sửa; sửa ghi chú, hoặc rút ngắn khoảng cho hết chồng, thì được |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (`direct.rs`, `direct/`, `ranks/`, `skills/`, `commands/` gồm `read_models.rs`, `relations.rs`, `ranks.rs`, và `text_move.rs`), `crates/lilikan-core/src/modules/m06_prop/text_move.rs` (chỉ câu đếm), và bộ thử; `src-tauri/src/relation.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mốc không bắt buộc, mô tả; phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu của hai lệnh, nếu có); tệp sinh. Không migration, không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Một phép tính khoảng dùng chung (`direct/coverage.rs`, kèm mạch kể) cho quan hệ, gia đình, nơi chốn, người giữ; không viết phép thứ hai.
- **Ca 1** thay câu «Chương là đơn vị đầu tiên của nó» ở Bất biến 1 của [P-M54](P-M54-thang-cap-bac.md); ca 19 của phiếu đó vẫn ra Kim Đan.
- [P-G89](P-G89-ba-cho-nho-timeline-quan-he.md), [P-G83](P-G83-qua-doi-thi-con-ho-hang.md) sửa cùng `direct/`; #1923 (P-C44) đang mở sửa `direct.rs`, `family.rs`, `graph.rs`, `places.rs`, `removal.rs`: bên gộp sau lấy `main`.
- Kiểm đồ thị nhận bảng vị trí đã đọc sẵn; `removal/batch.rs`, `merge.rs` truyền cùng bảng đó. `ranks_at` nhận mốc không bắt buộc.
- Ca 6: mọi lần giữ chưa xếp được chỗ của **loại và món đó** đều chặn, kể cả lần «chưa biết từ khi nào tới Chương 2».
- Ca 9 chỉ lọc quan hệ đã gỡ và ba bảng `prop_*`; hệ bậc, cây kỹ năng ở Lưu trữ không thuộc phiếu.

## Miền hỗ trợ

- Trong miền: MHT-05; 3.000 Chương, 500 hồ sơ.
- **Ngoài miền:** nhiều nhánh truyện; tự sửa dữ liệu cũ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 6, 8 đỏ trước khi sửa; ca 5, 6 chạy cả khi Timeline bật và tắt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn Quan hệ (P-E38), màn Hệ bậc (P-F24).

## Bàn giao

Điền trước khi mở PR.
