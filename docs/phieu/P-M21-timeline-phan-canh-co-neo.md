# P-M21 · Timeline: phần cảnh có neo Dàn ý hoặc Bản văn, tách cảnh và hàng Cần gắn lại

- **Tạo lúc** 2026-12-18 11:20 (UTC+07:00)
- **Ảnh hưởng đến** `modules/m04_tl/`, hợp đồng đọc Timeline (P-M22), Timeline × Wiki (P-M28), lệnh Timeline (P-B43).
- **Bản sửa của** Không có. Dự kiến đợt 3 (7C bước 1, neo), viết 18/12 sau khi P-A33 gộp.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-A33](P-A33-neo-van-ban-tao-doc-gan-lai.md) đã gộp); **Mở khóa** P-M22, P-M28 (dự kiến)

## Mục lục đọc

**4 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M21`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 1. Mức cơ bản · Tuyến tính theo chương | 824–868 | 967 |
| 2 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 38–137 | 38–137 | 543 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 1–170 | 1–170 | 526 |
| 4 | `docs/phieu/P-A33-neo-van-ban-tao-doc-gan-lai.md` | Bàn giao | 77–88 | 281 |

## Mục tiêu

Cảnh 31 có hai phần theo thứ tự: phần 1 neo Dàn ý vào đoạn [12, 40) của Doc dàn ý, phần 2 neo Bản văn vào đoạn [0, 120) của Chương 3. Tách phần 2 tại offset 60 giữ Scene ID 31 và cho ra phần 2a, 2b cùng neo mới; tách thành hai cảnh thì cảnh mới nhận phần 2b. Khi bên gọi báo neo mất đích hoặc mơ hồ, lõi giữ lần gắn cũ và tạo đúng một việc Cần gắn lại; gắn lại tay đóng việc đó.

## Bất biến

1. Phần cảnh chỉ trỏ tới lần gắn có thật của neo do M4 sở hữu (`owner_part = "m04_tl"`); tạo, gắn lại và đánh dấu mất đi qua ca dùng của N3 (P-A33) trong cùng giao dịch Workspace với ghi `tl_scene_parts`.
2. Thứ tự phần trong một cảnh liền mạch, không trùng; tách, xóa, đổi thứ tự giữ Scene ID và thành viên Arc của cảnh.
3. Tách phần: neo cũ giữ lịch sử; hai phần mới có neo mới trỏ hai nửa vùng, không chồng nhau và phủ đúng vùng cũ.
4. Mỗi (phần cảnh, vai neo, lần gắn gốc) có tối đa một việc Cần gắn lại; báo lại cùng khóa không nhân đôi (`UNIQUE` của `tl_anchor_issues`).
5. Việc Cần gắn lại đóng bằng `resolution_code` theo `[m04.anchor]`: `relinked` khi có lần gắn mới, `unlinked` khi tác giả bỏ neo của phần. Lần gắn cũ vẫn mở được.
6. Tính năng `tl.lin` tắt: lệnh của tác giả bị từ chối như P-M20; đọc vẫn chạy; ghi dấu mất đích do bên khác báo vẫn nhận (giữ để bắt kịp khi bật lại).

## Bảng ca

| # | Thao tác | Ngắt | Được |
|---|---|---|---|
| 1 | Thêm 2 phần, neo Dàn ý và Bản văn | — | đọc lại đúng thứ tự, đúng lần gắn |
| 2 | Thêm phần neo vào Doc của ngữ cảnh khác | — | `input.invalid`, không ghi |
| 3 | Tách phần 2 tại 60 | sau ghi neo mới, trước cập nhật phần | cảnh và phần như cũ, không neo mồ côi |
| 4 | Tách phần 2 tại 60 thành cảnh mới | — | cảnh 31 giữ phần 1, 2a; cảnh mới có 2b; Arc của 31 giữ |
| 5 | Báo mất đích cho phần 2 hai lần | — | một việc `lost`, lần gắn cũ giữ |
| 6 | Gắn lại tay phần 2 | — | lần gắn mới `relinked`, việc đóng `relinked` |
| 7 | Bỏ neo của phần 2 | — | việc đóng `unlinked`, phần còn mô tả |
| 8 | `tl.lin` tắt, tác giả tách phần | — | `conflict.state`, đọc vẫn được |
| 9 | Xóa phần giữa của cảnh 3 phần | — | thứ tự còn 1, 2 liền mạch |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (tệp mới cho phần cảnh và hàng Cần gắn lại, bộ thử). Không sửa N3; cần đổi N3 thì dừng và báo TL.

## Hợp đồng

- Bảng `tl_scene_parts`, `tl_anchor_issues` có sẵn (`m04_tl/0001`); không migration trừ khi kế hoạch chứng minh cần (TL chốt).
- Mã `issue_code`, `resolution_code` theo `[m04.anchor]` của danh mục (TL 18/12).
- Ca dùng nhận giao dịch bên gọi khi được gọi từ thao tác khác (tách Chương, dời Doc về sau), giống P-A33.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần cảnh và neo, tách, xóa, đổi thứ tự
- [ ] Hàng Cần gắn lại
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chín ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự dò neo khi lưu (bên phát hiện mất đích, phiếu N3 sau); Wiki × Timeline (P-M28); hợp đồng đọc Timeline (P-M22); lệnh Tauri (P-B43); giao diện.

## Bàn giao
