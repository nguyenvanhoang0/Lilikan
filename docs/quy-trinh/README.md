# Lilikan · Quy trình làm việc nhiều AI

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [AGENTS.md](../../AGENTS.md), [docs/phieu](../phieu/README.md), [SO_HUU.toml](../../SO_HUU.toml).
- **Bản sửa của** Không có. Hiện thực hóa [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §7–9 cho nhiều tài khoản AI cùng viết mã.

| Tệp | Dùng khi |
|---|---|
| [muc-luc-doc-theo-buoc.md](muc-luc-doc-theo-buoc.md) | **Bắt đầu mọi bước**: bước 0 kiểm điều kiện (`--gate`), rồi mục lục đọc của bước (`--print-step`) và của phiếu (`--print`) |
| [chi-duong.md](chi-duong.md) | Biết phần mình làm cần đọc mục nào |
| [phieu-viec.md](phieu-viec.md) | Viết hoặc nhận phiếu: mẫu, Hạng, phiếu Cơ chế, phiếu UI/UX, quyết định của TL, mục lục đọc |
| [phien-code.md](phien-code.md) | Mỗi phiên viết mã, từ lúc tạo nhánh đến mở PR; mốc dừng cứng; sửa sau duyệt |
| [ra-soat-dinh-ky.md](ra-soat-dinh-ky.md) | Chạy hai lượt đối chiếu định kỳ: giao diện đã làm với thiết kế, chức năng với mong muốn của dự án |
| [ra-soat-chu-viet.md](ra-soat-chu-viet.md) | Chạy lượt rà chữ tiếng Việt mỗi giờ và bản tổng hợp 6:00 để chủ dự án chốt trước khi dịch |
| [thuat-ngu-tieng-anh.md](thuat-ngu-tieng-anh.md) | Dịch hay sửa chữ tiếng Anh của giao diện |
| [duyet-pr.md](duyet-pr.md) | Duyệt PR: mức góp ý, độ sâu và giới hạn vòng theo Hạng, đóng băng quy trình theo đợt |
| [mau-duyet.md](mau-duyet.md) | Mẫu lời nhắc và báo cáo cho người duyệt |
| [mien-ho-tro.md](mien-ho-tro.md) | Biết đầu vào nào mã phải xử lý đúng; viết mục Miền hỗ trợ của phiếu |
| [quy-uoc-ma.md](quy-uoc-ma.md) | Đặt tên, chú thích, lỗi, bộ thử, chữ giao diện, định dạng |

Quy tắc ngắn cho mọi tài khoản nằm ở [AGENTS.md](../../AGENTS.md) gốc repo; Claude Code đọc qua `CLAUDE.md`, các công cụ khác (Codex, Copilot, Cursor, Gemini) đọc `AGENTS.md` trực tiếp.

Tài liệu phát triển liên quan: [Các nhóm ca biên N0–N13](../phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md) (dấu Cơ chế), [Trạng thái điều phối](../phat-trien/Lilikan-Trang-thai-dieu-phoi.md) (đợt hiện tại, quyết định chờ). Công cụ: `tools/check_phieu_doc.py` (`--status`, `--gate`, `--print`, `--print-step`, `--fix`), `tools/quick_check.py`, `tools/setup_env.sh`.
