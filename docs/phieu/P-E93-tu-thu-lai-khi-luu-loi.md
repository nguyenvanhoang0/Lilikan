# P-E93 · Lưu lỗi thoáng qua thì tự thử lại; chép được chữ khi chưa lưu được

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, tự lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md), MD-11 (mức đỏ, TL đã đọc mã xác nhận) và MD-14. **Làm sớm:** đang có thể mất chữ.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**7 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E93`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/autosave.ts` | dòng 125–286 | 125–286 | 708 |
| 2 | `app/src/app/DocPane.svelte` | dòng 194–224 | 194–224 | 103 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 985–1045 | 985–1045 | 190 |
| 4 | `app/src/app/StudioPage.svelte` | dòng 1200–1240 | 1200–1240 | 190 |
| 5 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 120–200 | 120–200 | 279 |
| 6 | `docs/phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md` | dòng 81–81 | 81–81 | 45 |
| 7 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 6–13 | 6–13 | 203 |

## Mục tiêu

Windows cập nhật làm ổ C đầy lúc 21:00, 21:05 lại có chỗ. Tác giả vẫn viết tới 22:30. Lúc 21:05 app tự lưu lại được, câu lỗi tự hết. Nay từ lượt lỗi thứ tư app **thôi tự lưu hẳn** tới khi tác giả bấm «Thử lại»: mất điện lúc 22:30 là mất một tiếng rưỡi chữ, trong khi thanh trạng thái ghi «vẫn được giữ lại».

## Bất biến

1. **Còn chữ chưa ghi thì còn một lượt thử được hẹn,** khi lỗi thuộc loại `retry = true`. Lỗi `retry = false` dừng như nay (B05-Q8 giữ nguyên lý do).
2. Mỗi lượt gửi lại giữ đúng `op_id` và nội dung của lượt lỗi; phần gõ thêm đi ở lượt sau. Không tạo hai revision cho một lượt.
3. Không gửi dồn: một lúc chỉ một lượt, thưa dần tới mức trần.
4. **Câu trên màn nói đúng điều app đang làm.**
5. Chữ chưa lưu luôn có lối mang đi mà không cần kho.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: `db.disk_full` 5 phút rồi hết, viết tiếp | tự lưu, câu lỗi hết, đủ chữ sau khi mở lại |
| 2 | `db.busy` liên tục 2 phút | thử ở 5, 15, 30 rồi mỗi 60 giây; không dày hơn |
| 3 | Lỗi `retry = false` | dừng, câu lỗi như nay, có «Thử lại» |
| 4 | Lượt thử lại thật ra đã ghi ở lần trước mà mất phản hồi | nhận kết quả cũ, một revision, mỗi dấu gửi một lần |
| 5 | Bấm «Thử lại» khi đang hẹn; đổi Chương; đóng cửa sổ | gửi ngay, hẹn cũ bỏ; qua cổng kết phiên như nay |
| 6 | Máy ngủ rồi dậy khi đang hẹn | thử lại một lượt, không dồn |
| 7 | Đang lỗi, bấm «Sao chép văn bản thuần» | chép đúng chữ đang trên màn, báo «Đã sao chép phần đang viết, gồm chữ chưa lưu» |
| 8 | Đang lỗi, bấm «Sao chép Markdown» | có câu báo vì sao chưa chép được, clipboard giữ nguyên |
| 9 | Đóng cửa sổ lần hai khi vẫn lỗi | hộp có thêm «Sao chép phần đang viết»; bấm xong hộp còn mở |

## Phạm vi sửa

`app/src/lib/workspace/autosave.ts` và bộ thử, `app/src/app/DocPane.svelte`, `StudioPage.svelte`, `app/src/lib/features/resume/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép) và tệp sinh; dòng B05-Q8 ở tài liệu 06/12. Không Rust.

## Hợp đồng

- Tham số `[luu] thu_lai_khi_loi = [5000, 15000, 30000, 60000]` ms, `thu`, nguồn «TL 29/12, P-E93»; phần tử cuối là mức trần. Bộ sinh tham số chưa nhận danh sách thì dùng hai số: bước đầu và mức trần, gấp đôi mỗi lần.
- Câu ở thanh: «Chưa lưu được từ 21:00. Lilikan đang thử lại.» Lỗi không tự hết được: giữ câu nay và nêu nguyên nhân.
- Dòng nguyên nhân ở đầu bài không cuộn mất khi còn lỗi.
- Cổng kết phiên, chuyển quyền sửa giữ nghĩa hiện tại: đang hẹn vẫn tính là **chưa lưu xong**.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06; Telex, VNI; Doc 20.000 tiếng.
- **Ngoài miền:** ghi chữ ra bộ đệm cứu khi kho không ghi được; mất điện trong lúc ổ vẫn đầy.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 7, 8, 9 đỏ trước khi sửa; dùng đồng hồ giả, không chờ thật.
- [ ] Bộ thử phiên viết, chuyển quyền, đóng cửa sổ sẵn có đạt; ca nào đòi «dừng sau 3 lần» với lỗi `retry = true` thì đổi theo Bất biến 1, kể tên ở Bàn giao.
- [ ] **Người kiểm:** làm đầy một ổ ảo trên Windows rồi giải phóng, xem chữ tự lưu lại.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp tự lưu lúc bình thường.

## Bàn giao

Điền trước khi mở PR.
