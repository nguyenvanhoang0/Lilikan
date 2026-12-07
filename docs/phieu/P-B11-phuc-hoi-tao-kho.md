# P-B11 · Phục hồi tạo kho khi tiến trình bị ngắt

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B05](P-B05-dau-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Tiến trình bị ngắt ở bất kỳ bước nào khi adapter tạo bản làm việc cho một kho, kể cả bị ngắt lần nữa trong lúc phục hồi, thì lần gửi lại cùng `op_id` hoặc lần khởi động sau vẫn cho đúng một bản làm việc với cùng `vault_id`, và không làm sai thứ tự "mở gần nhất". Tách từ P-B05 ngày 07/12 sau duyệt vòng 5 PR #69 (C8, C11): các vòng vá lần lượt lộ thêm ca ngắt, nên phần phục hồi được thiết kế lại trọn vẹn ở phiếu riêng.

## Đọc

- [Miền hỗ trợ](../quy-trinh/mien-ho-tro.md) MHT-02, MHT-05 (sổ đăng ký kho, thiết kế (a)–(c)), MHT-06
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2, khối "Mở kho và vòng lưu ở adapter"
- Duyệt vòng 4 và 5 của PR #69 (ca C8, C11) và bình luận quyết định của chủ dự án trên #69
- Mã sổ đăng ký trong `src-tauri/src/vault.rs` sau khi P-B05 gộp (`create`, `recover`, `record`)

## Phạm vi sửa

`src-tauri/src/vault.rs`, `src-tauri/src/tests.rs` (hoặc tệp thử riêng trong `src-tauri/src/`). Không đổi lõi, không đổi kiểu IPC.

## Bất biến (bắt buộc)

1. **Ghi trước, đổi tên sau.** Không lần đổi tên hay dời thư mục bản làm việc nào xảy ra khi mục `pending` chưa ghi bền `vault_id` của đích, ở cả đường tạo lẫn đường phục hồi. Đường phục hồi đọc được `vault_id` từ thư mục tạm thì ghi `vault_id` vào `pending` (thay sổ nguyên tử) trước khi đổi tên.
2. **Xóa `pending` sau cùng.** Với bản đã dựng đủ, `pending` chỉ bị xóa trong cùng lần thay sổ chốt mục đã công bố; bản tạm dựng chưa đủ thì được bỏ `pending` và dọn thư mục tạm (MHT-05 (a); sửa 07/12 sau duyệt vòng 1 #80); mọi trạng thái đĩa giữa hai lần thay sổ đều tiếp tục được từ `pending`.
3. **Phục hồi không phải là mở.** Chốt mục khi phục hồi không tăng `open_seq` và không đổi mục "mở gần nhất". Chỉ lượt mở đã giữ phiên thành công mới tăng `open_seq`, và ghi sau bước giữ phiên; bị ngắt sau khi ghi thì coi như kho đã mở. Không đòi việc ghi sổ và việc trả `opened` cho giao diện xảy ra nguyên tử (làm rõ 07/12 sau duyệt vòng 1 #80). Kho chưa từng mở có `last_opened_utc_ms = null`.
4. **Một kho, một bản làm việc.** Sau mọi chuỗi ngắt trong bảng ca, mỗi thư mục kho có đúng một bản làm việc trong `vaults/`; không còn thư mục tạm mồ côi sau lần lấy khóa sổ kế tiếp.

Được phép bỏ hẳn bước đổi tên (thư mục bản làm việc đặt tên cố định ngay từ đầu, ghi sổ là bước công bố duy nhất) nếu giữ được bốn bất biến; khi đó ghi lựa chọn và lý do vào Bàn giao.

## Miền hỗ trợ

- Trong miền: ngắt tiến trình (dừng cứng) ở mọi biên ghi tệp của adapter khi tạo hoặc phục hồi, một hoặc hai lần liên tiếp; gửi lại cùng `op_id` (MHT-06); thư mục kho bị dời khi ứng dụng đã dừng (MHT-05).
- Ngoài miền: đĩa đầy, mất điện làm hỏng tệp sổ (sổ thay nguyên tử là đủ), sửa tay `vaults.json` hay thư mục trong vùng dữ liệu.

## Tiến độ

- [x] Viết bảng ca trước, đỏ với mã hiện có ở C8 (ngắt hai lần) và C11
- [x] Sửa `create`, `recover` theo bất biến 1–2
- [x] Tách chốt mục phục hồi khỏi `record` theo bất biến 3

## Nghiệm thu

- [x] Bảng ca: điểm ngắt {sau ghi `pending`, sau dựng xong, sau ghi `vault_id`, sau đổi tên, sau chốt mục} × {một lần ngắt, ngắt lần hai trong lúc phục hồi ở từng điểm tương ứng} → gửi lại cùng `op_id` cho đúng một bản làm việc, cùng `vault_id`, không thư mục tạm
- [x] C11: mở A, ngắt khi đang tạo B sau đổi tên, dời thư mục B; khởi động với `vault_folder = null` tự mở A, không gọi hộp chọn, `open_seq` của A vẫn lớn nhất
- [x] Ca C1–C10 của P-B05 vẫn đạt
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt; CI 5/5

## Không làm

Không đổi vòng lưu, không đổi giao diện, không thêm mã lỗi hay tham số.

## Bàn giao

**Commit.** 458e45d nhận phiếu · f3072a6 bảng ca (đỏ) và điểm ngắt cho bộ thử · c73281f sửa `create`, `recover`, tách chốt mục khỏi `record`.

**Đã làm.**

- Đường tạo và đường phục hồi dùng chung một hàm `Registry::settle_first` (`src-tauri/src/vault.rs`), xử lý mục `pending` đầu tiên theo ba lần ghi bền: (1) ghi `vault_id` vào `pending` nếu chưa có, (2) đổi tên `vaults.staging/<op_id>` thành `vaults/<vault_id>` nếu chưa đổi, (3) bỏ `pending` và công bố mục trong **cùng một** lần thay sổ. Không biết được `vault_id` (bản tạm chưa dựng đủ) thì bỏ mục, thư mục tạm thành rác và được dọn ở cuối `recover`. Bất biến 1, 2, 4.
- Chốt mục (cả khi tạo lẫn khi phục hồi) giữ `open_seq = 0`, `last_opened_utc_ms = 0`, không gọi `record`. `create` trả mục đã chốt; `open_vault` mở nó qua `open_entry` như mọi kho đã có, nên chỉ lượt mở trả `opened` gọi `record` và tăng `open_seq`. `most_recent` bỏ qua mục `open_seq = 0`. Bất biến 3.
- Giữ bước đổi tên (thiết kế MHT-05 (a)), không chọn phương án thư mục tên cố định: thay đổi nhỏ nhất giữ được bốn bất biến, không đổi bố cục vùng dữ liệu đã có.
- Điểm ngắt cho bộ thử (`CreateStep`): thêm `VaultIdSaved`, `Committed`; năm điểm nằm trong `settle_first` nên ngắt được ở cả đường tạo và đường phục hồi.

**Bộ thử** (`src-tauri/src/tests/recovery.rs`, thay ca C8 một lần ngắt cũ trong `tests.rs`):

| Ca | Bộ thử |
|---|---|
| Bảng ca 5 điểm ngắt × {không ngắt lần hai, ngắt lần hai ở từng điểm trong 5 điểm} = 30 ca: gửi lại cùng `op_id` cho đúng một bản làm việc, mọi `vault_id` thấy trên đĩa qua các lượt là một, `pending` rỗng, không thư mục tạm, khởi động sau đó tự mở đúng kho | `resending_after_interrupted_creation_and_recovery_keeps_one_workspace` |
| C11: mở A, ngắt khi tạo B sau đổi tên, dời thư mục B; khởi động `vault_folder = null` tự mở A, hộp chọn 0 lần, `open_seq` của A lớn hơn của B | `recovered_vault_does_not_become_the_recent_vault` |
| Bất biến 3: kho duy nhất chỉ mới chốt lúc phục hồi, chưa mở lần nào, không được tự mở; hiện hộp chọn | `startup_shows_the_picker_when_the_only_vault_was_never_opened` |

Đỏ trước khi sửa, ở f3072a6: `RUST_BACKTRACE=0 cargo test -q -p lilikan recovery` → 3 ca sai. Bảng ca sai ở `Built then Some(Renamed)` (đúng ca C8 của người duyệt: hai `vault_id` khác nhau cho kho A); C11 gọi hộp chọn 1 lần (cần 0); ca bất biến 3 gọi hộp chọn 0 lần (cần 1, mã cũ tự mở kho chưa từng mở). Xanh ở c73281f.

**Kiểm đã chạy** (Linux, cục bộ, ở c73281f): `cargo fmt --check` đạt; `cargo clippy --all-targets -- -D warnings` đạt; `cargo test` đạt (adapter 24 ca, lõi 312 ca); `kiem_tra.py` Đạt 1869 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `tools/check_boundaries.py` Đạt 158 · Lỗi 0; `tools/check_generated_ts.py` đạt; `tools/test_generated_ts.py`, `tools/test_bundled_sqlite.py` đạt; `app/`: `pnpm run check`, `lint`, `format:check` đạt. Kiểu TS sinh ra không đổi.

**CI.** PR #80, commit f70c6d4: 5/5 check đạt (Hợp đồng dữ liệu và giao tiếp; Lõi Rust ubuntu, windows; Giao diện ubuntu, windows), [run 47802193341](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47802193341).

**Câu hỏi cho chủ dự án.**

1. *Kho chỉ mới chốt lúc phục hồi có được tự mở lúc khởi động không?* Hợp đồng §2 nói "mở kho mở thành công gần nhất"; kho chưa mở thành công lần nào thì đã chọn **không** tự mở (`most_recent` bỏ qua `open_seq = 0`), khởi động hiện hộp chọn. Chỉ ảnh hưởng ca lần tạo kho đầu tiên trên máy bị ngắt; ca có kho khác đã mở (C11) không phụ thuộc lựa chọn này.
2. *`last_opened_utc_ms` của kho chưa mở lần nào.* Đặt 0 (không đổi kiểu của sổ). Hiện không nơi nào hiển thị giá trị này; nếu P-B10 hiển thị giờ mở gần nhất thì cần coi 0 là "chưa mở" hoặc đổi sang `Option`.
3. *Ngoài miền, giữ hành vi cũ:* mục `pending` đã có `vault_id` mà cả thư mục tạm lẫn bản làm việc đều không còn (chỉ xảy ra khi sửa tay vùng dữ liệu) thì bỏ mục, không chốt. Không thêm cơ chế.
4. Ở bảng ca, khi lượt gửi lại thứ hai không đi qua điểm ngắt lần hai trong lúc phục hồi (ví dụ lần đầu ngắt sau ghi `pending`, phục hồi bỏ mục rồi dựng lại), lần ngắt thứ hai rơi vào đường tạo của chính lượt đó. Đã coi đây cũng là "ngắt lần hai" trong miền và giữ trong bảng.
5. `docs/phieu/README.md` còn ghi P-B05 `cho_duyet` dù #69 đã gộp; không sửa vì ngoài phiếu này.

**Phiếu kế.** Không phiếu nào chờ P-B11 (Mở khóa —). Khi gộp, MHT-05 có thể bỏ câu "cho tới khi P-B11 gộp, tiến trình bị ngắt giữa lúc tạo kho lần đầu nằm ngoài miền của P-B05" (việc của làn TL).

**Hạn mức đã dùng.** Không đo được trong phiên.
