# P-M19 · Hợp đồng đọc Wiki v1 chạy trên dữ liệu thật thay bản giả

- **Tạo lúc** 2026-12-17 20:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu đợt 4 đọc Wiki (Quan hệ, Mệnh đề, P-T07), [P-M28](../phieu/README.md) (Timeline × Wiki, dự kiến), [P-M30](../phieu/README.md) (dự kiến).
- **Bản sửa của** Không có. Bước 7B, danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md), [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md) (đã xong); **Mở khóa** P-M28, P-M30, phiếu đọc Wiki của đợt 4

## Mục lục đọc

**4 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/wiki.v1.toml` | toàn tệp | 1–35 | 276 |
| 2 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 1–183 | 1–183 | 936 |
| 3 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 100–200 | 100–200 | 259 |
| 4 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 28–72 | 28–72 | 234 |

## Mục tiêu

Bên đọc Wiki (đợt 4) gọi `WikiProvider` trên kho thật và nhận đúng kết quả như bản giả: thẻ hồ sơ theo lô, khớp tên và bí danh không dấu, danh sách theo phạm vi và nhãn có phân trang, ID hiện hành sau gộp. Kiểm bằng: dựng lại dữ liệu của bản giả `gia/wiki.v1.json` bằng ca dùng thật, chạy cùng bộ ca của bản giả, kết quả trùng.

## Điểm nối

- `P-M18` (#320) → `m02_wiki/profile.rs` (`create_profile`, `get_profile`, `set_profile_types`), `m02_wiki/search.rs` (tên chính, bí danh, bỏ dấu v1).
- `P-M12` → `m02_wiki/lifecycle.rs` `resolve_profile_in(conn, id)` cho chuyển hướng gộp.
- `contracts/fixture.rs` `FixtureProvider` là bản giả cần khớp; giữ bản giả cho bộ thử của bên đọc.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới cài `WikiProvider` và bộ thử). Không đổi trait, kiểu, JSON Schema hay bản giả; lệch giữa hợp đồng và dữ liệu thật thì dừng và hỏi TL.

## Hợp đồng

- Cài `WikiProvider<Transaction>` (và đọc trên `Connection` nếu trait cho phép) trong M2; chạy trong giao dịch của bên gọi, không mở giao dịch riêng.
- `profile_get`: 1–500 ID, ngoài cận `input.invalid`; ID đã gộp trả hồ sơ đích; ID không có vào `missing`.
- `find_by_name`: khớp trọn chuỗi sau bỏ dấu v1 trên tên chính và bí danh đã xác nhận, trong phạm vi; trả mọi ứng viên, không chọn hộ; `limit` mặc định 20.
- `profiles_list`: lọc phạm vi và nhãn loại; con trỏ ổn định khi thêm hồ sơ giữa hai trang (con trỏ theo khóa xếp, không theo số thứ tự); `limit` mặc định 50, tối đa 500.
- `resolve`: ID hiện hành sau gộp.
- Wiki tắt ở phạm vi (`wiki.prof`): mọi phương thức trả `contract.provider_off`.
- Hồ sơ Lưu trữ: theo `wiki.v1.toml`; tệp không nói thì không trả ở `find_by_name`, `profiles_list`, vẫn trả ở `profile_get` và `resolve`; ghi lựa chọn vào Bàn giao.

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: vài nghìn hồ sơ, một nhánh chính. **Ngoài miền:** giá trị theo mốc (M7), quan hệ (M3), giới hạn tiết lộ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Cài bốn phương thức
- [ ] Bộ ca khớp bản giả
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Dữ liệu của `gia/wiki.v1.json` dựng bằng ca dùng thật: bốn phương thức trả kết quả trùng bản giả.
- [ ] `profile_get` với 0 hoặc 501 ID: `input.invalid`; với một ID đã gộp: trả hồ sơ đích; với ID lạ: vào `missing`.
- [ ] Hai hồ sơ «Alex»: `find_by_name("alex")` trả 2 ứng viên.
- [ ] `profiles_list` limit 2 qua 3 trang, thêm một hồ sơ giữa trang 1 và 2: không lặp, không sót hồ sơ đã có.
- [ ] Wiki tắt: bốn phương thức trả `contract.provider_off`.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri; gợi ý tên trong bản văn; thay bản giả ở bộ thử của bên khác.

## Bàn giao


- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu + 1/1 mục Rust. Đọc thêm phần Hợp đồng và Phạm vi ngay trên phiếu, khung Bàn giao trong `phieu-viec.md`, quyết định trên PR #336 và #320, JSON Schema và đoạn tạo hồ sơ/ghi tên của M18 để xác minh điểm lệch.
- **Đã xong** Nhận phiếu ở `d0aee50`; xác định chỗ lệch ở dữ liệu nghiệm thu trước khi viết mã.
- **Kiểm** Gate `bat-dau` đạt. Đối chiếu `create_profile`, `insert_name`, DDL và ca `profile_get` của bản giả. Chưa chạy ca đỏ hay bộ kiểm đầy đủ.
- **Còn mở** TL chốt trường `names`; sau đó tiếp tục từ ca đỏ của P-M19.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo; 1 phiên.

**Câu hỏi cho chủ dự án**

- Tạo «Hạnh» bằng `create_profile` ghi một hàng `primary` có `review_code = confirmed`. Bản giả trả `title = "Hạnh"` và `names = []`. «Ông Sáu» cũng có hàng chính khi tạo mới, nhưng bản giả chỉ trả bí danh «ông lái đò». TL chốt `ProfileCard.names` bỏ hàng tên chính trùng `title` để khớp bản giả, hay gồm hàng đó và cập nhật dữ liệu mẫu/bản giả ở phía sở hữu hợp đồng?
