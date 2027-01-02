# P-K48 · Neo cảnh: cắt cuối cảnh này, đầu cảnh kia rồi dán, hoàn tác và nối đoạn trong một lượt lưu

- **Tạo lúc** 2027-01-02 08:39 (UTC+07:00)
- **Ảnh hưởng đến** Cảnh giữ chỗ trong bài.
- **Bản sửa của** Không có. Mục Nên sửa ở báo cáo duyệt [#1886](https://github.com/nguyenvanhoang0/Lilikan/pull/1886). TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md). Tách từ hàng 6 cũ của [P-C53](P-C53-don-sau-cac-dot-02-01.md). TL sửa 2/1 theo mô phỏng [#1975](https://github.com/nguyenvanhoang0/Lilikan/pull/1975), [#1978](https://github.com/nguyenvanhoang0/Lilikan/pull/1978).

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1978 đã duyệt 2/1 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md) đã gộp #1886); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K48`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-G63-canh-giu-cho-bon-ca-con-lai.md` | dòng 27–68 | 27–68 | 666 |
| 2 | `docs/phieu/P-G36-canh-giu-cho-theo-hai-dau.md` | dòng 25–80 | 25–80 | 1.062 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save/spans.rs` | dòng 952–1042 | 952–1042 | 383 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/flow.rs` | dòng 684–775 | 684–775 | 534 |

## Mục tiêu

Cắt câu cuối của cảnh hai cùng câu đầu của cảnh ba, dán thành đoạn mới, lưu; rồi hoàn tác và nối vào đoạn trên trong **một** lượt lưu. Nay cảnh hai giữ luôn chữ của cảnh ba mà không có việc nào báo.

## Bất biến

1. Một cảnh không bao giờ nhận chữ của cảnh khác mà không báo (Bất biến 1 của [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md)).
2. Các ca đã đạt của P-G36, P-G63 không đổi kết quả.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | hai cảnh giữ đúng chữ của mình; không chắc thì cảnh đó vào «Cần gắn lại» |
| 2 | Chuỗi ngẫu nhiên ở `spans/restored.rs` thêm bước cắt (kể cả vắt qua hai cảnh) rồi dán thành đoạn mới ở đầu, giữa, cuối Chương | — | hạt giống cố định 0 đến 1.999, chia nhóm; không cảnh đang có chỗ nào mang chữ của cảnh khác mà không báo; in hạt giống khi đỏ. Cảnh đang ở «Cần gắn lại» thì bỏ qua như nay (`!lost.contains(&owner)`): việc đã mở là đã báo. Hai dạng TL đã chốt giữ ở #1886 (gõ từ mới sát ranh giới; hoàn tác đoạn ngoài cảnh rồi nối vào cuối cảnh) là ngoại lệ có tên |
| 3 | `saves_with_500_scenes`: 500 cảnh, 20.000 tiếng, thêm lượt cắt, dán, hoàn tác, nối | — | so với ngay trước PR, cùng máy, cùng chế độ dựng, trung vị 7 lượt, ghi ở Bàn giao; ở CI mở rộng `many_scenes_share_one_search_of_the_old_text` (điểm ngắt `n3.anchor.search_old_text` vẫn đúng một lần), không đo giờ; thêm vòng đọc lịch sử mới thì thêm điểm ngắt và đếm nó |
| 4 | Gõ chữ mới ngay ranh giới hai cảnh liền nhau | — | như nay: thuộc cảnh trước (P-G36 ca 9) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/anchor/` và bộ thử; `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save/` (ca qua `ed_doc_save` thật). Không migration, không lệnh, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Hướng sửa (TL chốt 2/1):** chỉ khi chữ chèn lại ở ranh giới **chứa** phần đầu cảnh sau đã mất từ lần gắn trước (ví dụ cuối cảnh trước rồi tới đầu cảnh sau, «a3. b1») thì tách lại cho đúng hai cảnh, không chắc thì cảnh đó vào «Cần gắn lại». Không đổi luật ranh giới cho mọi chỗ chèn.
- Viết ca 1 đỏ trước. Sửa luật phải nêu luật mới ở Bàn giao, kèm ca nào của P-G36, P-G63 bảo vệ nó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05.
- **Ngoài miền:** cắt dán giữa hai Chương (như [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md)); đoán ý tác giả khi dán chữ từ ngoài app.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hộp Gắn lại ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

Điền trước khi mở PR.
