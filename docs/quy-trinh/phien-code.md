# Lilikan · Quy trình một phiên viết mã

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [AGENTS.md](../../AGENTS.md) (dẫn tới đây); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §8 (bản này là dạng làm được của bảng đó).
- **Bản sửa của** Không có.

Áp dụng cho mọi tài khoản (Claude và AI khác). Mục tiêu: không sửa chồng, không lệch hợp đồng, phiên sau bắt đầu được từ trạng thái đã xác nhận.

## 1. Bắt đầu

```sh
git fetch origin && git switch main && git pull --ff-only
git switch -c lam/<mã-phiếu>-<mô-tả-ngắn>
```

- Đọc phiếu, đổi trạng thái thành `dang_lam` và ghi tên tài khoản (commit đầu của nhánh).
- Kiểm phiếu cần có trước đã `xong`. Chưa xong thì dừng, báo `bi_chan`.
- Đọc đúng các mục phiếu chỉ tới và [chỉ đường](chi-duong.md) của phần mình.

## 2. Trước khi sửa

- Tìm thứ có sẵn để dùng lại: kiểu trong `crates/lilikan-core/src/common`, thành phần trong `app/src/lib/ui`, lệnh trong `hop-dong/lenh_nen_v0.toml`.
- Liệt kê thư mục sẽ chạm; đối chiếu [SO_HUU.toml](../../SO_HUU.toml). Ngoài làn của phiếu thì dừng lại, hỏi người duyệt hoặc tách phiếu.

## 3. Trong phiên

- Làm theo ca dùng, từ hợp đồng vào trong: kiểu và lệnh → ca dùng → lưu trữ → bộ thử. Giao diện nối adapter theo hợp đồng; adapter mẫu và thật trả cùng kiểu.
- Mã, số, tên lấy từ danh mục (`danh_muc_ma.toml`, `tham_so_mac_dinh.toml`, `loi.toml`). Không đặt hằng mới trong mã.
- Theo [quy-uoc-ma.md](quy-uoc-ma.md): định danh tiếng Anh theo bảng từ, chú thích tiếng Việt, chữ giao diện qua `t()`.
- Mỗi hành vi mới có bộ thử gần nó. Mô-đun có ba bộ thử: chạy một mình, phụ thuộc tắt, kết hợp.
- Gặp chỗ đặc tả chưa nói: chọn cách hẹp nhất, ghi câu hỏi vào mục Bàn giao của phiếu.

## 4. Trước khi kết thúc

Tự duyệt diff theo [duyet-pr.md](duyet-pr.md) (đủ danh sách, như người duyệt vòng 1) và rà: mã chết, biến thể thành phần trùng, CSS toàn cục, đường gọi cũ, adapter mẫu còn trong luồng thật, cấu hình tạm. Rồi chạy:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
python3 docs/phat-trien/sqlite/kiem_tra.py
python3 docs/phat-trien/hop-dong/kiem_hop_dong.py
python3 tools/check_boundaries.py   # và mọi tools/check_*.py khác
# khi đã có app/: cd app && pnpm run check && pnpm run lint && pnpm run format:check
git status   # kiểu TS trong app/src/lib/types/gen thay đổi thì commit cùng
```

Giao diện có đổi: chụp màn hình trạng thái thường, rỗng, lỗi và cửa sổ hẹp, đính vào PR.

## 5. Bàn giao

- Điền mục Bàn giao của phiếu: commit, lệnh kiểm và kết quả, phần còn mở (có mã), phiếu kế.
- Đổi trạng thái `cho_duyet`, mở PR vào `main` theo mẫu. Một PR một phiếu.
- Không gộp PR của chính mình. Không đẩy thẳng `main`.

## Khi hai phiếu cần cùng một thay đổi chung

Người làm trước mở phiếu `TL` nhỏ cho thay đổi chung (kiểu, lệnh, thành phần UI chung), gộp trước; phiếu sau rebase lên `main`. Không sửa cùng một tệp hợp đồng ở hai nhánh song song.
