# Lilikan · Chỉ đường đọc tài liệu theo phần

- **Tạo lúc** 2026-12-03 16:40 (UTC+07:00)
- **Ảnh hưởng đến** [AGENTS.md](../../AGENTS.md) và mọi phiếu ở [docs/phieu](../phieu/README.md) dẫn tới tệp này; khi đổi tên mục trong 09, 10, 16, 17 hoặc thêm hợp đồng, cập nhật bảng dưới.
- **Bản sửa của** Không có.

Mỗi phiên đọc **phiếu việc + đúng các dòng dưới đây cho phần mình làm**, không đọc cả `docs/`. Nguồn chính khi có khác biệt: DDL v0 (`docs/phat-trien/sqlite/`) cho bảng, cột, chủ sở hữu; hợp đồng giao tiếp cho lệnh, lỗi, kiểu; 09 cho hành vi; quyết định mới nhất ở [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md).

## Luôn đọc

| Tài liệu | Phần |
|---|---|
| [AGENTS.md](../../AGENTS.md) | Toàn bộ (ngắn) |
| [Hợp đồng giao tiếp v0](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) | §2 lệnh, §3 ánh xạ kiểu, §4 lỗi |
| [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) | §3 quy ước, §6 bất biến DDL và lõi, §11.3 quy tắc từ v0 |
| [09 · Danh mục mô-đun](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun) và [Hợp đồng dùng chung](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#hop-dong-chung) | Nguyên tắc độc lập, ẩn và tắt |

## Theo phần

| Phần | Đặc tả hành vi | Dữ liệu (DDL v0) | Hợp đồng, danh mục | Thiết kế |
|---|---|---|---|---|
| **N1 Kho và dữ liệu** | [09 · N1](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-kho); [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5 ghi bền, §7 gói và sao lưu | `workspace/nen/0001_n1_kho.sql`, `0006_n1_ghi_chu_chuong.sql`, `0009_n1_moc_workspace.sql` | `tham_so_mac_dinh.toml` [luu], [goi], [su_kien]; lệnh `vault_*`; lỗi `vault.*`, `db.*`, `io.*` | F7, F8 (xóa, ca dữ liệu), Trạng thái |
| **N2 Thư viện và cấu trúc** | [09 · N2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01), [đích mở](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu); [16 · Thư viện](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md#thu-vien) | `0002_n2_cau_truc.sql`, `0005_n2_vi_tri_anh_can_xu_ly.sql` | Lệnh `lib_*`; `[review_item]` | A0, A1.x, F1, F2, F9 |
| **N3 Soạn thảo** | [09 · N3](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-02); 03 Yêu cầu soạn thảo; 04 Đa ngôn ngữ | `0003_n3_soan_thao.sql` | Lệnh `ed_*`; `[setting.local]` ed.* | A0 Studio, A14, L2, T1–T4 |
| **N4 Phiên bản và nhánh** | [09 · N4](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-phien-ban); [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.3 | `0004_n4_phien_ban.sql` | Lệnh `ver_*`; [lich_su] | A13 |
| **N5 Tìm kiếm** | [09 · N5](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-06) | `index/0001_n5_tim_kiem.sql` | `bo_dau.py`, `bo_dau_mau.json`; lệnh `search_*` | A0 tìm |
| **N6 Khung và cấu hình** | [09 · N6](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-khung); [17 · Thiết lập theo phạm vi](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi) | `0007_n6_cau_hinh.sql`, `0008_n6_cau_hinh_cuc_bo_theo_pham_vi.sql`, `journal/nen/`, `usage/`, `diagnostics/` | `[setting.*]`, `[kit_*]`, `[rule]`, `[feature]`; lệnh `cfg_*`; [phien], [chan_doan] | A10, P10, P10b, L1, L3 |
| **M1 Ý tưởng** | [09 · M1](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-03) | `workspace/m01_idea/` | — | A3 (form) |
| **M2 Wiki** | [09 · M2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-04); [Đặc tả 30/11](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md) §1 | `workspace/m02_wiki/` | `hop-dong/doc/wiki.v1.toml` (bên cung cấp); `[wiki_type]`, `[wiki_section]` | A6, A7, A9, A15 |
| **M3 Quan hệ và thế giới** | [09 · M3](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-quan-he); Đặc tả 30/11 §4 | `workspace/m03_rel/` | Đọc `wiki.v1`, `lich.v1` | A18 |
| **M4 Timeline** | [09 · M4](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-05), [neo và Cần xử lý](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#neo-canh-can-xu-ly); [17 · Neo và phần cảnh](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#neo-va-phan-canh) | `workspace/m04_tl/` | `timeline.v1` (bên cung cấp); `[tl_scene_type]` | A0 Timeline cột, A5 |
| **M5 Lịch** | [09 · M5](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-thoi-gian), [lịch hư cấu](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#lich-hu-cau); Đặc tả 30/11 §2–3 | `workspace/m05_cal/` | `lich.v1` (bên cung cấp); đọc `timeline.v1` | A16, A17 |
| **M6 Mệnh đề** | [09 · M6](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-menh-de) | `workspace/m06_prop/` | Đọc `wiki.v1`, `timeline.v1` | A8 |
| **M7 Dữ kiện theo mốc** | [09 · M7](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-theo-moc), [mốc và tiết lộ](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#moc-va-tiet-lo) | `workspace/m07_moc/` | Đọc `wiki.v1`, `timeline.v1`, `lich.v1` | A5, A9 |
| **M8 Hành trình viết** | [09 · M8](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-08) | `journal/m08_journey/` | Đọc bộ ghi phiên N6 | — |
| **M9 Tiến độ và đăng kỳ** | [09 · M9](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-tien-do) | `workspace/m09_pub/` | — | — |
| **M10 Đối chiếu bản dịch** | [09 · M10](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-07) | `workspace/m10_tr/` | Đọc `wiki.v1` | R1 |

Đường dẫn DDL tính từ `docs/phat-trien/sqlite/`. Mã bảng thiết kế (A0, F7…) tra ở [docs/thiet-ke](../thiet-ke/README.md).
