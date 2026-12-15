# P-T01 · PR tệp dùng chung: mã, tham số, lỗi, lệnh, khóa chữ và khoảng migration cho đợt 2

- **Làn** TL · **Bước** Đợt 2 · **Cỡ** M · **Hạng** TL · **Trạng thái** xong · **Nhận** Claude (claude-opus-5-5)
- **Cần có trước** —; **Mở khóa** P-A15, P-A16, P-A17, P-A18, P-A19, P-C11, P-C12, P-C13, P-C14, P-D03, P-D04 và các phiếu khung mô-đun (G5)

## Mục lục đọc

**7 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T01`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Ke-hoach-chia-lai-11-12.md` | Việc tiên quyết trước phiếu đợt 2 (quyết định 11/12 10:27, chủ dự án) | 49–74 | 702 |
| 2 | `docs/phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md` | 11.3. Quy tắc từ v0 | 220–228 | 75 |
| 3 | `docs/phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md` | 12.1. Danh mục mã bổ sung · danh_muc_ma.toml | 233–248 | 292 |
| 4 | `docs/phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md` | 12.2. Tham số mặc định · tham_so_mac_dinh.toml | 249–260 | 176 |
| 5 | `docs/phat-trien/sqlite/README.md` | toàn tệp | 1–48 | 758 |
| 6 | `docs/quy-trinh/phieu-viec.md` | Quyết định của TL | 125–133 | 133 |
| 7 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 542–585 | 440 |

Ngoài bảng: mở thêm các tệp đích để biết dạng một mục (`docs/phat-trien/sqlite/danh_muc_ma.toml`, `tham_so_mac_dinh.toml`, `docs/phat-trien/hop-dong/loi.toml`, `lenh_nen_v0.toml`, `app/src/lib/i18n/vi.json`); chỉ đọc đoạn quanh nơi thêm mục.

## Mục tiêu

Một PR duy nhất đặt sẵn mọi mã, số, tên mà các phiếu nháp của chuỗi sao lưu, tìm, xuất và khung mô-đun cần, để từ khi PR gộp không phiếu nào tự đặt thêm (quy tắc cứng "không tự đặt mã, số, tên" của `AGENTS.md`). Kiểm bằng `kiem_tra.py`, `kiem_hop_dong.py` và `cargo test` đạt; mỗi mục mới ghi được phiếu nào dùng nó.

## Cách làm

1. Lập **bảng nhu cầu** trước khi sửa tệp nào: mỗi dòng là một mã/số/tên/lệnh/khóa chữ, kèm **phiếu dùng** (A15–A19, C11–C14, D03–D04, khung M01, M03–M10) và **mục đặc tả** làm căn cứ. Đặt bảng ở mô tả PR; dòng nào không có phiếu dùng và không có mục đặc tả thì không thêm.
2. Thêm vào đúng tệp theo dạng mục có sẵn, mỗi tệp một commit:
   - `docs/phat-trien/sqlite/danh_muc_ma.toml`: mã loại, sự kiện, thiết lập (kind, event_kind, feature_key, khóa thiết lập, mã dự trữ nếu cần) của sao lưu, nhập, xuất, tìm, chiếu.
   - `docs/phat-trien/sqlite/tham_so_mac_dinh.toml`: số của sao lưu (tự sao lưu, giữ bản, dung lượng đỉnh), lô nhập xuất, hạn chờ của việc nền. Giá trị lấy từ đặc tả 17 §7 và 15; chưa có trong đặc tả thì `trang_thai = "thu"` kèm `nguon` ghi là đề xuất và dòng **Cần chốt**.
   - `docs/phat-trien/hop-dong/loi.toml`: mã lỗi `<nhóm>.<lỗi>` của sao lưu, nhập, xuất, tìm; `retry` và `hien` theo nhóm đã có.
   - `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: lệnh `<tiền tố>_<đối tượng>_<việc>`; mỗi lệnh có `loai`, `buoc`, một `Req` một `Res`.
   - `app/src/lib/i18n/vi.json`: khóa chữ giao diện cho các mã lỗi và trạng thái trên (chép từ canvas hoặc đặc tả; chưa có chữ thì không thêm khóa rỗng, ghi vào **Cần chốt**).
3. **Khoảng số migration** cho từng mô-đun: thêm bảng "Khoảng số migration" vào `docs/phat-trien/sqlite/README.md` (mỗi thư mục chủ một khoảng, đủ rộng cho đợt 2 và 3, không chồng nhau). Dùng số kế tiếp sau migration đã có của từng thư mục.
4. Chạy `cargo test` để sinh lại kiểu TS, commit kiểu sinh ra trong cùng PR.

## Phạm vi sửa

`docs/phat-trien/sqlite/` (hai tệp `.toml`, `README.md`), `docs/phat-trien/hop-dong/` (`loi.toml`, `lenh_nen_v0.toml`), mô tả PR.

Ngoại lệ có tên (Hạng TL vốn chỉ sửa `docs/`, `tools/`): `app/src/lib/i18n/vi.json` (chữ giao diện của phiếu không UI/UX do TL chép, `phieu-viec.md` mục Phiếu UI/UX) và `app/src/lib/types/gen/` (chỉ bản sinh lại bởi `cargo test`, không sửa tay). Ngoại lệ có tên thứ ba (quyết định TL 11/12 sau duyệt kỹ thuật): `crates/lilikan-core/src/common/error.rs`, chỉ phần bản sao `ERROR_CODES` của `loi.toml`, vì bộ thử `matches_loi_toml` buộc hai nơi khớp nhau; bản sao, danh mục và kiểu sinh ra đi cùng một PR. Không chạm migration `.sql`, phần còn lại của `crates/` hay `src-tauri/`. Tệp mã trong ba ngoại lệ này được duyệt ở mức của mã (L3), không ở L2 của Hạng TL (quyết định 15/12, `phieu-viec.md` Hạng phiếu).

## Hợp đồng

**Đổi** (đó là mục đích của phiếu), chỉ theo hướng **thêm**: không đổi tên, nghĩa hay giá trị của mục đã có. Bên dùng bị ảnh hưởng: bộ kiểm hợp đồng, kiểu TS sinh ra, mọi phiếu liệt kê ở **Mở khóa**.

## Dữ liệu

Không migration. Khoảng số migration chỉ là bảng quy ước; phiếu sau mới tạo tệp `.sql` trong khoảng của mình.

## Miền hỗ trợ

- Không thêm dòng MHT; các dòng MHT của N1, N3, N4 do P-T02, P-T03 viết.
- Ngoài miền: mã cho tính năng đợt 4 trở đi (N5 lịch, N10 neo, nhập định dạng ngoài).
- **Cần chốt:** nơi ghi khoảng số migration (bảng trong `README.md` như đề xuất hay một mục trong `so_chu_so_huu.toml`); G3 chọn và ghi lý do.

## Tiến độ

- [x] Bảng nhu cầu trong mô tả PR
- [x] Mã, tham số (hai tệp `.toml` của `sqlite/`)
- [x] Lỗi, lệnh, khóa chữ
- [x] Khoảng số migration
- [x] Sinh lại kiểu TS và chạy bộ kiểm
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Mỗi mục mới có ít nhất một phiếu dùng ghi ở mô tả PR; không có mục thừa
- [x] Không mục cũ nào đổi giá trị (`git diff` chỉ có dòng thêm trong bốn tệp `.toml`)
- [x] `python3 docs/phat-trien/sqlite/kiem_tra.py` và `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt
- [x] `cargo test` đạt và kiểu TS sinh ra đã commit
- [x] Mọi `tools/check_*.py` đạt; `check_phieu_doc.py --fix` không báo lỗi

