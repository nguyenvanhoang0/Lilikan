# P-K41 · Sao chép hồ sơ Dùng chung để chỉnh riêng: kỹ năng đi theo, Hoàn tác không bỏ rơi thuật ngữ (lõi)

- **Tạo lúc** 2027-01-02 02:34 (UTC+07:00)
- **Ảnh hưởng đến** Hồ sơ Wiki, cây kỹ năng, Thuật ngữ.
- **Bản sửa của** Không có. [kiểm định mã nguồn 2/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0148.md), mục 2. Phần sót của [P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md).

- **Làn** D · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F24](P-F24-nhap-he-bac-va-ky-nang.md)

## Mục lục đọc

**2 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K41`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/copy/take_over.rs` | dòng 60–315 | 60–315 | 1.036 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/skills/mod.rs` | dòng 200–250 | 200–250 | 164 |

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
| 2 | Hoàn tác | — | kỹ năng về bản chung |
| 3 | Gắn một kỹ năng **mới** với bản riêng rồi Hoàn tác | — | từ chối, nêu loại «kỹ năng», như đang làm với quan hệ |
| 4 | Đặt tên tiếng Anh cho bản riêng rồi Hoàn tác | — | từ chối, nêu loại «thuật ngữ»; nay báo xong mà thuật ngữ gắn hồ sơ ở Lưu trữ |
| 5 | Kỹ năng của Truyện khác dùng cùng hồ sơ Dùng chung | — | không đổi |
| 6 | Xem trước số chỗ | — | tính cả kỹ năng |
| 7 | Quan hệ, Đối chiếu bản dịch đang tắt | — | vẫn chuyển, vẫn kiểm: dữ liệu còn đó |
| 8 | Gói có lượt chuyển này; gửi lại cùng `op_id` | — | như P-G82 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/copy/`, `crates/lilikan-core/src/modules/m03_rel/` và `m10_tr/` (mỗi nơi một hàm qua hợp đồng), `crates/lilikan-core/src/contracts/`, và bộ thử; `src-tauri/src/module_hooks.rs`; `app/src/lib/bridge/sample-wiki-take-over.ts`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả). Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Dùng lại điểm nối mà P-G82 đã mở cho quan hệ, mệnh đề. Tìm hết bảng có cột trỏ hồ sơ trong DDL, kể ở Bàn giao từng bảng: chuyển, từ chối lúc Hoàn tác, hay không cần và vì sao.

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
