# Lilikan · Quy trình một phiên viết mã

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [AGENTS.md](../../AGENTS.md) (dẫn tới đây); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §8 (bản này là dạng làm được của bảng đó). Cập nhật 05/12: đọc miền hỗ trợ trước khi sửa (mục 2), sửa sau khi duyệt theo nhóm bất biến (mục 6).
- **Bản sửa của** Không có.

Áp dụng cho mọi tài khoản (Claude và AI khác). Mục tiêu: không sửa chồng, không lệch hợp đồng, phiên sau bắt đầu được từ trạng thái đã xác nhận.

## 1. Bắt đầu

```sh
git fetch origin && git switch main && git pull --ff-only
git switch -c lam/<mã-phiếu>-<mô-tả-ngắn>
```

- Đọc phiếu, đổi trạng thái thành `dang_lam` và ghi tên tài khoản (commit đầu của nhánh).
- Kiểm phiếu cần có trước đã `xong`. Chưa xong thì dừng, báo `bi_chan`.
- **Kiểm điều kiện trước khi đọc** (08/12): `python3 tools/check_phieu_doc.py --gate bat-dau <mã-phiếu>` (bước khác xem [mục lục theo bước](muc-luc-doc-theo-buoc.md), Bước 0). Có dòng DỪNG thì không đọc tài liệu, không dựng môi trường, chỉ báo lý do.
- **Đọc theo Mục lục đọc của phiếu** (08/12): đọc mục lục của bước (`--print-step bat-dau`) và của phiếu (`python3 tools/check_phieu_doc.py --print <mã-phiếu>`). Lệnh in đúng N mục, mỗi mục là một phần của tệp (mục, khối, dòng bảng), không phải cả tệp. Đọc đủ N/N mục trước khi sửa; không mở cả tệp tài liệu chỉ để tìm. Cần thêm một phần ngoài mục lục thì ghi phần đó và lý do vào Bàn giao. Ghi "Đã đọc N/N" vào Bàn giao.
- **Phiếu UI/UX** (quyết định 08/12): phiếu có dấu **UI/UX** ở dòng đầu, hoặc có Phạm vi sửa chạm màn hình, thành phần, token, chữ giao diện hay tương tác của tác giả (`app/src/app/`, `app/src/lib/ui/`, `app/src/lib/features/`, phần hiển thị của `app/src/lib/editor/`).
  - Chỉ nhận khi tài khoản là **Claude mở được canvas gốc** «Lilikan · Thiết kế UI/UX» (https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42). Không mở được thì dừng, không nhận phiếu, báo chủ dự án.
  - **Canvas là chuẩn** về bố cục, kích thước, chữ, màu, trạng thái và tương tác. Đọc bảng trên canvas (bản hiện hành), không chỉ bản sao `docs/thiet-ke/`; hai bên khác nhau thì theo canvas và ghi chỗ khác vào Bàn giao. Các bảng trong canvas khác nhau thì theo A0 và A1.2 như `docs/thiet-ke/README.md`. Canvas trái đặc tả hiện hành về dữ liệu hay hành vi thì ghi câu hỏi cho chủ dự án, không tự chọn.
  - Ca nghiệm thu bắt buộc: ảnh chụp từng màn và trạng thái đặt cạnh bảng canvas tương ứng, kèm danh sách chỗ lệch còn lại và lý do; lệch không có lý do là chưa xong.

## 2. Trước khi sửa

- Tìm thứ có sẵn để dùng lại: kiểu trong `crates/lilikan-core/src/common`, thành phần trong `app/src/lib/ui`, lệnh trong `hop-dong/lenh_nen_v0.toml`.
- Liệt kê thư mục sẽ chạm; đối chiếu [SO_HUU.toml](../../SO_HUU.toml). Ngoài làn của phiếu thì dừng lại, hỏi người duyệt hoặc tách phiếu.
- Đọc mục **Miền hỗ trợ** của phiếu. Mã phủ đúng miền đó; ca ngoài miền ghi thành câu hỏi ở Bàn giao.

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

- Điền mục Bàn giao của phiếu: "Đã đọc N/N" (kèm phần đọc thêm ngoài mục lục nếu có), commit, lệnh kiểm và kết quả, phần còn mở (có mã), phiếu kế.
- Đổi trạng thái `cho_duyet`, mở PR vào `main` theo mẫu. Một PR một phiếu.
- Không gộp PR của chính mình. Không đẩy thẳng `main`.

## 6. Sửa sau khi duyệt

Áp dụng cho bản sửa **lỗi Chặn**. Mục Nên sửa và Gợi ý sửa bình thường.

1. **Liệt kê bất biến trước khi sửa.** Với lỗi chạm một cơ chế, ghi các bất biến cơ chế đó phải giữ, ví dụ của P-A01 là năm trạng thái tệp: mới, hợp lệ, lạ, migration lỗi, đang phục hồi. Mỗi bất biến có đúng một bộ thử. Sửa theo nhóm bất biến, không sửa từng ca một.
2. **Ca tái hiện thành bộ thử hồi quy.** Ca "đầu vào X → được Y, đáng lẽ Z" của người duyệt trở thành bộ thử và phải **đỏ** trên mã trước khi sửa (ghi lệnh chạy và kết quả vào Bàn giao), rồi xanh sau khi sửa.
3. **Không tự thêm cơ chế** ([duyet-pr.md](duyet-pr.md) §7, Bản sửa không tự mở rộng).
4. **Phản hồi từng mục.** Mỗi lỗi Chặn có một dòng trả lời: đã sửa ở commit nào, bộ thử nào chứng minh, hoặc phản biện kèm lý do.

## Khi hai phiếu cần cùng một thay đổi chung

Người làm trước mở phiếu `TL` nhỏ cho thay đổi chung (kiểu, lệnh, thành phần UI chung), gộp trước; phiếu sau rebase lên `main`. Không sửa cùng một tệp hợp đồng ở hai nhánh song song.