## Không làm

Không viết phiếu A15…D04 (phiếu của chúng viết riêng); không đặt mã cho nhóm ngoài chuỗi sao lưu, tìm, xuất và khung mô-đun; không đổi mã đã có; không viết mã Rust hay Svelte.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 7/7 mục phiếu; thêm tệp đích, 17 §7.1, §7.3, §7.4, A06-Q3, 10 Trạng thái hiển thị, bản sao thiết kế A0, A1, F7, P10, `migration.rs`, `error-messages.test.js`.
- **Đã xong** Danh mục `[n1.package]`; hai tham số `goi.*`; ba mã lỗi; năm lệnh; sáu khóa chữ; bảng khoảng số migration và quy tắc thứ tự chạy ở README DDL.
- **Kiểm** `cargo fmt/clippy/test`, `kiem_tra.py` 1880, `kiem_hop_dong.py` 221, mọi `tools/check_*.py`, bộ thử sinh mã, `pnpm check/lint/format:check`, `error-messages.test.js` đạt. Bốn tệp `.toml` chỉ có dòng thêm.
- **Phạm vi** `common/error.rs` thêm ba dòng vào `ERROR_CODES` theo ngoại lệ thứ ba của phiếu (quyết định TL 11/12); `matches_loi_toml` đạt.
- **Đã duyệt** Đạt vòng 1, 0 Chặn, người duyệt độc lập (Codex).

**Quyết định 11/12 (TL, chủ dự án đồng ý)**

1. Khoảng số migration ở `sqlite/README.md`, kèm quy tắc hai thứ tự chạy cho kết quả như nhau.
2. A18 coi xung đột định danh (`conflict.identity`) là một dòng ở bước xem trước, giữ revision đã có khi cùng ID mà payload khác; không thêm mã lỗi riêng.
3. C14 "kho lần trước" đọc sổ đăng ký kho (MHT-05, `open_seq`), không thêm mã; cập nhật quyết định mặc định đang giao N6 cho C14 (TL, PR riêng).
4. A17 dựng SQLite ở vùng tạm, xác thực rồi mới đăng ký kho; điểm gọi lệnh chốt trước khi A17 đặt lệnh mới.
5. Chưa thêm số không có trong đặc tả (hạn chờ việc nền, giới hạn giải nén ZIP); A18 chốt giới hạn giải nén, A15 và D03 chốt ánh xạ thư mục codec theo manifest kèm ví dụ round-trip; chưa có lệnh hủy việc nền.
6. Ba câu lỗi và `backup.state.up_to_date` còn đối chiếu canvas gốc, không chặn phiếu này. Ánh xạ mã lỗi hệ tệp còn lại giao P-A21.
