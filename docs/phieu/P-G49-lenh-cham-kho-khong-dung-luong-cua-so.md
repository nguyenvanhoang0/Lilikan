# P-G49 · Lệnh chạm kho không làm cửa sổ đứng: chạy ngoài luồng chính

- **Tạo lúc** 2026-12-31 05:00 (UTC+07:00)
- **Ảnh hưởng đến** vỏ Tauri, mọi màn gọi lệnh.
- **Bản sửa của** Không có. Nguồn: [kiểm định mã 31/12 3:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0348.md), mục 1. TL sửa 31/12 theo duyệt [#1546](https://github.com/nguyenvanhoang0/Lilikan/pull/1546). TL sửa 31/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0530.md). TL sửa 31/12 theo [kiểm định mã 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0548.md). TL sửa 1/1 theo mô phỏng [#1733](https://github.com/nguyenvanhoang0/Lilikan/pull/1733). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N3) · **Mô phỏng** #1733 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G49`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/editor.rs` | dòng 156–332 | 156–332 | 796 |
| 2 | `src-tauri/src/state.rs` | dòng 1–208 | 1–208 | 834 |
| 3 | `src-tauri/src/main.rs` | dòng 151–430 | 151–430 | 279 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 1–100 | 1–100 | 314 |
| 5 | `docs/quy-trinh/quy-uoc-ma.md` | dòng 1–101 | 1–101 | 1.640 |
| 6 | `app/src/lib/bridge/pending-op.ts` | dòng 1–44 | 1–44 | 294 |

## Mục tiêu

Kho 20 triệu từ đang sao lưu, tác giả vẫn viết. Lượt tự lưu phải chờ hai giây: chữ vẫn gõ được, cửa sổ kéo được, nút đóng bấm được. Nay phần lớn lệnh (1/1: 276 chỗ) khai `#[tauri::command]` thường, tức chạy trên luồng chính của cửa sổ, nên lượt lưu chờ bao lâu thì cả cửa sổ đứng bấy lâu.

## Bất biến

1. Lệnh đọc hay ghi kho không chạy trên luồng chính. Lệnh cần luồng chính (cửa sổ, hộp của hệ điều hành) có chú thích nói vì sao.
2. Hai lượt ghi mà giao diện gửi **nối tiếp, không chờ nhau** cho cùng một tài liệu cho kết quả như nay: không mất chữ, không đảo thứ tự, không thêm lượt báo «đã sửa tiếp» giả.
3. Đóng cửa sổ vẫn chờ lượt ghi dở và vẫn thoát trong hạn như bộ thử `b33`, `b34`, `b35` đòi.
4. Không lệnh nào đổi tên, `Req`, `Res` hay mã lỗi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Một lượt ghi nền giữ hàng ghi 2 giây, gọi `ed_doc_save` | luồng chính vẫn xử lý sự kiện cửa sổ trong lúc chờ (ca thử đo ở vỏ, không đo bằng mắt); lượt lưu xong khi tới lượt |
| 2 | Gọi `lib_chapter_list` 20.000 Chương, `idea_list` ở kho lớn trong lúc kéo cửa sổ | như ca 1; ghi số đo trước và sau |
| 2b | Số lệnh đang chờ hàng ghi bằng số nhân của máy | tìm kiếm và `vault_job_cancel` vẫn trả lời |
| 3 | `ed_doc_open` rồi `ed_doc_save` gửi liền; hai lượt `ed_doc_save` cùng tài liệu gửi liền | đúng thứ tự gửi, hoặc giao diện không bao giờ gửi vậy: nêu bằng chứng ở thân PR |
| 4 | Đổi Quyền sửa, đóng tab, đổi kho, phục hồi trong khi một lệnh đọc còn chạy | lệnh đọc trả kết quả cũ hoặc `vault.locked` như nay; không treo, không panic |
| 5 | Đóng cửa sổ khi lượt ghi đang chờ hàng | như bộ thử sẵn có |
| 6 | Lệnh mới khai `#[tauri::command]` thường, hoặc `command(async)` mà chạm kho trực tiếp, không có chú thích | bộ kiểm ở `tools/` đỏ, nêu tên lệnh |
| 7 | Hai lệnh cùng khóa phiên làm việc (`session.lock_grant()` và khóa khác) | không khóa chéo: kể thứ tự lấy khóa ở thân PR, có ca chạy 1.000 lượt xen kẽ |
| 8 | Lượt lưu quá hạn 15 giây, giao diện gửi lại cùng `op_id` khi lượt đầu còn chạy | hai lượt chạy chồng nhau mà vẫn một kết quả, và **một** dòng `save_recovered` cho một đợt (`outages.rs`; nay chỉ đúng vì luồng chính chạy lần lượt) |

## Phạm vi sửa

`src-tauri/src/` (khai báo lệnh, khóa trạng thái) và bộ thử; một bộ kiểm mới ở `tools/` cùng bộ thử của nó; một mục ở `docs/quy-trinh/quy-uoc-ma.md`. Phần này không sửa lõi, không sửa giao diện: gặp chỗ giao diện dựa vào thứ tự chạy thì ghi ở Bàn giao, báo TL.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): danh sách lệnh theo ba nhóm (đổi ngay, phải giữ thứ tự, ở lại luồng chính), và cách giữ thứ tự cho nhóm hai.
- **Hàm `async`, phần chạm kho đưa vào `spawn_blocking`** qua một hàm bọc chung, như ba lệnh ở `src-tauri/src/search/mod.rs`. Không dùng `#[tauri::command(async)]` trên hàm thường: cách đó chạy thẳng trên luồng của bộ chạy nền, mặc định chỉ có số luồng bằng số nhân của máy, nên vài lệnh cùng chờ hàng ghi là Tìm kiếm, Hủy và lượt lưu kế đều đứng. **Mọi** lệnh khai `command(async)` mà chạm kho chuyển theo (1/1 có 29 chỗ khai), trừ lệnh không chạm kho.
- Nhóm phải giữ thứ tự: tối thiểu các lệnh `ed_*` ghi. Hàng ghi của N1 xếp theo lúc tới, nên hai lệnh gửi liền có thể tới ngược.
- Chạm nhiều tệp ở `src-tauri/`: bên gộp sau lấy `main`; chỉ đổi dòng khai báo để dễ gộp.
- Lệnh chỉ cần phiên thì chuyển `Arc` của phiên vào `spawn_blocking`; lệnh quản lý kho, hộp chọn tệp cần `AppState` thì qua `AppHandle`. Hộp của hệ điều hành không được chặn luồng chính.
- Ca 8: `SaveOutages::observe` nhận thêm `op_id` để gộp hai lượt trùng thành một đợt. `save_outages.rs` gọi thẳng `ed_doc_save`: đổi cách gọi trong bộ thử, không đổi kỳ vọng.
- Phần 2 chỉ theo **mẫu** giao dịch ngắn của `run_job_with_progress`, không thay thẳng `run_job`: hàm đó đặt lại tiến độ nên mất chỗ chạy tiếp. `leftover_files` nhận thêm cờ hủy.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Linux và Windows.
- **Ngoài miền:** hạn chờ cho hàng ghi của N1; làm nhanh từng lệnh.

