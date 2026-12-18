# P-M19 · Hợp đồng đọc Wiki v1 chạy trên dữ liệu thật thay bản giả

- **Tạo lúc** 2026-12-17 20:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu đợt 4 đọc Wiki (Quan hệ, Mệnh đề, P-T07), [P-M28](../phieu/README.md) (Timeline × Wiki, dự kiến), [P-M30](../phieu/README.md) (dự kiến).
- **Bản sửa của** Không có. Bước 7B, danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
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
- `profiles_list`: lọc theo nhãn khi danh sách nhãn có phần tử. Con trỏ ổn định khi chèn giữa hai trang và dùng cùng khóa `(bo_dau(title), title, id)` với thứ tự xếp. `limit` mặc định 50, nhận 1–500. Ngoài cận trả `input.invalid` cho trường `limit`.
- `resolve`: ID hiện hành sau gộp.
- Wiki tắt ở phạm vi (`wiki.prof`): mọi phương thức trả `contract.provider_off`.
- Hồ sơ Lưu trữ: theo `wiki.v1.toml`; tệp không nói thì không trả ở `find_by_name`, `profiles_list`, vẫn trả ở `profile_get` và `resolve`; ghi lựa chọn vào Bàn giao.

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: vài nghìn hồ sơ, một nhánh chính. **Ngoài miền:** giá trị theo mốc (M7), quan hệ (M3), giới hạn tiết lộ.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Cài bốn phương thức
- [x] Bộ ca khớp bản giả
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Dữ liệu của `gia/wiki.v1.json` dựng bằng ca dùng thật: bốn phương thức trả kết quả trùng bản giả.
- [x] `profile_get` với 0 hoặc 501 ID: `input.invalid`; với một ID đã gộp: trả hồ sơ đích; với ID lạ: vào `missing`.
- [x] Hai hồ sơ «Alex»: `find_by_name("alex")` trả 2 ứng viên.
- [x] `profiles_list` limit 2 qua 3 trang, thêm một hồ sơ giữa trang 1 và 2: không lặp, không sót hồ sơ đã có.
- [x] Wiki tắt: bốn phương thức trả `contract.provider_off`.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri; gợi ý tên trong bản văn; thay bản giả ở bộ thử của bên khác.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu + 5/5 mục tiếp tục + 4/4 mục phiếu + 1/1 mục Rust. Đọc thêm khung Bàn giao, danh sách tự duyệt L2, PR #336, #320 và quyết định TL trên #359. Tra JSON mẫu, Schema, DDL, danh mục và các đoạn M18 về tạo/đổi tên, chuyển hướng, cấu hình Wiki để kiểm cách chiếu dữ liệu thật.
- **Đã xong** Bốn phương thức chạy trên kết nối/giao dịch của bên gọi (mã ở `7455803`). Thẻ bỏ đúng hàng `primary` trùng chữ gốc với `title`. Tên chính vẫn tìm được và bí danh đã xác nhận của hồ sơ gộp tra về đích.
- **Kiểm** 5 ca Wiki đạt, gồm đối chiếu từng kết quả mẫu qua JSON Schema. Đạt bộ Rust (997 đạt, 3 bỏ qua), SQLite, hợp đồng, các `tools/check_*.py` và ba lệnh pnpm. Cloud dùng thư viện Tauri đã có sẵn vì `setup_env.sh` cần `sudo`. Nhật ký ca đỏ và CI ở PR #359.
- **Còn mở** Kết quả CI của commit hiện tại theo dõi trên PR #359. Các phiếu đợt 4 tiếp tục nối bên gọi.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo. Hai phiên.

**Tự kiểm §4**

1. Đã đọc quyết định TL trên PR và phiếu. Quy tắc tên chính đã có ca trên dữ liệu thật cả khi chuyển hướng.
2. Ca đỏ chạy trên bản giả trước khi cài provider. Ca phân trang kiểm thêm độ nhạy với `OFFSET` khi commit chèn giữa hai trang.
3. Lõi đọc áp dụng cùng một quy tắc chiếu thẻ, kiểm cờ và theo chuyển hướng trên dữ liệu thật.
4. Các hành vi đã chốt có ca tương ứng. Hồ sơ Lưu trữ vẫn đọc qua ID và được loại khỏi tìm kiếm, danh sách.

**Câu hỏi cho chủ dự án**

- `profile_get` xếp ID lạ vào `missing`. `resolve` giữ nguyên ID lạ. Hai yêu cầu theo ID không mang phạm vi nên chỉ kiểm `wiki.prof` khi tìm được phạm vi sở hữu. Nếu cần trả `contract.provider_off` cả khi toàn bộ ID đều lạ, TL cần chốt nguồn phạm vi của yêu cầu.
