# P-C38 · Đóng app đúng lúc đang ghi chỉ mục: dưới 500 ms

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** đóng app, chỉ mục tìm kiếm.
- **Bản sửa của** Không có. TL viết 29/12, tách từ [P-B54](P-B54-vong-doi-worker-tim-kiem.md) theo số đo [#484](https://github.com/nguyenvanhoang0/Lilikan/pull/484) 21:00: sáu trên bảy tình huống đạt; đóng giữa lô 200 Chương còn 545 ms vì lệnh commit của tệp chỉ mục mất 0,5 đến 1,1 giây ở mọi cỡ lô.

- **Làn** C · **Bước** Đợt 5 (10-8, hiệu năng) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** xong · **Nhận** —
- **Cần có trước** — ([P-B54](P-B54-vong-doi-worker-tim-kiem.md) đã gộp #484); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C38`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 1–215 | 1–215 | 722 |
| 2 | `docs/phieu/P-B54-vong-doi-worker-tim-kiem.md` | dòng 30–71 | 30–71 | 614 |

## Mục tiêu

200 Chương đang chờ lập chỉ mục, tác giả đóng app đúng lúc đang ghi: cửa sổ đóng trong 500 ms ở p95. Nay 545 ms, lâu nhất 602 ms.

## Bất biến

1. Chỉ mục và con trỏ luôn khớp nhau sau khi mở lại, kể cả khi bị ngắt.
2. Không mất kết quả tìm; không đổi dạng tệp chỉ mục nếu chưa nêu ở kế hoạch.
3. Độ trễ lưu Chương không tăng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, `release`, 40 lượt | p95 dưới 500 ms |
| 2 | Bảy tình huống đo của P-B54 | không tình huống nào chậm hơn |
| 3 | Mất điện (tắt tiến trình) giữa commit | mở lại, bắt kịp đủ, không dựng lại từ đầu |
| 4 | Kho 20 triệu từ | nêu số |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `src-tauri/src/search/` nếu cần; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (phiếu cho phép).

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** kèm số đo bên trong lệnh commit: ghi WAL, đồng bộ đĩa, checkpoint, gộp đoạn FTS5. Chưa ai đo nên chưa biết vì sao.
- Hướng cần xét: checkpoint tách khỏi commit; `automerge` của FTS5; trả cửa sổ trước rồi để commit xong ở nền, nếu hạn thoát của tiến trình cho phép.

## Miền hỗ trợ

- Trong miền: MHT-07, MHT-08.
- **Ngoài miền:** đổi cỡ lô.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đo trên CI Windows đúng cách của P-B54.
  TL đóng phiếu 30/12, không sửa mã: xem Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  TL đóng phiếu 30/12, không sửa mã: xem Bàn giao.

## Không làm

Giao diện.

## Bàn giao

**TL đóng phiếu 30/12, không sửa mã,** theo mô phỏng [#1361](https://github.com/nguyenvanhoang0/Lilikan/pull/1361).

- Cửa sổ đã đóng **trước** khi app chờ chỉ mục: khi đóng bình thường app hủy cửa sổ rồi mới gọi `close_vault`. 545 ms là thời gian nhả khóa kho, tác giả không thấy.
- Phần lớn thời gian là SQLite chép WAL (checkpoint) sau commit, không phải FTS5: commit 36 đến 41 ms, tắt chép tự động còn 8 ms, nhưng phần chờ dời sang lúc đóng kết nối (48 đến 55 ms). Đo trên Linux.
- Chỉ gặp khi nhiều Chương đang chờ và đóng đúng lúc commit. Cùng nguyên nhân với [P-A77](P-A77-dong-kho-nhanh-tren-windows.md), chủ dự án đã chốt không sửa.
- Chỗ hở tìm được khi mô phỏng (mất điện làm Tìm kiếm thiếu mà vẫn báo đủ) sang [P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md).
