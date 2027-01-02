# P-K50 · Gỡ một lượt đưa ý vào Wiki khi đưa nhầm hồ sơ (lõi và lệnh)

- **Tạo lúc** 2027-01-02 09:56 (UTC+07:00)
- **Ảnh hưởng đến** Hồ sơ Wiki, Ý tưởng.
- **Bản sửa của** Không có. TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md). Mục 6. TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md)

## Mục lục đọc

**2 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K50`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/commands/adoption.rs` | dòng 1–160 | 1–160 | 576 |
| 2 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 40–90 | 40–90 | 1.120 |

## Mục tiêu

Đưa nhầm câu của Hạnh vào hồ sơ Ông Sáu. Ở danh sách nguồn của Ông Sáu bấm «Gỡ nguồn»: ý không còn ghi «Đã đưa vào Wiki · Ông Sáu». Nay dòng đó ở lại mãi, trừ khi xóa vĩnh viễn hồ sơ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | dòng biến mất ở cả danh sách nguồn của hồ sơ và ở Ý tưởng; bản ghi đưa ý và neo của nó hết hiệu lực; Hoàn tác trả đủ, kể cả chỗ trích |
| 2 | Chữ của trường đã đưa vào; ý nguồn; bí danh đã thêm | không đổi |
| 3 | Một ý đưa vào hai hồ sơ, gỡ một | hồ sơ kia còn |
| 4 | Gỡ rồi đưa lại đúng ý đó vào đúng trường đó | được, như lần đầu |
| 5 | Hồ sơ hay ý ở Lưu trữ | `notfound.archived`, không ghi |
| 6 | Gửi lại cùng `op_id`; Wiki tắt; kho chỉ đọc | một kết quả; `module.off`; `vault.read_only` |
| 7 | Sao lưu, phục hồi, nhập gói sau khi gỡ | vẫn đã gỡ; gói của máy kia còn lượt đó thì theo lựa chọn của hồ sơ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; `src-tauri/src/wiki.rs`, `main.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện nếu cần), phiếu cho phép; `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Cần cột mới thì một migration ở thư mục M2, phiếu cho phép. Không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Lệnh `wiki_idea_adoption_remove` { `op_id`, `context_id`, `adoption_id` } và `wiki_idea_adoption_restore`, theo khuôn gỡ và lấy lại nguồn sẵn có (`wiki_citation_remove`). Không thêm đường ghi ở M1: Ý tưởng chỉ đọc trạng thái (09, M2 §2).
- `wiki_idea_adoption_list` **và** `wiki_citation_list` (danh sách nguồn của hồ sơ, `citations/reader.rs`) bỏ các lượt đã gỡ.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** trả trường về chữ trước khi đưa ý.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút trên màn ([P-E46](P-E46-dua-y-vao-wiki-tren-man.md)).

## Bàn giao

Điền trước khi mở PR.
