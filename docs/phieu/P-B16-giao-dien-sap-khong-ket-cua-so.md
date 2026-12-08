# P-B16 · Giao diện sập không làm kẹt cửa sổ và kho

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md), [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md); chốt hai dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md)

## Mục tiêu

Khi tiến trình WebView2 của Lilikan sập hoặc bị tắt, tác giả vẫn thoát được app và mở lại được kho, chỉ mất phần chưa qua nhịp lưu. Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12: tắt nhóm "WebView2 Manager" trong Task Manager làm cửa sổ đen, bấm X không đóng, tiến trình chính vẫn giữ khóa kho nên lần mở sau báo `vault.locked`.

## Nguyên nhân (đọc mã `main` 274fcaa)

- `app/src/lib/bridge/runtime.ts`: yêu cầu đóng chờ giao diện chốt phần đang sửa rồi mới hủy cửa sổ (17 §5.2, bất biến kết phiên). Giao diện đã chết thì không bao giờ trả lời, cửa sổ ở lại mãi.
- `src-tauri/src/main.rs`: không nghe sự kiện tiến trình WebView2 lỗi, không có đường đóng dự phòng phía Rust.
- Khóa kho (`fs2`, `n1_vault/storage/mod.rs`) đúng thiết kế: nhả khi tiến trình chính chết. Không sửa.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.2, khối "Bất biến kết phiên" (bất biến 2, 5, 7)
- P-B10 mục Bàn giao (cổng kết phiên, `requestWindowClose`) và P-B13 (thế hệ yêu cầu đóng)
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`src-tauri/src/`, `app/src/lib/bridge/`, `app/src/lib/workspace/`, `app/tests/`. Tham số mới (nếu chốt) đi qua PR TL vào `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` trước.

## Hợp đồng

Không thêm lệnh. Đóng dự phòng và tải lại giao diện nằm hoàn toàn trong adapter Tauri.

## Dữ liệu

Không ghi bảng mới. Phần đã lưu bền giữ nguyên; điểm Viết tiếp là điểm đã ghi gần nhất.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; tiến trình WebView2 sập, bị tắt hoặc không trả lời yêu cầu đóng; tiến trình chính còn sống.
- Ngoài miền: tiến trình chính bị tắt (đã có ở P-B10 ca Người kiểm 2).
- **Cần chốt trước `san_sang`:** hạn chờ giao diện trả lời yêu cầu đóng là bao lâu (tham số mới, không đặt hằng trong mã).
- **Cần chốt trước `san_sang`:** WebView2 sập thì tự tải lại giao diện ngay (vào lại Viết tiếp), hay hiện hộp báo trước; giới hạn số lần tự tải lại trong một tiến trình.

## Tiến độ

- [ ] Viết ca đỏ: giả lập giao diện không trả lời yêu cầu đóng (bridge Tauri mô phỏng như ca Node của P-B10 vòng 2)
- [ ] Đóng dự phòng phía Rust: quá hạn chờ thì hủy cửa sổ và thoát, nhả khóa kho
- [ ] Nghe sự kiện tiến trình WebView2 lỗi, tải lại giao diện theo quyết định đã chốt
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca: giao diện không trả lời yêu cầu đóng, sau hạn chờ cửa sổ bị hủy và tiến trình thoát
- [ ] Ca: giao diện trả lời trong hạn, các ca kết phiên của P-B10 (B10-1 đến B10-10) và P-B13 vẫn đạt
- [ ] **Người kiểm:** trên Windows tắt nhóm "WebView2 Manager" giữa lúc gõ: app không còn cửa sổ đen kẹt; mở lại (hoặc tự tải lại) vào đúng Chương, chỉ mất phần chưa qua nhịp lưu
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi khóa kho, vòng lưu, lệnh. Mở lần hai khi kho đang mở: [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md).

## Bàn giao

(Người làm điền khi xong)
