# P-A88 · Lọc danh sách ý tưởng theo Chương hay bản thảo đang mở

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** bảng Ý tưởng cạnh bản văn ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1161](https://github.com/nguyenvanhoang0/Lilikan/pull/1161). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 10 (TL 29/12). TL sửa theo mô phỏng [#1205](https://github.com/nguyenvanhoang0/Lilikan/pull/1205) 29/12.

- **Làn** A · **Bước** Đợt 3 (7A) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Mô phỏng** #1205 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp #1042); **Mở khóa** [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)

## Mục lục đọc

**6 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A88`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 281–305 | 281–305 | 84 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 268–320 | 268–320 | 195 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 586–781 | 586–781 | 629 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 109–121 | 109–121 | 58 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/tests.rs` | dòng 1081–1122 | 1081–1122 | 139 |
| 6 | `app/src/lib/bridge/sample-ideas.ts` | dòng 119–180 | 119–180 | 215 |

## Mục tiêu

Đang viết Chương 12, danh sách ý chỉ có ba ý gắn với Chương 12, dù Thư viện có 1.000 ý. Nay `idea_list` chỉ lọc được theo loại lượt dùng, không theo đích.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | ba ý, đúng thứ tự như nay |
| 2 | Một ý gắn hai lần vào cùng Chương với hai loại dùng (dựng bằng chèn thẳng, chặn dữ liệu nhập từ gói) | một hàng |
| 3 | Kèm lọc loại dùng, thẻ, chữ, vòng đời, phạm vi. Ví dụ ý «Đã dùng» ở Chương 5, «Tham khảo» ở Chương 12: lọc Chương 12 và «Đã dùng» | giao của các điều kiện; loại dùng xét **trên đúng đích đó**, ví dụ bên thì không có ý này, cả khi có và không có chữ tìm |
| 4 | Lượt dùng đã gỡ; ý ở Lưu trữ | không tính; theo lọc vòng đời như nay |
| 5 | Chương, bản thảo ở Lưu trữ, đích không có | vẫn trả ý đang gắn; danh sách trống |
| 6 | Không gửi đích | như trước, từng byte |
| 7 | 5.000 ý, ba ý gắn nằm cuối danh sách, phân trang | trang đầu có đủ ba ý; không sót, không lặp; số câu SQL không tăng theo số ý |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (`commands.rs`, `ideas.rs`) và bộ thử; `app/src/lib/bridge/` cầu mẫu; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` chỉ phần mô tả của `idea_list` (phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- `IdeaListReq` thêm `target_id` tùy chọn: ID Chương, Doc bản thảo hoặc cảnh. Lọc trong câu truy vấn của **`read_page`** (`ideas.rs`), trước khi cắt trang, cả ở nhánh có chữ tìm; `ListIdeas` và `collect_page` không phục vụ lệnh này. Dùng `EXISTS`, không `JOIN`. Có đích thì loại dùng xét ngay trong điều kiện đó, không xét trên tổng.
- Danh sách thẻ ở trang đầu chỉ gồm thẻ của ý gắn đích đó. Lọc đích cùng «Chưa dùng» ra danh sách trống, không lỗi. Số lượt dùng ở mỗi hàng vẫn là tổng mọi đích.
- Đích không hợp loại không báo lỗi, chỉ ra trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 5.000 ý.
- **Ngoài miền:** ý gắn vào cảnh hoặc bản thảo cấu thành của Chương không hiện khi lọc theo Chương đó; lọc theo Quyển, theo Truyện (đã có phạm vi); đọc kèm nơi dùng.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 5 đỏ trước khi sửa.
- [x] Bộ thử M1 sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1237 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 mục Rust, 6/6 mục phiếu, báo cáo #1205. Đọc thêm chữ ký ở `uses.rs`, `search.rs`, `lifecycle.rs` và hàm dựng của `tests/m17.rs`, `tests/use_list.rs`, `tests/m26.rs` để viết bộ thử.
- **Đã xong** `idea_list` nhận `target_id` tùy chọn. `read_page` lọc bằng `EXISTS` trước khi cắt trang, cả khi có chữ tìm; loại dùng xét trong chính điều kiện đó. Cầu mẫu lọc giống lõi. Không đổi DDL.
- **Kiểm** `tests/target_filter.rs` có sáu ca cho ô 1, 2, 3, 4, 5, 7: cả sáu đỏ trên mã cũ vì danh sách trả cả ý không gắn đích, nay xanh. Ô 6 là hồi quy, xanh trên mã cũ: các ca `idea_page_*` sẵn có không sửa kỳ vọng, và ca 7 đếm đủ 5.000 ý khi không gửi đích. Cầu mẫu: `app/tests/support/test-sample-ideas.js`, một ca đỏ trước, một ca hồi quy. Kết quả bộ kiểm đầy đủ ở PR #1237.
- **Điểm nối** P-E29 gửi `target_id` của Chương hay bản thảo đang mở. Trang đầu trả `total` và `tag_names` đã lọc theo đích.
- **Còn mở** Không có.
- **Tiêu hao** Một phiên. Không có số đo hạn mức và ngữ cảnh.
- **Câu hỏi cho TL** Khi lọc đích cùng loại dùng, `tag_names` chỉ còn thẻ của ý có loại dùng đó ở đích (phiếu ghi xét loại dùng ngay trong điều kiện đích); không gửi đích thì loại dùng không làm hẹp danh sách thẻ, như trước. Giữ cách này không?

**Đóng phiếu (TL, 30/12):** PR #1237 đã gộp vào `main` qua PR ghép #1263. TL trả lời: giữ, danh sách thẻ co theo loại dùng; ghi vào [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md).
