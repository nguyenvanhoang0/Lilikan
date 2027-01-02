# P-K54 · Lõi: bỏ đáp án, khôi phục Chương rồi Hoàn tác thì mọi thứ đúng như cũ; ý đưa vào hồ sơ nhớ mục đã nhận

- **Tạo lúc** 2027-01-02 15:35 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề, Lưu trữ, Ý tưởng, Wiki.
- **Bản sửa của** Không có. TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md). Mục 3, 4. Câu cho TL ở [#1878](https://github.com/nguyenvanhoang0/Lilikan/pull/1878) (P-E42) và [#2005](https://github.com/nguyenvanhoang0/Lilikan/pull/2005) (P-F77 hàng 6).

- **Làn** D · **Bước** Đợt 4 (lõi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K54`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 1–120 | 1–120 | 338 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 1–90 | 1–90 | 366 |
| 3 | `docs/phieu/P-E41-lenh-tauri-menh-de.md` | dòng 30–70 | 30–70 | 1.087 |

## Mục tiêu

Bỏ nhầm đáp án «Dì Tư» rồi bấm Hoàn tác: đáp án về đúng chỗ cũ, vẫn gắn hồ sơ, và mệnh đề đã đóng theo nó không báo «Cần mở lại».

Cất Chương 9 có bốn lượt và chọn ẩn lượt, khôi phục, rồi Hoàn tác lượt khôi phục: Chương về Lưu trữ và bốn lượt lại ẩn, như trước khi khôi phục.

## Bất biến

1. Hoàn tác một lượt trả đúng trạng thái ngay trước lượt đó: cùng mã, cùng thứ tự, cùng chỗ nối, cùng dấu ẩn.
2. Không trả lại được đúng như cũ thì từ chối và nói vì sao; không trả một phần.
3. Kho và gói từ bản trước mở được, thiếu dữ liệu để Hoàn tác thì như nay.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Bỏ đáp án là đáp án cuối của một mệnh đề đã đóng, rồi Hoàn tác | giữa lượt ghi | cùng mã, mọi phiên bản chữ, hồ sơ gắn, cờ đáp án cuối, thứ tự, giờ tạo; không «Cần mở lại» |
| 2 | Như ca 1, nhưng trước khi Hoàn tác tác giả đã thêm đáp án trùng chữ, hay hồ sơ đã bị cất | — | `conflict.state`, nêu lý do; hồ sơ ở Lưu trữ thì trả lại đáp án, chỗ gắn theo luật sẵn có |
| 3 | Cất **Chương** có bốn lượt, chọn ẩn; khôi phục; Hoàn tác lượt khôi phục | giữa lượt ghi | bốn lượt ẩn lại |
| 4 | Như ca 3 với **Quyển**; một Chương trong đó trước đây không ẩn lượt | — | từng Chương về đúng như cũ |
| 5 | Sau khi khôi phục, tác giả thêm một lượt mới ở Chương đó rồi mới Hoàn tác | — | lượt mới theo thiết lập của Truyện như nay; bốn lượt cũ ẩn |
| 6 | Sự kiện của lượt khôi phục không còn (đã dọn, kho từ bản trước) | — | như nay, không lỗi |
| 7 | Ý đưa vào mục «Ngoại hình» của hồ sơ | — | `wiki_idea_adoption_list` trả thêm mục đã nhận; mục đã bỏ thì `null` |
| 8 | Lượt đưa ý có từ trước phiếu này | — | `null`, màn mở đầu hồ sơ như nay; không suy đoán từ trường đã ghi |
| 9 | Sao lưu, phục hồi, nhập gói; gói cũ vắng trường ở ca 7 | — | còn đủ; gói cũ thì `null` |
| 10 | Gửi lại cùng `op_id`; kho chỉ đọc | — | một kết quả; `vault.read_only` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/`, `crates/lilikan-core/src/modules/m02_wiki/` (lượt đưa ý, gói), `crates/lilikan-core/src/foundation/n2_library/` (`narrative.rs`, `archive_commands.rs`) và bộ thử; `src-tauri/src/` (lệnh mới, điểm nối); `docs/phat-trien/hop-dong/lenh_nen_v0.toml`; **một** migration ở `docs/phat-trien/sqlite/workspace/m02_wiki/` (ca 7); các tệp này phiếu cho phép; tệp sinh. Không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Ca 1:** theo khuôn `prop_turn_restore` của [P-E41](P-E41-lenh-tauri-menh-de.md): `prop_answer_remove` trả trọn đáp án vừa bỏ, lệnh mới `prop_answer_restore` đặt lại nguyên hàng.
- **Ca 3, 4:** `NarrativeChange` mang thêm mã lượt đang được hoàn tác. Lúc khôi phục, M6 ghi danh sách lượt vừa hết ẩn vào `core_events` của lượt đó; lúc Hoàn tác đọc lại. N2 không biết gì về lượt của mệnh đề.
- **Ca 7:** `wiki_adoptions` thêm cột mục nhận, trống được.
- [P-K50](P-K50-go-luot-dua-y-vao-wiki.md) sửa cùng bảng `wiki_adoptions`, [P-C49](P-C49-tim-luot-gui-lai-va-dem-cau-lenh.md) sửa `archive_commands.rs`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-08.
- **Ngoài miền:** Hoàn tác qua lần mở app khác với dữ liệu đã dọn; màn mở đúng mục ([P-F77](P-F77-don-sau-dot-1500.md), [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) nối sau).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 so trọn trạng thái trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thêm, sửa đáp án ở màn ([P-F34](P-F34-menh-de-sua-sau-khi-tao.md)).

## Bàn giao

Điền trước khi mở PR.
