# P-F27 · Dàn ý ở Timeline xếp lại được: dời cảnh dự kiến, đưa vào Quyển, đưa cảnh vào Arc

- **Tạo lúc** 2026-12-30 01:55 (UTC+07:00)
- **Ảnh hưởng đến** Timeline của Truyện, Timeline độc lập.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 1:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0115-timeline.md), MD-57, MD-61, MD-63, MD-64. Lõi và lệnh đã có đủ, chưa màn nào gọi.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F27`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 90–307 | 90–307 | 683 |
| 2 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 330–470 | 330–470 | 269 |
| 3 | `app/src/lib/features/timeline/SceneRow.svelte` | dòng 1–126 | 1–126 | 313 |
| 4 | `app/src/lib/features/timeline/SceneDialog.svelte` | dòng 1–117 | 1–117 | 342 |
| 5 | `app/src/lib/features/timeline/ArcDialog.svelte` | dòng 100–200 | 100–200 | 214 |
| 6 | `app/src/lib/features/timeline/ArcColumn.svelte` | dòng 1–120 | 1–120 | 346 |
| 7 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 131–141 | 131–141 | 331 |

## Mục tiêu

Chưa viết chữ nào, tác giả lập 30 cảnh, dời cảnh 30 lên thứ ba, đưa mười cảnh đầu vào Quyển 1 và gom chúng thành Arc «Lá thư cha để lại». Nay muốn chèn vào giữa phải xóa và gõ lại các cảnh phía sau, và Arc lập trước khi có Chương thì luôn trống.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | ⋯ của cảnh dự kiến | «Lên», «Xuống», «Chuyển tới…» (các Quyển, Chưa phân bổ), «Thuộc Arc…»; đầu nhóm thì «Lên» mờ |
| 3 | Dời rồi Hoàn tác ở thông báo; focus | về đúng chỗ cũ; focus đi theo cảnh |
| 4 | Thêm cảnh | hộp có ô «Đặt ở», mặc định nhóm vừa dùng |
| 5 | «Thuộc Arc…» | danh sách Arc đánh dấu được nhiều cái, có «Arc mới»; cảnh ở hai Arc |
| 6 | Cảnh đã viết | có «Thuộc Arc…», không có dời |
| 7 | Chọn Arc rải ở Chương 8, 40, 210 | cuộn tới thành viên đầu tiên; công tắc «Chỉ hiện Arc này» giữ thứ tự kể |
| 8 | Timeline độc lập | không có nhãn «Dự kiến», tiêu đề «Chưa phân bổ» hay câu mời bôi đoạn văn; danh sách Timeline đếm «mục», không gọi «sự kiện» |
| 9 | Hai cửa sổ cùng dời; mất phản hồi, gửi lại cùng `op_id`; kho chỉ đọc | `conflict.stale` thì đọc lại; không dời hai lần; mục mờ kèm lý do |
| 10 | Mười thao tác «Xuống» liền nhau, bấm nhanh | đúng thứ tự cuối, không nhảy chỗ |

## Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/features/scene-forms/Timelines.svelte` và chỗ đếm mục, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi: `tl_scene_move`, `tl_arc_member_add`, `tl_arc_member_remove`, `tl_arc_create` đã có.

## Hợp đồng

- Mỗi thao tác một `op_id`; ghi xong đọc lại đúng nhóm vừa đổi, giữ chỗ cuộn.
- [P-E59](P-E59-don-loi-y-tuong-va-timeline-that.md) cũng sửa hai thư mục này: bên gộp sau lấy `main`.
- A25 chưa vẽ các lối này: ghi Chỗ lệch bản sao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 500 cảnh dự kiến.
- **Ngoài miền:** kéo thả; dời cảnh đã viết; nhóm trong cột cạnh bản văn ([P-F14](P-F14-cot-cong-cu-va-cot-timeline.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 2, 5, 7, 8 đỏ trước khi sửa.
- [ ] **Người kiểm:** lập dàn ý mười cảnh trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đặt cảnh đã viết dưới Chương ([P-F26](P-F26-timeline-canh-nam-dung-chuong.md)).

## Bàn giao

Điền trước khi mở PR.