## Phần 2 · Xuất Markdown không giữ hàng ghi trong lúc đọc tệp ở thư mục đích

Xuất lại một Truyện dài vào USB chậm: tự lưu không phải chờ, nút Hủy dừng được. Nay `leftover_files` (`export/snapshot.rs`) và `preflight` (`export/mod.rs`) đọc, băm tệp ở thư mục đích **bên trong** giao dịch ghi; càng xuất nhiều lần càng lâu.

| # | Tình huống | Được |
|---|---|---|
| 9 | Thư mục đích đọc chậm (ca thử chèn độ trễ), trong lúc đó lưu một Chương | lượt lưu xong ngay, không chờ băm hết |
| 10 | Bấm Hủy khi đang tìm tệp thừa | dừng trong một giây; kho và thư mục như luật Hủy của P-G29 |
| 11 | Tệp ở đích bị đổi giữa lúc băm và lúc ghi kết quả | theo luật sẵn có: không đè tệp không phải của Lilikan |

- Đọc và băm ngoài giao dịch, chỉ mở giao dịch ngắn để ghi kết quả, như `run_job_with_progress` đang làm.
- Phạm vi thêm: `crates/lilikan-core/src/foundation/n1_vault/export/` và bộ thử. Bộ thử của P-G29 đạt, không đổi kỳ vọng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca, ca 1 trước hết
- [ ] Đổi khai báo, giữ thứ tự
- [ ] Bộ kiểm và quy ước
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Bộ thử `b33`, `b34`, `b35` và bộ thử lưu, Quyền sửa đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** trên Windows, viết và kéo cửa sổ trong lúc sao lưu một kho lớn.

## Không làm

Đổi hạn chờ 15 giây ở giao diện.

## Bàn giao

Điền trước khi mở PR.
