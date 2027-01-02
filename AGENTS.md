# Lilikan · Hướng dẫn cho người và AI viết mã

Lilikan là ứng dụng viết truyện dài chạy ngoại tuyến trên Windows: Tauri 2, Svelte 5 + TypeScript, Tiptap 3, Rust, SQLite (FTS5).
Repo này giữ cả mã nguồn và tài liệu phát triển. Tài liệu nghiên cứu, thị trường ở repo riêng `Lilikan-doc`.

## Đọc gì trước khi làm

1. **Phiếu việc** được giao: `docs/phieu/<mã>.md`. Phiếu ghi đúng các mục tài liệu cần đọc; không đọc toàn bộ `docs/`.
2. **Chỉ đường**: `docs/quy-trinh/chi-duong.md` cho biết mỗi phần nền, mô-đun đọc mục nào của đặc tả.
3. **Quy trình phiên**: `docs/quy-trinh/phien-code.md`. Làm đúng thứ tự: kiểm nhánh, đọc phiếu, sửa trong vùng của mình, chạy kiểm, mở PR theo mẫu.
4. **Quy ước mã**: `docs/quy-trinh/quy-uoc-ma.md` (tên, chú thích, lỗi, bộ thử, chữ giao diện).
5. **Miền hỗ trợ**: `docs/quy-trinh/mien-ho-tro.md`. Mã chỉ cần xử lý đúng đầu vào trong miền.

## Bố cục

| Đường dẫn | Nội dung |
|---|---|
| `crates/lilikan-core/` | Lõi Rust, không phụ thuộc Tauri. `common/` kiểu dùng chung, `foundation/n1…n6` phần nền, `modules/m01…m10` mô-đun, `contracts/` hợp đồng đọc giữa mô-đun |
| `src-tauri/` | Adapter Tauri 2 (lệnh, cửa sổ, hộp chọn tệp). Không SQL, không nghiệp vụ |
| `app/` | Giao diện Svelte 5. `src/lib/types/gen/` sinh từ Rust, không sửa tay |
| `docs/phat-trien/sqlite/` | **DDL v0** (nguồn chính cho bảng, cột, chủ sở hữu), danh mục mã, tham số mặc định, bộ bỏ dấu, bộ kiểm |
| `docs/phat-trien/hop-dong/` | Lệnh Tauri, mã lỗi, hợp đồng đọc Wiki/Timeline/Lịch kèm JSON Schema và bản giả |
| `docs/hien-hanh/` | Đặc tả sản phẩm hiện hành (09 mô-đun, 10–11 dữ liệu, 15 kế hoạch, 16 điều hướng, 17 lưu trữ) |
| `docs/thiet-ke/` | Bản sao bộ thiết kế từ canvas gốc (HTML các bảng, mục lục, quyết định giao diện); canvas mới là chuẩn |
| `docs/quy-trinh/`, `docs/phieu/` | Quy trình làm việc và phiếu việc |
| `SO_HUU.toml` | Thư mục nào thuộc phần nào, làn nào |
| `tools/` | Công cụ kiểm và sinh mã (`check_*.py` tự chạy trong CI) |

## Quy tắc cứng

