# P-K22 · Gộp hai hồ sơ: trường một bên có thì bổ sung, hai bên khác nhau thì tác giả chọn (lõi)

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1010-wiki-dung.md), HD-164. TL đã đọc `merge_profiles_with_hooks`: chỉ chuyển giá trị **trỏ tới** hồ sơ, `field_choices` luôn ghi `{}`; trường của chính hồ sơ bị gộp ở lại đó.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K09](P-K09-gop-ho-so-co-bai-viet.md) ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K22`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 100–250 | 100–250 | 443 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 268–360 | 268–360 | 399 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 401–426 | 401–426 | 40 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1–40 | 1–40 | 400 |

## Mục tiêu

Hồ sơ «Ông lái đò» ghi Tuổi 61, Nghề «Lái đò»; hồ sơ «Ông Sáu» ghi Tuổi 58, chưa có Nghề. Gộp vào «Ông Sáu»: Nghề được bổ sung, Tuổi thì tác giả chọn 58, 61 hay giữ cả hai. Nay gộp xong thì Nghề và 61 biến khỏi trang «Ông Sáu», tưởng như mất.

## Bất biến

1. Không trường nào mất: mỗi giá trị của hồ sơ bị gộp hoặc sang hồ sơ giữ lại, hoặc nằm trong nhật ký gộp để hoàn tác.
2. Hoàn tác trả đủ cả hai bên như trước lúc gộp; trường đã sửa sau khi gộp thì `conflict.state`, không đổi gì.
3. Hai bên khác nhau mà không có lựa chọn thì không gộp; lõi không tự chọn thay.
4. Giá trị có mốc thời gian giữ nguyên mốc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, chọn 61 | Nghề «Lái đò», Tuổi 61; hoàn tác trả hai hồ sơ như cũ |
| 2 | Hai bên giống hệt nhau (sau khi bỏ khoảng trắng đầu cuối) | giữ một, không hỏi |
| 3 | Trường nhận nhiều giá trị (bí danh, danh sách) | gộp lại, bỏ trùng |
| 4 | Khác nhau, chọn «cả hai» ở trường chỉ nhận một giá trị | `input.invalid`; xem trước nói rõ trường nào chỉ chọn được một |
| 5 | Thiếu lựa chọn cho một trường khác nhau | từ chối, nêu các trường còn thiếu |
| 6 | Trường có giá trị theo mốc (trạng thái theo mốc) | hai dãy nối theo thời gian; trùng mốc mà khác giá trị thì là khác nhau |
| 7 | Trường tự tạo cùng tên khác kiểu; mục và trường đang ẩn | thành hai trường, tên kèm «(từ Ông lái đò)»; trường ẩn vẫn chuyển |
| 8 | Trường trỏ tới hồ sơ thứ ba; trỏ tới chính hồ sơ kia | chuyển như nay; tự trỏ thì vào Cần đối chiếu |
| 9 | Gộp A vào B, B vào C, hoàn tác | theo thứ tự của [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md) |
| 10 | Gửi lại cùng `op_id`; nhật ký gộp cũ có `field_choices` rỗng | một lượt; hoàn tác lượt cũ vẫn chạy như nay |
| 11 | Sao lưu, phục hồi, nhập gói sau khi gộp | đủ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử. Cột `field_choices`, `dropped` của `wiki_merges` đã có: không migration, không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** dạng của `field_choices` và `dropped`, bảng trường nào nhận một hay nhiều giá trị, cách ghép với bài viết của P-K09.
- Hàm gộp nhận danh sách lựa chọn theo mã trường; thêm một hàm **chỉ đọc** trả trường bổ sung, trường khác nhau để [P-E30](P-E30-noi-gop-ho-so-wiki.md) hiện ở xem trước.
- Lõi dùng hàm đọc trường sẵn có, không tự đọc thẳng bảng.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06; hồ sơ 200 trường.
- **Ngoài miền:** gộp ba hồ sơ một lượt; điểm độ khớp.

## Tiến độ

- [ ] Kế hoạch
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-E30](P-E30-noi-gop-ho-so-wiki.md)).

## Bàn giao

Điền trước khi mở PR.
