# P-K29 · Bản sao lưu không sót bảng nào: tag ý tưởng chưa dùng cũng đi theo, bảng mới quên phần gói thì bộ thử đỏ

- **Tạo lúc** 2027-01-01 20:34 (UTC+07:00)
- **Ảnh hưởng đến** Người đã lập sẵn bộ tag; mọi phiếu thêm bảng sau này.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 19:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/1948.md), mục 1, 2. TL sửa 1/1 theo mô phỏng [#1889](https://github.com/nguyenvanhoang0/Lilikan/pull/1889). TL sửa 1/1 theo mô phỏng [#1898](https://github.com/nguyenvanhoang0/Lilikan/pull/1898). TL sửa 1/1 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2130.md).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, M1) · **Mô phỏng** #1898 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K29`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 25–110 | 25–110 | 301 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 20–90 | 20–90 | 233 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 265–300 | 265–300 | 139 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/package/storage.rs` | dòng 1–60 | 1–60 | 211 |
| 5 | `docs/phat-trien/sqlite/so_chu_so_huu.toml` | dòng 1–40 | 1–40 | 142 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 141–178 | 141–178 | 99 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 475–484 | 475–484 | 58 |
| 8 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 436–474 | 436–474 | 102 |

## Mục tiêu

Lập sẵn mười tag ở «Quản lý tag», mới gắn một. Đổi máy, phục hồi từ bản sao lưu: đủ mười tag. Nay chỉ còn một, mà cả hai lượt đều báo xong.

## Bất biến

1. Bảng nào sổ chủ sở hữu ghi phải vào gói thì gói mang, hoặc nằm trong danh sách miễn có lý do.
2. Gói cũ không có phần mới vẫn đọc được, phục hồi như nay.
3. Phép kiểm không làm chậm lượt sao lưu thấy được.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Hai tag, chỉ gắn một; sao lưu cả Thư viện, phục hồi | — | đủ hai tag, đúng tên, màu |
| 2 | Tag chưa dùng của một Truyện, xuất gói Truyện đó | — | đi theo Truyện; tag của Thư viện thì không |
| 3 | Gỡ tag khỏi ý cuối cùng rồi sao lưu | — | tag vẫn còn sau phục hồi |
| 4 | Nhập gói vào kho đã có tag cùng tên khác ID | giữa lượt nhập | dùng tag của máy như tag đang gắn hôm nay; không thêm tag trùng tên |
| 5 | Nhập lại đúng gói đó | — | không thêm gì, không báo khác |
| 6 | Gói cũ chưa có phần này | — | như nay |
| 6b | App chưa biết phần `m01_idea_tags` (giả bằng cách bỏ đăng ký) mở gói có phần đó | — | xem trước, nhập, phục hồi được mọi phần khác |
| 6c | Xóa tag «phản diện» ở máy, lấy lại riêng Chương 12 từ bản sao lưu hôm qua ([P-G92](P-G92-kho-hong-mot-phan.md)) | — | tag đó không quay lại |
| 7 | Thêm thử một bảng `pham_vi` vào sổ mà không khai ở mô-đun nào | — | bộ thử đỏ, nêu tên bảng |
| 8 | Bảng của Ý tưởng, Wiki, Timeline, Đối chiếu bản dịch có dữ liệu mà gói chưa biết | — | sao lưu báo lỗi như năm mô-đun kia, không báo xong |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/`; `crates/lilikan-core/src/modules/m01_idea/package.rs`, `m01_idea/package/`; phần chụp gói của `m02_wiki/`, `m03_rel/`, `m04_tl/`, `m05_cal/`, `m06_prop/`, `m07_facts/`, `m09_pub/`, `m10_tr/` (chỉ thêm hoặc thay `check_tables` bằng hàm chung và khai danh sách bảng) và bộ thử; bộ thử so sổ ở `crates/lilikan-core/tests/` (nơi được thấy mọi mô-đun). Không sửa `so_chu_so_huu.toml`: tệp đó do `kiem_tra.py` sinh. Không migration, không đổi giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Tag của phạm vi ở một phần gói riêng** `m01_idea_tags` (bản ghi `idea_tag_catalog`, phiên bản 1, khuôn `wiki_catalog`: quét `idea_tags` rồi lọc `selection.contains_scope`). Để chung phần Ý tưởng thì app bản trước từ chối **cả gói**; phần lạ thì nó bỏ qua và đọc phần đã biết. Không có tag chưa dùng thì không ghi phần này. Tag đang gắn vẫn ghi theo ý như cũ.
- **Nhập vào đâu:** phục hồi cả kho, hay Truyện vào máy lần đầu, thì thêm đủ tag. Nhập vào Truyện đã có ở máy thì **không** tự thêm tag chưa dùng, để tag tác giả đã xóa không quay lại. So tên bằng `normalized_name`, cả với tag đang gắn.
- `check_tables` nay chép ở năm nơi: một hàm chung ở N1, mỗi mô-đun khai danh sách bảng mình mang. Bộ thử đọc sổ rồi so với các danh sách đó và danh sách miễn.
- Mỗi mô-đun có `PACKAGE_TABLES`; hàm chung kê **đủ** bảng lạ, xếp theo tên. `pub_record_revisions` vào danh sách của M9 thay phép so tên.
- **M10 giữ chốt 20/12:** `tr_alignment_groups`, `tr_alignment_members` chỉ chặn khi thuộc Truyện đang xuất; hàm chung chỉ lo bảng `tr_*` khác.
- Danh sách miễn lúc đầu: `structure_ops` cùng `structure_op_items`, `review_queue` (đã có phiếu chấp nhận), `pkg_foreign_records` (chưa có mã đọc lại), `wiki_sources`, `idea_use_milestones` (chưa ai ghi). Ngoài ra khoảng 25 bảng khác trong sổ ghi phải vào gói mà chưa ai ghi (kê ở báo cáo mô phỏng [#1889](https://github.com/nguyenvanhoang0/Lilikan/pull/1889)): mỗi bảng một lý do «chưa có mã ghi», và vẫn phải báo lỗi khi có dữ liệu, trừ hai bảng `tr_alignment_*` ở dòng trên. Bốn bảng nền không có tiền tố riêng (`asset_packs`, `asset_pack_items`, `user_kits`, `vault_capabilities`) do `n1_vault/package/` kiểm thẳng tên. Bảng nào đã có người ghi mà chưa vào gói thì dừng, hỏi TL.
- Nhiều phiếu đang chạm phần gói của từng mô-đun: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07.
- **Ngoài miền:** đọc lại `pkg_foreign_records`; đưa `structure_ops`, `review_queue` vào gói.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 7, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách đánh số phiên bản gói khi không cần.

## Bàn giao

Điền trước khi mở PR.
