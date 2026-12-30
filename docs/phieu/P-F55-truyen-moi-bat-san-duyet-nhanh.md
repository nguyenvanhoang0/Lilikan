# P-F55 · Truyện mới bật sẵn «Duyệt nhanh» và ô «Vòng đời» của ý

- **Tạo lúc** 2026-12-30 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Bộ công cụ.
- **Bản sửa của** Không có. Tách 30/12 từ Phần 2 của [P-F11](P-F11-ghi-y-khong-mat-chu.md) theo mô phỏng [#1362](https://github.com/nguyenvanhoang0/Lilikan/pull/1362). Chủ dự án chốt 29/12 22:00. TL sửa 30/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md). Lọc nguồn tìm tách sang P-G27.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E61](P-E61-duyet-nhanh-that.md) ([P-E04](P-E04-noi-bo-cong-cu.md) đã gộp #1246); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F55`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 246–257 | 246–257 | 121 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tests/new_story.rs` | dòng 1–60 | 1–60 | 164 |
| 3 | `app/src/lib/bridge/sample-tools.ts` | dòng 1–60 | 1–60 | 304 |
| 4 | `docs/phieu/P-E61-duyet-nhanh-that.md` | dòng 24–60 | 24–60 | 507 |

## Mục tiêu

Tạo Truyện bằng «Viết tự do» hay «Kết hợp», mở Ý tưởng: có nút «Duyệt nhanh» và ô «Vòng đời», không phải tìm chỗ bật. Nay chỉ «Lập kế hoạch» có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tạo Truyện với từng cách viết | ba cách đầu có, «Tự chọn từ đầu» không |
| 2 | Truyện tạo trước phiếu này | giữ nguyên |
| 3 | Tắt rồi đổi sang cách viết khác | vẫn tắt |
| 4 | Thư viện chưa áp bộ nào | ý ở Thư viện cũng có |
| 5 | Truyện, Thư viện **đã áp** «Viết tự do» hay «Kết hợp» trước phiếu này | theo nội dung mới của bộ, vì lượt áp chỉ lưu tên bộ: nêu ở Bàn giao; mục tác giả tự tắt vẫn tắt |

## Phạm vi sửa

`docs/phat-trien/sqlite/danh_muc_ma.toml` (`[kit_base]`: thêm `idea.review` vào `free`, `mix`; phiếu cho phép); bộ thử `n6_framework/configuration/` và `n1_vault/rebuild/tests/`; `docs/phat-trien/hop-dong/` phần `mau-cong-cu/cfg_tools_cases.json`; cầu mẫu (`app/src/lib/bridge/sample-tools.ts`); tệp sinh.

## Hợp đồng

- Khoảng 23 ca Rust đổi kỳ vọng, đúng ở hai bộ này; kể tên ở Bàn giao, không đổi ca nào khác.
- Bộ công cụ sẽ ghi Ý tưởng ở mức «Nâng cao» cho Truyện mới, vì `idea.review` thuộc mức đó. **Giữ vậy tới khi chủ dự án chốt** có đưa tính năng này về mức Cơ bản không.
- **Làm sớm:** nay chưa ai áp được bộ nào ngoài mặc định, đổi danh mục sau bản có [P-E04](P-E04-noi-bo-cong-cu.md) thì Truyện đang dùng đổi theo.
- Tắt «Ghi ý nhanh» mà Tìm kiếm vẫn trả ý là việc của P-G27.
- Bảng A10 còn ghi không bật sẵn: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** đổi Truyện đã có.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn Duyệt nhanh ([P-E61](P-E61-duyet-nhanh-that.md)).

## Bàn giao

Điền trước khi mở PR.
