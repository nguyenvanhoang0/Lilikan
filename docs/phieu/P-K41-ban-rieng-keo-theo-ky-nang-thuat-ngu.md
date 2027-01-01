# P-K41 · Sao chép hồ sơ Dùng chung để chỉnh riêng: kỹ năng đi theo, Hoàn tác không bỏ rơi thuật ngữ (lõi)

- **Tạo lúc** 2027-01-02 02:34 (UTC+07:00)
- **Ảnh hưởng đến** Hồ sơ Wiki, cây kỹ năng, Thuật ngữ.
- **Bản sửa của** Không có. [kiểm định mã nguồn 2/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0148.md), mục 2. Phần sót của [P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md). TL sửa 2/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0230.md). TL sửa 1/1 theo mô phỏng [#1943](https://github.com/nguyenvanhoang0/Lilikan/pull/1943).

- **Làn** D · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1943 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md)

## Mục lục đọc

**5 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K41`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/copy/take_over.rs` | dòng 60–315 | 60–315 | 1.036 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/skills/mod.rs` | dòng 200–250 | 200–250 | 164 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/commands/sharing.rs` | dòng 108–262 | 108–262 | 637 |
| 4 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 153–200 | 153–200 | 267 |
| 5 | `src-tauri/src/wiki.rs` | dòng 30–34 | 30–34 | 10 |

## Mục tiêu

Cây kỹ năng của Truyện có «Kiếm pháp Bến Gió» gắn hồ sơ Dùng chung. Sao chép hồ sơ đó để chỉnh riêng: kỹ năng mở ra bản riêng như mọi chỗ khác. Nay cả Truyện dùng bản riêng, riêng kỹ năng vẫn mở bản chung.

## Bất biến

1. Chuyển hết hay không chuyển gì, trong một giao dịch.
2. Hoàn tác trả mọi chỗ về bản chung, hoặc từ chối và nói vì sao; không để chỗ nào trỏ hồ sơ đã vào Lưu trữ.
3. Chỉ chạm dữ liệu của Truyện đích.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; kỹ năng ở cây đã bỏ | giữa lượt ghi | như Mục tiêu; cũng đi theo |
| 2 | Hoàn tác, kể cả khi Truyện **chỉ** dùng bản chung qua cây kỹ năng | — | kỹ năng về bản chung; nay trường hợp sau bị coi là «chưa từng dùng» nên cất bản riêng mà bỏ rơi kỹ năng |
| 3 | Gắn một kỹ năng **mới** với bản riêng rồi Hoàn tác | — | cũng về bản chung, cùng luật với chỗ nối mới ở ca 9c của P-G82: kỹ năng vốn nhận hồ sơ Dùng chung |
| 4 | Đặt tên tiếng Anh cho bản riêng rồi Hoàn tác | — | từ chối, `fields` ghi `terms`; nay báo xong mà thuật ngữ gắn hồ sơ ở Lưu trữ |
| 5 | Kỹ năng của Truyện khác dùng cùng hồ sơ Dùng chung | — | không đổi |
| 6 | Xem trước số chỗ | — | `skill_nodes` là một số riêng, không cộng vào `attribute_refs` |
| 7 | Quan hệ, Đối chiếu bản dịch đang tắt | — | vẫn chuyển, vẫn kiểm: dữ liệu còn đó |
| 8 | Gói có lượt chuyển này; gửi lại cùng `op_id` | — | như P-G82 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (`copy.rs`, `copy/`, `commands/sharing.rs`), `crates/lilikan-core/src/modules/m03_rel/` và `m10_tr/` (mỗi nơi một hàm qua hợp đồng), nút ở `app/src/lib/features/wiki-browse/` nếu P-F54 đã gộp, `crates/lilikan-core/src/contracts/`, và bộ thử; `src-tauri/src/wiki.rs`, `src-tauri/src/tests/wiki/sharing.rs`; `app/src/lib/bridge/sample-wiki-take-over.ts` và bộ thử của nó (chỉ thêm trường, không dựng kỹ năng giả); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả). Tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Điểm nối **riêng** cho lượt này (`ProfileTakeOverHook` ở `contracts/profile_merge.rs`: đếm, chuyển, trả về, kê chỗ đang giữ), danh sách đặt ở `src-tauri/src/wiki.rs`. Không đưa M10 vào danh sách `MERGE`: danh sách đó chạy cả ở lượt gộp hồ sơ.
- `was_used` tính cả kỹ năng. Tìm hết bảng có cột trỏ hồ sơ trong DDL, kể ở Bàn giao từng bảng: chuyển, từ chối lúc Hoàn tác, hay không cần và vì sao.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** gộp bản riêng trở lại bản chung.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật chuyển của P-G82 cho các chỗ đã có.

## Bàn giao

Điền trước khi mở PR.
