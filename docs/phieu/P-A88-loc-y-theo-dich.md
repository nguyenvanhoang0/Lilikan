# P-A88 · Lọc danh sách ý tưởng theo Chương hay bản thảo đang mở

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** bảng Ý tưởng cạnh bản văn ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1161](https://github.com/nguyenvanhoang0/Lilikan/pull/1161). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 10 (TL 29/12).

- **Làn** A · **Bước** Đợt 3 (7A) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp #1042); **Mở khóa** [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)

## Mục lục đọc

**4 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A88`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 268–344 | 268–344 | 271 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 60–115 | 60–115 | 238 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 285–360 | 285–360 | 298 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 281–305 | 281–305 | 84 |

## Mục tiêu

Đang viết Chương 12, danh sách ý chỉ có ba ý gắn với Chương 12, dù Thư viện có 1.000 ý. Nay `idea_list` chỉ lọc được theo loại lượt dùng, không theo đích.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | ba ý, đúng thứ tự như nay |
| 2 | Một ý gắn hai lần vào cùng Chương với hai loại dùng | một hàng |
| 3 | Kèm lọc loại dùng, thẻ, chữ, vòng đời, phạm vi | giao của các điều kiện; loại dùng xét **trên đúng đích đó** |
| 4 | Lượt dùng đã gỡ; ý ở Lưu trữ | không tính; theo lọc vòng đời như nay |
| 5 | Chương, bản thảo ở Lưu trữ, đích không có | vẫn trả ý đang gắn; danh sách trống |
| 6 | Không gửi đích | như trước, từng byte |
| 7 | 5.000 ý, phân trang | không sót, không lặp; số câu SQL không tăng theo số ý |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (`commands.rs`, `ideas.rs`, `search.rs`) và bộ thử; `app/src/lib/bridge/` cầu mẫu; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` chỉ phần mô tả của `idea_list` (phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- `IdeaListReq` thêm `target_id` tùy chọn: ID Chương, Doc bản thảo hoặc cảnh. Lọc trong câu truy vấn, trước khi cắt trang, cả ở nhánh có chữ tìm.
- Đích không hợp loại không báo lỗi, chỉ ra trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 5.000 ý.
- **Ngoài miền:** ý gắn vào cảnh hoặc bản thảo cấu thành của Chương không hiện khi lọc theo Chương đó; lọc theo Quyển, theo Truyện (đã có phạm vi); đọc kèm nơi dùng.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 5 đỏ trước khi sửa.
- [ ] Bộ thử M1 sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
