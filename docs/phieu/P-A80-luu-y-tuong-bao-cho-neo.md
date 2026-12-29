# P-A80 · Sửa ý tưởng thì neo trên nội dung ý được dò lại

- **Tạo lúc** 2026-12-29 00:45 (UTC+07:00)
- **Ảnh hưởng đến** đưa ý vào Wiki ([P-M94](P-M94-dua-y-tuong-vao-wiki.md)).
- **Bản sửa của** TL chốt 29/12 theo mô phỏng [#1044](https://github.com/nguyenvanhoang0/Lilikan/pull/1044). Tách từ mô phỏng [#1020](https://github.com/nguyenvanhoang0/Lilikan/pull/1020), [#1021](https://github.com/nguyenvanhoang0/Lilikan/pull/1021) (TL 29/12). 

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1044 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-M94](P-M94-dua-y-tuong-vao-wiki.md)

## Mục lục đọc

**9 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A80`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 28–55 | 28–55 | 87 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 203–275 | 203–275 | 334 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 180–202 | 180–202 | 70 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 28–118 | 28–118 | 310 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 206–226 | 206–226 | 68 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 436–442 | 436–442 | 10 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 473–552 | 473–552 | 239 |
| 8 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 145–184 | 145–184 | 94 |
| 9 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 404–503 | 404–503 | 362 |

## Mục tiêu

Một câu của ý «Lá thư trong mái chèo» có neo. Tác giả sửa ý, thêm chữ phía trước rồi lưu: phần sở hữu neo được báo và neo dời theo, giống như khi lưu một Chương. Hôm nay `edit_idea` lưu qua `body::save` với danh sách điểm nối rỗng nên neo đứng yên.

## Bất biến

1. **Cùng cơ chế với Chương.** Lưu nội dung ý chạy đúng `scan_saved_doc` với các điểm nối đã đăng ký, trong cùng giao dịch.
2. **M1 không biết phần nào sở hữu neo.** M1 chỉ chuyền danh sách `&[&dyn AnchorSaveHook]`; không import mô-đun khác.
3. **Điểm nối lỗi thì cả lượt sửa quay lui:** nội dung, tiêu đề, sự kiện, giờ sửa.
4. **Gửi lại hoặc nội dung không đổi** thì không dò lại.
5. **Không có đường nào gọi `body::save` mà bỏ sót danh sách.** Danh sách điểm nối là tham số bắt buộc, không có bản rút gọn mặc định rỗng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Neo ở câu hai, thêm chữ vào đầu ý | điểm nối nhận `Relinked`, vùng mới đúng câu cũ |
| 2 | Xóa câu có neo | nhận `NeedsRelink(Lost)` |
| 3 | Điểm nối trả lỗi | ý, tiêu đề, revision, sự kiện như trước |
| 4 | Gửi lại cùng `op_id` | không gọi điểm nối lần hai |
| 5 | Chỉ đổi tiêu đề | không gọi điểm nối |
| 6 | Hai chủ neo khác nhau trên cùng ý | mỗi điểm nối chỉ nhận neo của mình |
| 7 | Ý của Thư viện; ý của Truyện | ngữ cảnh gốc đúng, cả hai đều dò |
| 8 | Sửa bằng lệnh `idea_update` thật ở adapter | dùng đúng danh sách `AppState` đã đăng ký cho Soạn thảo |
| 9 | Thêm một dòng phía trên **và** sửa chữ khác trong đoạn có neo cùng lượt; tách đoạn có neo thành hai dòng | `NeedsRelink(Lost)`, dù câu còn nguyên |
| 10 | Chỉ thêm một dòng mới phía trên | không gọi điểm nối; neo giữ ID đoạn và offset |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (`body.rs`, hàm đọc danh sách điểm nối ở `mod.rs`); ngoài làn, phiếu cho phép: `crates/lilikan-core/src/modules/m01_idea/` (`ideas.rs`, `commands.rs`, bộ thử: chỉ thêm tham số ở chỗ gọi), `src-tauri/src/` (chỗ gọi `idea_update`; `tests/idea.rs` cho ca 8). Không migration, không đổi `Req`, `Res` của lệnh.

## Hợp đồng

- `body::save(…, hooks: &[&dyn AnchorSaveHook], now)`; `edit_idea`, `idea_update` nhận cùng danh sách. Tạo ý mới chưa có neo: `create_idea_body` truyền danh sách rỗng, ghi rõ lý do; `idea_create` không đổi chữ ký.
- Adapter lấy danh sách từ `Editor` đang giữ (`registered_anchor_hooks` mở cho adapter), không dựng danh sách thứ hai.
- Ca 8 đặt neo chủ `m04_tl` lên bản văn của ý trong kho thử, gọi `idea_update`, đọc thấy lần gắn thứ hai.
- Bộ thử dùng điểm nối giả với chủ có trong danh mục phần sở hữu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** tìm lại câu khi đoạn chứa nó mất ID (ý lưu bằng chữ thuần nên ID đoạn được đoán lại mỗi lượt); dò neo sau khi nhập gói ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md)); neo trên nội dung hồ sơ Wiki; giao diện.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Chuyền điểm nối từ adapter tới N3
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 6, 7, 8 đỏ trên mã cũ; ca 4, 5 là hồi quy, xanh sẵn.
- [x] Bộ thử ý tưởng sẵn có đạt; chỉ thêm tham số ở chỗ gọi, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1061 đã duyệt Đạt, PR ghép #1084 CI xanh cả tám job.

## Không làm

`WikiAnchorSave` ([P-M94](P-M94-dua-y-tuong-vao-wiki.md), [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md)); đổi cách so khớp ([P-A79](P-A79-neo-khi-chu-trich-lap.md)).

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm `m04_tl/parts/anchor_save.rs` (điểm nối thật nhận những ngữ cảnh nào, cho ca 8), `src-tauri/src/state.rs` (nơi đăng ký danh sách) và báo cáo mô phỏng #1044.
- **Đã xong:** sửa ý thì neo trên ý được dò trong cùng giao dịch, bằng đúng danh sách điểm nối của Soạn thảo. `body::save`, `edit_idea`, `idea_update` nhận danh sách bắt buộc; `Editor::registered_anchor_hooks` mở cho adapter; `create_idea_body` truyền rỗng vì Doc vừa tạo chưa thể có neo. Không đổi `Req`, `Res`, DDL hay danh mục.
- **Ca:** 1–7, 9, 10 ở `m01_idea/tests/anchor_save.rs`; 8 ở `src-tauri/src/tests/idea.rs`, qua lệnh `idea_update` thật.
- **Đỏ trên hành vi cũ:** 1, 2, 3, 6, 7, 8, 9. Ở lõi, tham số mới chưa có trên mã cũ nên chạy đỏ với chữ ký mới mà `body::save` vẫn truyền rỗng. Ca 4, 5, 10 là hồi quy, xanh sẵn.
- **Kiểm:** `cargo fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py` đạt. `cargo test`: adapter và bộ thử tích hợp đạt; lõi 2.733 đạt, 3 đỏ ở `n5_search/tests/rebuild_faults.rs` (`p_c13_round_*`) vì phiên chạy bằng `root` nên tệp chỉ đọc vẫn ghi được. Chạy lại ba ca đó bằng tài khoản thường thì đạt.
- **Còn mở:** CI. Chạm #1042, #484 và #938 ở vài tệp chung, bên gộp sau lấy `main`. Phiếu kế: [P-M94](P-M94-dua-y-tuong-vao-wiki.md).
- **Tiêu hao:** một phiên; không đo được hạn mức.

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 29/12):** PR #1061 đã gộp vào `main` qua PR ghép #1084.
