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

**Commit** (sau rebase lên `main` có #82). Vòng đầu: 64df1e6 nhận phiếu · 7fae3b4 bảng ca (đỏ) · 775a718 sửa `create`, `recover`, tách chốt mục khỏi `record` · 4f877f5, 0cee02b Bàn giao. Sau duyệt vòng 1 #80: 68d7e0c bảng ca kiểm điểm ngắt đã chạm, ca C1 (đỏ) · ac0a24a giữ phiên trước khi ghi thứ tự mở, `last_opened_utc_ms = null`.

**Đã làm.**

- Đường tạo và đường phục hồi cùng đi qua `Registry::settle_first` (`src-tauri/src/vault.rs`), xử lý mục `pending` đầu tiên theo ba lần ghi bền: (1) ghi `vault_id` vào `pending` nếu chưa có, (2) đổi tên `vaults.staging/<op_id>` thành `vaults/<vault_id>` nếu chưa đổi, (3) bỏ `pending` và công bố mục trong **cùng một** lần thay sổ. Không biết được `vault_id` (bản tạm chưa dựng đủ) thì bỏ mục, thư mục tạm thành rác và được dọn ở cuối `recover` (MHT-05 (a)). Bất biến 1, 2, 4.
- Chốt mục (cả khi tạo lẫn khi phục hồi) giữ `open_seq = 0`, `last_opened_utc_ms = null`, không gọi `record`. `create` trả mục đã chốt; `open_vault` mở nó qua `open_entry` như mọi kho đã có. `open_entry` giữ phiên rồi mới gọi `record` (tăng `open_seq`, ghi giờ mở). `most_recent` bỏ qua mục `open_seq = 0`. Bất biến 3.
- Giữ bước đổi tên (thiết kế MHT-05 (a)), không chọn phương án thư mục tên cố định: thay đổi nhỏ nhất giữ được bốn bất biến, không đổi bố cục vùng dữ liệu đã có.
- Điểm ngắt cho bộ thử (`CreateStep`, chỉ có trong bản thử, nổ một lần rồi tự xóa để bộ thử biết đã chạm): `Pending`, `Built` ở `create`; `VaultIdSaved`, `Renamed`, `Committed` ở `settle_first` (dùng chung cho đường tạo và đường phục hồi); `WorkspaceOpened` ở `open_entry`, sau khi mở bản làm việc và trước khi giữ phiên.

**Bộ thử** (`src-tauri/src/tests/recovery.rs`, thay ca C8 một lần ngắt cũ trong `tests.rs`):

| Ca | Bộ thử |
|---|---|
| Bảng ca `CASES`, 16 ca: 5 ca một lần ngắt (sau ghi `pending`, dựng xong, ghi `vault_id`, đổi tên, chốt mục) và 11 chuỗi ngắt hai lần đi được: ngắt sau ghi `pending` → phục hồi bỏ mục, lần hai ở 5 bước của lượt dựng lại; ngắt sau dựng xong → lần hai ở ghi `vault_id`, đổi tên, chốt mục của đường phục hồi; sau ghi `vault_id` → đổi tên, chốt mục; sau đổi tên → chốt mục. Mỗi lần ngắt phải chạm đúng điểm ngắt; trạng thái đĩa ngay sau đó được kiểm (`pending`, `vault_id` trong `pending` hoặc bản tạm, thư mục tạm, `vaults/`, mục sổ có `open_seq = 0`, giờ mở `null`). Gửi lại cùng `op_id` cho đúng một bản làm việc, mọi `vault_id` thấy qua các lượt là một, `pending` rỗng, không thư mục tạm, khởi động sau đó tự mở đúng kho | `resending_after_interrupted_creation_and_recovery_keeps_one_workspace` |
| Bảng đủ: 14 tổ hợp ngắt hai lần còn lại không đi được (lượt gửi lại không chạm điểm ngắt lần hai và mở được kho), vì phục hồi không lặp lại bước đã ghi bền và sau khi chốt mục thì lượt gửi lại mở mục đã có | `unlisted_second_interruptions_are_unreachable` |
| C11: mở A, ngắt khi tạo B sau đổi tên, dời thư mục B; khởi động `vault_folder = null` tự mở A, hộp chọn 0 lần, A có `open_seq` > 0, B có `open_seq = 0` và giờ mở `null` | `recovered_vault_does_not_become_the_recent_vault` |
| C1 (duyệt vòng 1 #80): như C11 nhưng ngắt sau khi đã mở bản làm việc B, trước khi giữ phiên | `interrupted_first_open_does_not_become_the_recent_vault` |
| Bất biến 3: kho duy nhất chỉ mới chốt lúc phục hồi, chưa mở lần nào, không được tự mở; hiện hộp chọn | `startup_shows_the_picker_when_the_only_vault_was_never_opened` |

Phạm vi đã thử: ngắt mô phỏng bằng điểm ngắt trong bản thử (lượt trả lỗi, không dọn gì, `AppState` mới cho lượt sau), không dừng cứng tiến trình thật. Chưa thử ngắt trong lúc `fs::rename` hay trong lúc thay `vaults.json` (thay sổ bằng tệp tạm rồi đổi tên, coi là nguyên tử theo mục Miền hỗ trợ).

Đỏ trước khi sửa:

- Vòng đầu, ở 7fae3b4 (`RUST_BACKTRACE=0 cargo test -q -p lilikan recovery`): 3 ca sai. Bảng ca sai ở `Built then Some(Renamed)` (hai `vault_id` cho kho A, ca C8 của người duyệt); C11 gọi hộp chọn 1 lần (cần 0); ca bất biến 3 tự mở kho chưa từng mở. Xanh ở 775a718.
- Sau duyệt vòng 1, ở 68d7e0c (cùng lệnh): 3 ca sai. C1 gọi hộp chọn 1 lần (cần 0); C11 và 5 ca của bảng có bước chốt mục sai vì giờ mở của kho chưa mở là `0` (cần `null`). Ca "không đi được" đạt. Xanh ở ac0a24a.
- Bảng phải đỏ khi tắt điểm ngắt lần hai: chạy tạm ở ac0a24a với lượt thứ hai không đặt điểm ngắt (không commit) → 11/11 chuỗi ngắt hai lần sai ("did not reach").

**Kiểm đã chạy** (Linux, cục bộ, ở ac0a24a): `cargo fmt --check` đạt; `cargo clippy --all-targets -- -D warnings` đạt; `cargo test` đạt (adapter 26 ca, lõi 312 ca); `kiem_tra.py` Đạt 1869 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `tools/check_boundaries.py` Đạt 158 · Lỗi 0; `tools/check_generated_ts.py` đạt; `tools/test_generated_ts.py`, `tools/test_bundled_sqlite.py` đạt; `app/`: `pnpm run check`, `lint`, `format:check` đạt. Kiểu TS sinh ra không đổi.

**CI.** Vòng đầu: 5/5 ở commit trước rebase. Sau duyệt vòng 1: 5/5 check đạt ở 58ab5f5 (Hợp đồng dữ liệu và giao tiếp; Lõi Rust ubuntu, windows; Giao diện ubuntu, windows), [run 47813613916](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47813613916).

**Sửa sau duyệt vòng 1 #80** (theo quyết định của chủ dự án trên #80):

| Mục | Trả lời |
|---|---|
| C1 · ghi `open_seq` trước khi giữ phiên (Chặn) | Đã sửa ở ac0a24a: `open_entry` giữ phiên rồi mới `record`. Bất biến: `open_seq` chỉ tăng sau khi phiên đã giữ; ngắt sau khi ghi thì coi như đã mở. Bộ thử `interrupted_first_open_does_not_become_the_recent_vault`, đỏ ở 68d7e0c. |
| C2 · gửi lại `{null, X}` sau khi ngắt trả kho A (hạ Nên sửa) | Không sửa: MHT-06 (làm rõ ở #82) đặt việc gửi lại `op_id` cũ sau khi tiến trình đã chết ngoài miền. Bất biến dữ liệu vẫn giữ: B được chốt, mỗi kho một bản làm việc. |
| Bảng ca không chạm điểm ngắt lần hai (nâng bắt buộc) | Đã sửa ở 68d7e0c: liệt kê 11 chuỗi đi được, kiểm điểm ngắt đã chạm và trạng thái đĩa sau mỗi lần ngắt; thêm ca chứng minh 14 tổ hợp còn lại không đi được; tắt điểm ngắt lần hai thì 11/11 ca đỏ. Bàn giao sửa lại vị trí các điểm ngắt. |
| Bất biến 2 lệch MHT-05 (a) | Đã sửa câu chữ ở #82; mã không đổi. |
| Giờ mở của kho chưa mở | `last_opened_utc_ms = null` ở ac0a24a. |
| Dùng chung thao tác thay mục (`retain` rồi `push`) | Không sửa ở đây, theo quyết định: đưa vào phiếu dọn TL. |

**Câu hỏi cho chủ dự án.**

1. *Kho chỉ mới chốt lúc phục hồi có được tự mở lúc khởi động không?* Đã chọn **không** (`most_recent` bỏ qua `open_seq = 0`), khởi động hiện hộp chọn. Chỉ ảnh hưởng ca lần tạo kho đầu tiên trên máy bị ngắt.
2. *Ngoài miền, giữ hành vi cũ:* mục `pending` đã có `vault_id` mà cả thư mục tạm lẫn bản làm việc đều không còn (chỉ xảy ra khi sửa tay vùng dữ liệu) thì bỏ mục, không chốt. Không thêm cơ chế.
3. `docs/phieu/README.md` còn ghi P-B05 `cho_duyet` dù #69 đã gộp; không sửa vì ngoài phiếu này.

**Phiếu kế.** Không phiếu nào chờ P-B11 (Mở khóa —). Phiếu dọn TL nhận thao tác thay mục dùng chung. Khi gộp, MHT-05 có thể bỏ câu "cho tới khi P-B11 gộp, tiến trình bị ngắt giữa lúc tạo kho lần đầu nằm ngoài miền của P-B05" (việc của làn TL).

**Hạn mức đã dùng.** Không đo được trong phiên.
