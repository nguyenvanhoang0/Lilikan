# Lilikan · DDL SQLite

- **Tạo lúc** 2026-12-02 15:58 (UTC+07:00)
- **Ảnh hưởng đến** [Thiết kế SQLite](../Lilikan-Thiet-ke-SQLite-2026-12-02.md) (thư mục này là phần DDL của tài liệu đó).
- **Bản sửa của** Không có.

Mỗi tệp `.sql` là một migration của đúng một chủ. **DDL v0 đóng ngày 03/12**: từ đây thêm thay đổi bằng tệp mới số kế tiếp trong đúng thư mục, không sửa các tệp đã có. Chỗ trống mở rộng và quy tắc ở [Thiết kế SQLite §11](../Lilikan-Thiet-ke-SQLite-2026-12-02.md#v0).

| Thư mục | Tệp SQLite | Chủ |
|---|---|---|
| `workspace/nen/` | `workspace.sqlite3` | Phần nền N1–N4, N6; chủ ghi trong tên tệp (`0002_n2_…`) |
| `workspace/m01_idea/` … `workspace/m10_tr/` | `workspace.sqlite3` | Mỗi mô-đun một thư mục (M8 ở `journal/`) |
| `journal/nen/`, `journal/m08_journey/` | `journal.sqlite3` | Bộ ghi phiên (N6), Hành trình viết (M8) |
| `index/`, `usage/`, `diagnostics/` | tệp cùng tên | N5, N6 |
| `du_lieu_mau/` | — | Dữ liệu mẫu cho bộ kiểm |
| `json/`, `cot_json.toml` | — | Hợp đồng nội dung của cột JSON: JSON Schema 2020-12 và ánh xạ cột → schema |
| `danh_muc_ma.toml` | — | Mã dùng chung: phần, mô-đun cần, kind, event_kind, feature_key, mã mở, mã dự trữ; nhãn và mục Wiki, loại cảnh, việc Cần xử lý, quy tắc kiểm tra, bộ công cụ, khóa thiết lập |
| `tham_so_mac_dinh.toml` | — | Tham số mặc định của lõi: nhịp tự lưu, giữ lịch sử, lô gói, phiên, chẩn đoán, mục tiêu hiệu năng |
| `bo_dau.py`, `bo_dau_mau.json` | — | Bộ bỏ dấu tham chiếu cho tìm kiếm và ca chuẩn lõi Rust phải khớp |
| `so_chu_so_huu.toml` | — | Sổ chủ sở hữu: mỗi bảng một mục với chủ, cách đóng gói, migration tạo ra |
| `kiem_tra.py` | — | Dựng mọi tệp, nạp dữ liệu mẫu, chạy ca kiểm |

```sh
python3 kiem_tra.py            # kiểm
python3 kiem_tra.py --giu out  # kiểm và giữ các tệp .sqlite3 ở thư mục out
python3 kiem_tra.py --tao-so   # sinh lại sổ chủ sở hữu sau khi thêm migration
```

Quy tắc migration mô-đun: chỉ tạo hoặc sửa bảng có tiền tố của mình; FK chỉ tới bảng của mình và bảng nền; cần thêm gì ở nền thì làm migration trong `workspace/nen/`. Bộ kiểm báo lỗi nếu phạm.