- **Một chủ ghi.** Mỗi bảng do đúng một phần ghi (`docs/phat-trien/sqlite/so_chu_so_huu.toml`). Cần ghi dữ liệu phần khác thì gọi ca dùng của phần đó trong cùng giao dịch.
- **Mô-đun không import mô-đun khác.** Đọc nhau qua `crate::contracts`. Phần nền không phụ thuộc mô-đun. `tools/check_boundaries.py` chặn, kể cả câu SQL viết thẳng ghi vào bảng của phần khác.
- **Không sửa migration đã có.** Thay đổi schema là tệp mới số kế tiếp trong đúng thư mục chủ (`docs/phat-trien/sqlite/README.md`). Không thêm `CHECK IN` cho tập sẽ còn tăng.
- **Không tự đặt mã, số, tên.** Mã loại, sự kiện, thiết lập, quy tắc: `danh_muc_ma.toml`. Số (nhịp lưu, giữ lịch sử, lô): `tham_so_mac_dinh.toml`. Mã lỗi: `hop-dong/loi.toml`. Tên lệnh: `hop-dong/lenh_nen_v0.toml`.
- **Lệnh Tauri** tên `<tiền tố>_<đối tượng>_<việc>`, một `Req` một `Res`, trả `Result<Res, AppError>`; mutation có `op_id`; sửa Doc có `expected_rev`.
- **Tìm kiếm tiếng Việt** dùng đúng `bo_dau.py` phiên bản 1 (ca chuẩn `bo_dau_mau.json`).
- **Giao diện** theo canvas gốc «Lilikan · Thiết kế UI/UX» (artifact Claude, https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42): canvas là **chuẩn**, `docs/thiet-ke/` chỉ là bản sao để tra và có thể cũ. **Phiếu UI/UX** do tài khoản Claude mở được canvas gốc nhận làm và duyệt; **trong chế độ khung tạm (quyết định 11/12, đang hiệu lực) tài khoản nào cũng nhận**, dựng từ bản sao `docs/thiet-ke/`, phần hình vào nợ hình, và không được dừng ở bước 0 chỉ vì không mở được canvas (`docs/quy-trinh/phien-code.md` §1). Nhóm lựa chọn đơn trên 3 mục dùng dropdown; vùng dạng canvas kéo được hai chiều.
- **Chỉ sửa thư mục của làn trong phiếu.** Cần chạm chỗ khác: ghi lý do trong PR.
- **Mã viết tiếng Anh, chú thích viết tiếng Việt.** Định danh, tên tệp mã, chuỗi chẩn đoán: tiếng Anh. Chữ hiện cho tác giả qua khóa dịch `t()`. Không `unwrap`/`expect`/`panic` ngoài bộ thử (lint chặn). Chi tiết và bảng từ: `docs/quy-trinh/quy-uoc-ma.md`.

## Lệnh

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test   # lõi Rust; cargo test cũng sinh lại kiểu TS
python3 docs/phat-trien/sqlite/kiem_tra.py        # DDL, danh mục, tham số, bỏ dấu (cần: pip install jsonschema referencing)
python3 docs/phat-trien/hop-dong/kiem_hop_dong.py # hợp đồng giao tiếp và hợp đồng đọc
python3 tools/check_boundaries.py                 # ranh giới thư mục (CI chạy mọi tools/check_*.py)
bash tools/setup_env.sh                           # dựng môi trường một lần (thư viện Tauri, pnpm, Chromium)
python3 tools/quick_check.py                      # kiểm nhanh vùng đã đổi khi đang sửa; bộ đầy đủ ở trên chạy một lần trước bàn giao
python3 tools/check_phieu_doc.py --status         # trạng thái phiếu; --gate, --print: xem docs/quy-trinh/muc-luc-doc-theo-buoc.md
```

CI (`.github/workflows/kiem.yml`) chạy các lệnh trên, chỉ phần liên quan tới tệp đã đổi (`tools/ci_scope.sh`); PR nháp chỉ kiểm nhẹ, PR nộp duyệt chạy Linux và Tauri Windows, đợt gộp và `main` chạy đủ hai hệ điều hành, và báo lỗi nếu kiểu TS sinh ra chưa được commit.

## Nhánh, commit, PR

- Nhánh `lam/<mã-phiếu>-<mô-tả-ngắn>` từ `main` mới nhất. Không đẩy thẳng vào `main`.
- Commit tiếng Việt, dòng đầu nêu kết quả. Một PR một phiếu, theo `.github/pull_request_template.md`.
- Tài liệu mới trong `docs/` ghi ba dòng đầu theo `docs/AGENTS.md`.
