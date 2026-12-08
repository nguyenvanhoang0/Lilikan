# P-B16 · Giao diện sập không làm kẹt cửa sổ và kho

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N0, N13) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md), [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md); chốt hai dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md)

## Mục lục đọc

**7 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B16`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.2. Vòng ghi và quyền sửa › khối Bất biến kết phiên | 252–259 | 527 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 1 (07/12) | 83–112 | 727 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 3 (07/12) | 137–161 | 372 |
| 4 | `docs/phieu/P-B13-huy-dong-vo-hieu-yeu-cau-cho.md` | Bàn giao | 47–80 | 798 |
| 5 | `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` | 2. Lệnh Tauri | 27–57 | 990 |
| 6 | `app/src/lib/bridge/runtime.ts` | toàn tệp | 1–35 | 207 |
| 7 | `src-tauri/src/main.rs` | toàn tệp | 1–117 | 316 |

## Mục tiêu

Khi tiến trình WebView2 của Lilikan sập hoặc bị tắt, tác giả vẫn thoát được app và mở lại được kho, chỉ mất phần chưa qua nhịp lưu. Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12: tắt nhóm "WebView2 Manager" trong Task Manager làm cửa sổ đen, bấm X không đóng, tiến trình chính vẫn giữ khóa kho nên lần mở sau báo `vault.locked`.

## Nguyên nhân (đọc mã `main` 274fcaa)

- `app/src/lib/bridge/runtime.ts`: yêu cầu đóng chờ giao diện chốt phần đang sửa rồi mới hủy cửa sổ (17 §5.2, bất biến kết phiên). Giao diện đã chết thì không bao giờ trả lời, cửa sổ ở lại mãi.
- `src-tauri/src/main.rs`: không nghe sự kiện tiến trình WebView2 lỗi, không có đường đóng dự phòng phía Rust.
- Khóa kho (`fs2`, `n1_vault/storage/mod.rs`) đúng thiết kế: nhả khi tiến trình chính chết. Không sửa.

## Bất biến

(TL điền trước `san_sang`, sau khi chốt các dòng Cần chốt.)

## Bảng ca

(TL điền trước `san_sang`: sự kiện × điểm ngắt × thứ tự.)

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
