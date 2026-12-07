# P-C08 · Tìm kiếm theo bản chính sau khi đổi bản chính

- **Làn** C · **Bước** S3 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A05](P-A05-phien-ban-va-lich-su.md), [P-C04](P-C04-tim-kiem-co-ban.md) · **Mở khóa** —

## Mục tiêu

Sau khi tác giả đổi bản chính của một Doc, tìm kiếm trả nội dung của tip bản chính mới. Hiện N5 (P-C04, đã gộp) bỏ qua sự kiện `doc.main_changed`: đổi sang v1 thì tìm chữ của v2 vẫn ra, chữ của v1 không ra ([duyệt lại PR #64](https://github.com/nguyenvanhoang0/Lilikan/pull/64), mục 4). Lỗi ở mã đã gộp nên mở phiếu mới theo [duyet-pr.md](../quy-trinh/duyet-pr.md) §7.

## Đọc

- [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 5
- [17 §6.2](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (tính ngoài giao dịch ghi; con trỏ bên nhận)
- [A13 · Phiên bản và luồng mở](../thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md) phần tìm kiếm đọc bản chính
- `crates/lilikan-core/src/foundation/n5_search/index.rs` (bên nhận sự kiện)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`

## Hợp đồng

Không đổi lệnh.

## Dữ liệu

Bên nhận N5 xử lý `doc.main_changed`: lập lại chỉ mục của Doc theo tip bản chính mới, cùng quy tắc với `doc.saved`. Không ghi bảng ngoài N5.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; đổi bản chính qua `ver_set_main`, bản chính tự động khi lưu (`main_auto`).
- Ngoài miền: như P-C04.

## Tiến độ

- [x] Xử lý `doc.main_changed` ở bên nhận N5
- [x] Ca thử ghép N4 và N5 (đã viết, chưa chạy)

## Nghiệm thu

- [ ] Lưu "hải đăng" ở v1, tạo v2 và lưu "mưa ngâu", đặt v1 làm bản chính: tìm "hải đăng" ra Doc, tìm "mưa ngâu" không ra
- [ ] Đổi lại v2: kết quả đảo theo
- [ ] Lỗi ghi Index giữ nguyên con trỏ và thử lại được, như P-C04
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi xếp hạng, không đổi bộ bỏ dấu.

## Bàn giao

- Nền main: `4567f9b`. Commit xử lý: `5f97cf6`; commit bộ thử: `f327e93`.
- Đã thêm ca ghép N4–N5 kiểm bản chính tự động khi lưu, đổi tay hai chiều, lỗi ghi Index giữ con trỏ và thử lại. Chưa xác nhận kết quả chạy.
- Kiểm cục bộ chưa chạy: môi trường không có Cargo, pnpm, gh, không phân giải được github.com để lấy checkout. Dùng API GitHub tạo nhánh từ main và commit thay cho git/gh. Chưa đánh dấu nghiệm thu.
- CI chưa chạy (không có workflow run hoặc trạng thái commit sau khi mở PR #70).
- Còn mở P-C08: chạy đủ kiểm AGENTS.md, tự duyệt đầy đủ và xác nhận CI trước khi chuyển cho_duyet.
- Câu hỏi cho chủ dự án: Không có câu hỏi đặc tả mới.
- Phiếu kế: —. Hạn mức đã dùng: không biết.
