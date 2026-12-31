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
| `bo_dau.py`, `bo_dau_mau.json`, `dat_dau_mau.json` | — | Bộ bỏ dấu tham chiếu cho tìm kiếm và ca chuẩn lõi Rust phải khớp; bảng quy hai cách đặt dấu («Hòa», «Hoà») dùng chung với giao diện |
| `so_chu_so_huu.toml` | — | Sổ chủ sở hữu: mỗi bảng một mục với chủ, cách đóng gói, migration tạo ra |
| `kiem_tra.py` | — | Dựng mọi tệp, nạp dữ liệu mẫu, chạy ca kiểm |

```sh
python3 kiem_tra.py            # kiểm
python3 kiem_tra.py --giu out  # kiểm và giữ các tệp .sqlite3 ở thư mục out
python3 kiem_tra.py --tao-so   # sinh lại sổ chủ sở hữu sau khi thêm migration
```

Quy tắc migration mô-đun: chỉ tạo hoặc sửa bảng có tiền tố của mình (bảng theo máy, không vào gói, mang `local_` trước tiền tố, ví dụ `local_idea_*`; đóng gói `may`, quyết định 20/12 cho P-M26); FK chỉ tới bảng của mình và bảng nền; cần thêm gì ở nền thì làm migration trong `workspace/nen/`. Bộ kiểm báo lỗi nếu phạm.

## Khoảng số migration (P-T01, 11/12)

Sổ `schema_migrations` khóa theo `(owner, seq)`, với `owner` là tên thư mục (`nen`, `m02_wiki`…) và `seq` là bốn chữ số đầu tên tệp. Bộ chạy áp mọi tệp chưa có trong sổ theo thứ tự đường dẫn, nên khoảng có chỗ trống vẫn chạy đúng. Hai phiếu song song chỉ đụng nhau khi ghi vào cùng một thư mục, nên chỉ `workspace/nen/` (N1–N4, N6 dùng chung) phải chia khoảng theo phần. Mỗi thư mục khác có một chủ, dùng số kế tiếp trong khoảng của mình.

| Thư mục | Chủ | Đã có | Khoảng cho đợt 2, 3 |
|---|---|---|---|
| `workspace/nen/` | N1 | 0001–0009 (cả nhóm; N1 `0009_n1_moc_workspace`) | 0010–0019 |
| `workspace/nen/` | N2 | | 0020–0029 |
| `workspace/nen/` | N3 | | 0030–0039 |
| `workspace/nen/` | N4 | | 0040–0049 |
| `workspace/nen/` | N6 | | 0050–0059 |
| `workspace/m01_idea/` … `workspace/m10_tr/` (9 thư mục) | mô-đun cùng tên | 0001 (`m02_wiki`, `m03_rel`: 0001–0002) | tiếp theo số đã có, tới 0099 |
| `journal/nen/` | N6 | 0001–0007 | 0008–0099 |
| `journal/m08_journey/` | M8 | 0001 | 0002–0099 |
| `index/` | N5 | 0001–0003 | 0004–0099 |
| `usage/`, `diagnostics/` | N6 | 0001 | 0002–0099 |

Ví dụ: A15 (N1) cần bảng mới ở `workspace.sqlite3` thì tạo `workspace/nen/0010_n1_<tên>.sql`; khung M03 tạo `workspace/m03_rel/0003_<tên>.sql`. Trong `workspace/nen/`, tệp không được dựa vào bảng do tệp số lớn hơn tạo: N1 `0010` gộp sau N6 `0050` thì không tham chiếu bảng của `0050`, vì kho mới chạy theo thứ tự tên tệp (`0010` trước `0050`). Hết khoảng thì xin thêm bằng PR TL. **Thứ tự chạy khác nhau thì kết quả phải như nhau:** khoảng chỉ đặt chỗ cho số, còn sổ cho phép tệp số nhỏ đến sau tệp số lớn (kho nâng cấp chạy tệp mới sau cùng). Hai migration chạm dữ liệu hoặc lược đồ liên quan (ví dụ `0010` chèn hàng, `0050` điền cột cho hàng đó) phải cho cùng kết quả khi `0010` chạy trước `0050` (kho mới) và khi `0050` chạy trước `0010` (kho đã nâng cấp); phiếu kiểm cả hai đường. Người duyệt tái hiện lỗi này ngày 11/12: kho mới ra cờ 2, kho nâng cấp ra cờ 1.
