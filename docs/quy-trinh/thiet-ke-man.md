# Lilikan · Quy chuẩn phiếu thiết kế màn (F5 lô 0–4)

- **Tạo lúc** 2026-12-16 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md) (vị trí thành phần dùng chung và đặc tả theo màn); phiếu thiết kế trên canvas [P-T08](../phieu/P-T08-thiet-ke-chot-muc-mac-dinh-a0.md) đến [P-T21](../phieu/P-T21-thiet-ke-chinh-hop-sau-moi-lo.md) (mọi phiếu này trỏ về đây thay vì chép lại); bảng [F5 Nhóm việc](../thiet-ke/van-ban/F5-Nhom-viec.md) (mỗi nhóm N… một phiếu); [phieu-viec.md](phieu-viec.md) mục «Phiếu UI/UX» (phiếu dựng làn B viết sau khi bảng chốt).
- **Bản sửa của** Không có.

Áp dụng cho phiếu Làn TL, dấu UI/UX (thiết kế trên canvas). **Tài khoản nào cũng nhận và vẽ mẫu** (quyết định 16/12); **Claude 1** (tài khoản mở được canvas gốc «Lilikan · Thiết kế UI/UX») tổng hợp các mẫu, chốt bản chuẩn và chịu trách nhiệm chỉnh hợp các bảng với nhau ([P-T21](../phieu/P-T21-thiet-ke-chinh-hop-sau-moi-lo.md)). Bắt đầu phiên: `--gate bat-dau <mã>` rồi đọc mục lục bước `thiet-ke` (không đọc bước `bat-dau`). TL chép bảng về `docs/thiet-ke/`, cập nhật F5 và viết phiếu dựng (làn B) cùng phiếu nối dây. Đầu ra của phiếu thiết kế phải đủ để một AI khác dựng màn mà không mở canvas: mọi thứ cần biết nằm trong mục **Đặc tả màn** (§8).

## 1. Đọc khi cần, không đọc trước

Phiếu chỉ bắt đọc hai thứ: các mục quy tắc trong tệp này và đoạn F5 của nhóm. Mọi thứ khác tra ở [tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md) đúng lúc dùng: cần nút thì đọc dòng của nút, cần hộp chọn hồ sơ thì đọc dòng của cửa sổ lớn, cần biết màn làm gì thì đọc dòng của trang đó ở 16 và 09. Mỗi phiếu có mục **Tra khi cần** liệt kê sẵn các dòng của nhóm; bảng lớn có mục lục theo dòng ở §C của tra cứu. Ghi vào Bàn giao những đoạn đã tra (tệp, dòng).

## 2. Tái dùng trước, vẽ mới sau

Trước khi vẽ một điều khiển, tra [tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md) §A: dùng thành phần đã dựng trong app (cột «App»), không có thì dùng mẫu đã chốt trên canvas (cột «Bảng · dòng»).

**Phải báo** mọi thiết kế nằm ngoài danh sách dùng chung (§A của tra cứu) mà dùng lại được ở chỗ khác, hoặc có thể đang được phiếu khác vẽ song song (ví dụ: thanh lọc, hộp nhiều bước kiểu mới, thẻ tiến độ, trục kéo được, ô chọn ngày theo lịch hư cấu). Cách báo:

1. **Trước khi vẽ**: tra [tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md) §D trên `main` **và** các PR đang mở có sửa tệp đó (`gh pr list --search "tra-cuu-thiet-ke"`). Đăng ký hàng «đang vẽ» (tên, phiếu, bảng canvas, chỗ sẽ dùng) bằng **một PR nhỏ riêng chỉ sửa §D**, gộp ngay (PR chỉ tài liệu, TL gộp không chờ CI), để phiếu khác thấy trên `main`; không để hàng đăng ký nằm trên nhánh của phiếu. **Được vẽ song song** (quyết định chủ dự án 16/12): phiếu khác đã đăng ký cùng thứ thì vẫn vẽ mẫu của mình, ghi hàng mới cùng tên kèm «mẫu 2», «mẫu 3» và điểm khác. Càng nhiều mẫu, người tổng hợp (Claude 1, [P-T21](../phieu/P-T21-thiet-ke-chinh-hop-sau-moi-lo.md)) càng có nhiều lựa chọn.
2. **Khi xong**: đổi hàng sang «đã vẽ», ghi bảng và mục chứa mẫu; ghi vào Bàn giao mục **Thành phần mới**.
3. **Tổng hợp**: khi có từ hai mẫu, lượt chỉnh hợp (P-T21) so các mẫu, chọn hoặc ghép một bản chuẩn, đổi hàng đó sang «đã chốt» và các mẫu còn lại sang «tham khảo»; màn nào đang dùng mẫu khác thì sửa theo bản chuẩn. Chủ dự án duyệt lựa chọn.
4. TL chuyển hàng đã chốt sang §A khi phiếu dựng thành phần đó gộp vào app.

Cần biến thể mới thì ghi vào mục **Thành phần mới** của Đặc tả màn: tên, khác mẫu gần nhất ở đâu, mọi chỗ sẽ dùng. Một thành phần mới chỉ dùng ở một chỗ là dấu hiệu nên dùng lại mẫu cũ.

### 2.1. Đã có thiết kế thì chỉ thiết kế luồng (quyết định chủ dự án 16/12)

Nhiều việc ở F5 đã có thiết kế nhưng **chưa đưa vào A0** (nhãn Bảng riêng, Toast, Sửa đường, Một phần), hoặc đã được một thiết kế đa năng đảm nhiệm. Những việc này **không vẽ lại màn**; chỉ thiết kế **luồng**: từ A0 vào bằng cách nào, hiện ở đâu, xong thì về đâu. Mỗi việc trong phiếu mang một nhãn:

- **[Luồng]** đã có thiết kế. Đầu ra là một hàng trong mục **«Luồng ghép vào A0»** của bảng (khuôn A, §8.5): `Việc | Thiết kế đã có (bảng · mục · dòng) | Lối vào từ A0 (chỗ bấm, menu ⋯, chuột phải, phím, Bảng lệnh) | Hiện ở đâu (trang, tab, khung Chính / Phụ / Tài liệu, dạng cửa sổ A11) | Số thao tác | Lối ra, focus trả về | Chỗ lệch với thiết kế đã có`. Chỉ vẽ **lát cắt** cho phần A0 phải thêm (một nút, một mục menu, một dòng trong cột công cụ), không vẽ lại hộp hay trang đã có. Thấy thiết kế đã có sai hay thiếu so với tài liệu thì ghi «Chỗ lệch» và Cần chốt, không tự vẽ bản mới.
- **[Sửa nhỏ]** sửa trên bảng đã có (rút chữ, gom nút, thêm một dòng) bằng sửa nhỏ theo neo; ghi số đo trước → sau.
- **[Vẽ mới]** chưa có thiết kế và không thiết kế đa năng nào đảm nhiệm. Chỉ nhãn này mới vẽ màn đầy đủ (vẫn trên khuôn và thành phần có sẵn nếu được).
- **[Đặc tả]** quy tắc hay hành vi không cần màn mới (ví dụ ẩn lối vào khi mô-đun tắt, hoàn tác bao xa): viết trong mục Nguyên tắc hoặc tài liệu đặc tả, kèm lát cắt nếu cần.

**Thiết kế đa năng đã có, không vẽ lại cho từng loại** (dòng ở [tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md)):

| Thiết kế đa năng | Đảm nhiệm | Ở đâu |
|---|---|---|
| Khung **Phụ** và **Tài liệu** của Soạn thảo | Mở bản thảo khác, phiên bản cũ, bản dịch (Phụ); Wiki, Timeline, Ý tưởng, ghi chú, tư liệu, kết quả tìm (Tài liệu); tab đối chiếu như «VI v1 + EN v1 + Wiki thuật ngữ» | `vb/L3-Quy-tac-bo-cuc.md` 45–94; `vb/L2-Studio-nhieu-tab.md` |
| Cột công cụ (ray) | Mọi công cụ theo mô-đun cạnh bản văn | `vb/T3-Cot-cong-cu.md`, `vb/T4-Quy-tac-cot-cong-cu.md` |
| Hộp Dời, Sao chép, Liên kết trích dẫn | Dời, chuyển, sao chép Chương, bản thảo, cảnh sang chỗ khác | `vb/Trang-thai.md` 41–52 |
| Form A3 (F01–F26; F27 bảng chọn biểu tượng ở A4) | Tạo, sửa mọi đối tượng: Truyện, Quyển, Chương, nháp, ghi ý nhanh, hồ sơ Wiki, Timeline, Cảnh, Arc, bản dịch, ghi chú, phiên bản, gắn thẻ, mục tiêu viết, ảnh và bìa; Xóa và hoàn tác (F24) | `vb/A3-Form-thiet-ke-lai.md` (tra cứu §A5) |
| Dạng cửa sổ A11 | Menu, popover có ô lọc, cửa sổ vừa, cửa sổ lớn, Bảng lệnh, hộp xác nhận, xem trước tác động, khung trượt | `vb/A11-Cac-dang-cua-so.md` 78–99 |
| Bộ chọn A12 | Mọi chọn một, chọn nhiều, bộ lọc | `vb/A12-Mau-bo-chon.md` |
| Hộp nhiều bước, thẻ việc nền, bảng lỗi B4 | Nhập, xuất, phục hồi, mọi việc chạy lâu | `vb/B4-Cai-dat.md` 88–125, 231–275 |
| Khuôn danh sách có lọc của Thư viện | Trang danh sách: Lưu trữ, Cần xử lý, Ý tưởng, Tiến độ | `vb/B1-Thu-vien.md` |
| Dòng thiết lập của Cài đặt | Mọi thiết lập mới | `vb/A1-1-Nen-tang-chung.md` 82–124; `vb/P10b-Danh-muc-cai-dat.md` |

Ví dụ: «Đối chiếu bản dịch» là mở bản dịch ở khung Phụ cạnh bản gốc (L3 §4, §6) cộng cách cập nhật ở A13 §4: chỉ thiết kế luồng và phần thật sự mới (đối chiếu theo cảnh), không vẽ trang riêng. «Ý tưởng cạnh bản văn» là Ý tưởng mở ở khung Tài liệu hay cột công cụ: chỉ luồng.

## 3. Chỉ số đích của mỗi màn

Đo như F4 (khung 1440 × 900, mỗi trạng thái mở là một màn, chỉ đếm phần trong khung nhìn) và đếm thao tác như F2 (từ thanh điều hướng, mỗi lần bấm hoặc một phím tắt là 1).

| Chỉ số | Đích | Ngoại lệ |
|---|---|---|
| Thao tác tới việc thường dùng | ≤ 3 | Việc hiếm được 4, khi có thêm đường qua Bảng lệnh hoặc phím |
| Lối vào cụt (nút bấm ra toast «bước sau», trang giữ chỗ) | 0 | Việc thuộc N13 «Để sau»: ẩn nút, không để nút cụt |
| Mật độ | Thoáng: ≤ 40 điều khiển và ≤ 1.200 ký tự | Dày (41–70 hoặc 1.201–2.000) phải ghi lý do; không có màn Ngợp |
| Đích bấm | ≥ 24 px | Đích nằm trong dòng chữ |
| Cỡ chữ giao diện trên một màn | ≤ 4 | Vùng viết (chữ bản văn) không tính |
| Nút lặp theo từng dòng | Hiện khi rê chuột hoặc focus dòng | Nút chính duy nhất của dòng |
| Bề rộng 1100 px | Không vỡ, cửa sổ lớn chiếm khung nội dung (A11 §4) | — |

Mỗi màn có đổi ghi số **trước → sau** (điều khiển, ký tự, thao tác) như bảng N7 ở F5.

## 4. Luồng vào và ra

Mỗi màn ghi đủ:

- **Lối vào**: thanh điều hướng, menu ⋯ của hàng hay trang, chuột phải, Bảng lệnh (Ctrl+Shift+P), phím tắt, liên kết từ màn khác, việc trong Cần xử lý. Ghi số thao tác của từng lối.
- **Lối ra**: Esc, Quay lại, sau khi xong đi đâu, focus trả về đâu.
- **Cập nhật F1** (sơ đồ điều hướng) và **F2** (hàng chức năng, cột đường vào và số thao tác) cho mọi chức năng có lối mới.

## 5. Bảng tương tác (bắt buộc mỗi màn)

Một hàng cho mỗi phần tử bấm được hoặc nhận phím; ô không áp dụng ghi «—».

| Phần tử | Chuột: bấm · nhấp đôi · chuột phải · kéo | Rê chuột, focus | Bàn phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| ví dụ: hàng Chương ở mục lục | bấm mở · nhấp đôi đổi tên tại chỗ · chuột phải menu ⋯ · kéo đổi thứ tự | hiện ⧉ và ⋯ | ↑↓ chọn, Enter mở, F2 đổi tên, Shift+F10 menu | đổi thứ tự: hàng đứng ở chỗ mới, không toast | Ctrl+Z |

Quy tắc điền:

- **Rê chuột**: chỉ để lộ thao tác phụ hoặc chú thích. Thứ gì hiện khi rê cũng hiện khi focus bàn phím. Không đặt thao tác duy nhất chỉ ở trạng thái rê.
- **Chuột phải**: mở đúng các mục của menu ⋯ cùng chỗ, cùng thứ tự.
- **Kéo**: luôn có đường không kéo (lệnh trong menu ⋯ hoặc phím) và ghi đường đó trong cùng hàng.
- **Nhấp đôi**: chỉ đổi tên tại chỗ hoặc mở; ghi rõ là việc nào.
- **Phím tắt**: tra bảng phím đã dùng ở [tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md) §A6 (gom từ L3 §10, T4 §4, P10b §3, He-thiet-ke, A11, A0 và A1.2 #11, #17, #83). Quy tắc với bộ gõ lấy theo P10b §3: không gán Esc, Enter, mũi tên khi bộ gõ đang ghép chữ, tránh Ctrl+Alt (trùng AltGr), phím đổi bộ gõ (Ctrl+Space, Alt+Shift) và phím truy cập menu (Alt + chữ). Câu «Ưu tiên phím mà bộ gõ đang xử lý» ở He-thiet-ke nghĩa là **nhường** các phím đó cho bộ gõ. Phím mới ghi vào bảng **Phím mới** của Đặc tả màn và hiện trong chú thích nút, mục menu.
- **Phản hồi**, chọn theo bậc:
  1. *Tại chỗ*: lỗi nhập ngay dưới trường; việc nền hiện tiến độ trong khối của nó.
  2. *Toast*: chỉ báo việc đã xong mà hoàn tác được, kèm nút Hoàn tác. Toast không mang thông tin không có ở nơi khác, không phải lối cụt. Màu theo `--color-toast` (P-B40).
  3. *Xem trước tác động*: việc chạm nhiều mục (gộp, dời hàng loạt, xóa có dây chuyền) vẽ ra cái sẽ đổi trước khi bấm, theo A3 §7.
  4. *Hộp xác nhận*: chỉ cho việc không hoàn tác được (xóa vĩnh viễn, ghi đè). Việc hoàn tác được thì không hỏi.
- **Cửa sổ**: chọn dạng theo số mục (A11 §1). Mở là focus ô đầu hoặc ô tìm; Esc đóng; Tab không lọt ra ngoài; đóng thì trả focus về nút đã mở; không lồng quá một cấp.

## 6. Trạng thái phải vẽ

Mỗi màn có: bình thường; trống (lần đầu và sau khi lọc); đang tải hoặc việc nền đang chạy; lỗi (theo mã ở `loi.toml`, đúng câu chữ, có việc làm tiếp); chỉ đọc hoặc kho khóa; mô-đun hay mức đang tắt (lối vào ẩn, không cụt); nhiều dữ liệu (500 Chương, 300 hồ sơ, tên tiếng Việt dài); năm chủ đề (Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối) và Tương phản cao của Windows.

## 7. Dữ liệu và chữ

- Mỗi chữ hay số trên màn ứng với một trường đã có (DDL, `lenh_nen_v0.toml`, hợp đồng đọc). Chưa có thì ghi dòng **Cần chốt** trong bảng đối chiếu dữ liệu, không dừng chờ và không tự đặt mã, tên lệnh hay số.
- Chữ giao diện viết như sẽ hiện thật; TL chép vào `vi.json` khi chốt.

## 8. Đầu ra

### 8.1. Dạng thiết kế được nhận

- **Bảng trên canvas** (mặc định).
- **HTML tĩnh**: một tệp HTML tự chứa (một tệp, không gọi mạng, dùng biến token của chủ đề; HTML + CSS là chính, JS chỉ cho logic mô phỏng theo §8.5 mục 8), đặt thành bảng trên canvas hoặc ở `docs/thiet-ke/mau/<mã phiếu>/`. Được dùng **dữ liệu mẫu tạm** nhúng trong tệp (JSON hay mảng JS) khi cần thấy màn có số lượng thật (500 Chương, 300 hồ sơ, tên dài); ghi rõ ở đầu tệp «dữ liệu mẫu, không phải hợp đồng». Dữ liệu mẫu không thay bảng đối chiếu dữ liệu ở §7.
- **Tài liệu đặc tả + lát cắt** cho mục phức tạp (trục Timeline, sơ đồ nhánh, Bảng lệnh, lưới Wiki × Timeline…): thay vì vẽ đủ mọi màn, viết `docs/thiet-ke/dac-ta/<mã phiếu>-<tên>.md` theo chín phần ở §8.2 và vẽ **lát cắt**: những khung nhỏ chỉ chứa phần khó (một hàng, một trạng thái, một tương tác), mỗi lát cắt ghi nó thuộc dòng nào của Bảng tương tác. Màn đầy đủ để phiếu dựng ráp lại từ đặc tả.

Mẫu song song, HTML tĩnh và đặc tả đều đăng ký ở §D của tra cứu như nhau.

### 8.2. Mục «Đặc tả màn»

Mỗi màn một khối chữ trên bảng canvas, đầu tệp HTML tĩnh hoặc trong tài liệu đặc tả, theo đúng thứ tự:

1. **Màn** — tên, bảng, phạm vi (Truyện, Quyển, Chương, Thư viện).
2. **Lối vào và lối ra** — §4, kèm số thao tác.
3. **Bố cục** — vùng, thứ tự đọc, cái gì thu gọn, khung dạng gì (A11).
4. **Thành phần tái dùng** — tên thành phần trong app hoặc mẫu canvas; **Thành phần mới** nếu có (§2).
5. **Bảng tương tác** — §5.
6. **Phím mới** — phím, lệnh, nơi có hiệu lực, đã kiểm xung đột với bảng nào.
7. **Trạng thái** — §6, mỗi trạng thái một câu chữ thật.
8. **Chỉ số** — §3, trước → sau.
9. **Bảng đối chiếu dữ liệu** — chữ, số ↔ trường; dòng Cần chốt.

Bàn giao của phiếu ghi phiên bản canvas, các bảng đã đổi, số đo trước → sau, phím mới, **thành phần mới đã báo ở §D của tra cứu** và các dòng Cần chốt.

### 8.3. Giới hạn đọc và sửa bảng canvas

Bảng canvas dạng HTML rất lớn (A0 808 KB, A16 460 KB, A8 334 KB, A15 216 KB); mở cả bảng tốn 50–200 nghìn token và A0 không vừa một lượt đọc.

- **Hạn chế đọc A0** (quyết định chủ dự án 16/12). Mục nào đã ghép vào A0 thì đọc **bảng rời** của mục đó trước (bản chữ, theo dòng), theo bảng đối chiếu ở [tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md) §A7. Chỉ đọc A0 khi bảng rời không đủ (mục không có bảng rời, hoặc A0 đã đổi sau khi ghép, ví dụ N7 Gọn màn Soạn thảo), và khi đó chỉ đọc đúng đoạn: bản chữ `van-ban/A0-Trang-tong.md` theo dòng ở tra cứu §C1, không mở `bang/A0-Trang-tong.dc.html` cả tệp. Ghi vào Bàn giao đoạn A0 đã đọc và lý do bảng rời không đủ.
- **Không mở cả bảng.** Đọc bản chữ `docs/thiet-ke/van-ban/` theo dòng ([tra-cuu-thiet-ke.md](tra-cuu-thiet-ke.md)); cần xem HTML thì đọc theo đoạn (`read_artifact` có `offset`, `limit`, hoặc `sed -n` trên bản sao `docs/thiet-ke/bang/`).
- **Vẽ vào chỗ riêng**: bảng mới hoặc tệp HTML tĩnh của phiếu, theo khuôn bảng A và cỡ tệp ở §8.5.
- **Không sửa A0 trong phiếu nhóm.** «Ghép vào A0» ở phiếu nghĩa là vẽ màn đích sẵn để ghép; việc ghép vào A0 làm ở lượt chỉnh hợp P-T21 bằng các lần sửa nhỏ theo neo chữ (`edit_version`), không gửi lại cả bảng. Sửa bảng nguồn khác (A15, A16…) cũng theo cách sửa nhỏ này.

### 8.4. Duyệt và gộp

Phiếu thiết kế không có vòng duyệt AI. PR chỉ chứa tài liệu và mẫu (`tra-cuu-thiet-ke.md` §D, `docs/thiet-ke/mau/`, `docs/thiet-ke/dac-ta/`, Bàn giao); chủ dự án xem mẫu, nói «đạt» hoặc ghi chỗ sửa ở ô **Người kiểm**; TL gộp sau lời «đạt». Mẫu chưa được chọn vẫn gộp, trạng thái «đã vẽ» ở §D để lượt tổng hợp dùng.

### 8.5. Khuôn trình bày: theo bảng A (quyết định chủ dự án 16/12)

Mọi mẫu nộp (bảng canvas hay HTML tĩnh) trình bày như một bảng mã A của canvas, để người tổng hợp đặt cạnh các bảng A đã có mà đọc được ngay. Bảng mẫu để đối chiếu: `bang/A10-Bo-cong-cu.dc.html` (gọn, đủ các phần), `bang/A13-Phien-ban-va-luong-mo.dc.html`, `bang/A11-Cac-dang-cua-so.dc.html`. Chỉ xem phần đầu trang và một mục, không đọc cả bảng.

1. **Một trang tài liệu dọc, không phải ảnh chụp cả ứng dụng.** Khung ngoài là trang `.tkx` › `.tk-pg` (rộng tối đa 1380 px, lề 48/30 px, các mục cách 36 px). Màn của app nằm **bên trong** từng mục, trong hộp `.tk-box.tk-app`, ở cỡ thật.
2. **Đầu trang** (`<header>`), đúng thứ tự:
   - dòng nhỏ `.tk-kick`: chỗ trong app · phạm vi (ví dụ «Công cụ và kiểm tra · bộ công cụ theo Truyện»);
   - `<h1>`: **một câu nêu ý chính** của thiết kế, không phải tên màn (ví dụ «Không ai dùng hết mọi công cụ. Chọn bộ hợp với Truyện, chỉnh phần còn lại.»);
   - đoạn dẫn `.tk-lead` 2–4 câu: bối cảnh, con số, quyết định chính;
   - hàng điều khiển của trang: **Chủ đề** (dropdown mọi chủ đề của `THEMES`, đổi biến token của cả trang) và nút **Đặt lại** ví dụ.
3. **Các mục đánh số** `<section><h2>N · Tên</h2>`. Mỗi mục mở bằng câu dẫn `.tk-sub`: nguồn (`Theo 09 §…, 17 §…, A1.2 #…`) và cách đọc mục; rồi bản thử chạy được trong `.tk-box.tk-app` (có dòng vị trí `crumb` và tiêu đề màn); chú thích `.tk-note` dưới hộp (ký hiệu, rê chuột để làm gì).
4. **Thứ tự mục**: màn chính → biến thể và trạng thái (§6) → bảng, đặc tả → **Nguyên tắc** (mỗi nguyên tắc một thẻ: tên in đậm + 1–2 câu) → **Lối vào và số thao tác** (bảng `Lối vào | Đường đi, cách hiện | Thao tác`) → **Bảng tương tác** (§5) → **Ca kiểm** khi có. Mục Đặc tả màn chín phần (§8.2) nằm trong các mục này, không chỉ ở tệp `.md` riêng; tệp `dac-ta/` chỉ dùng cho mục phức tạp như §8.1.
5. **Ví dụ xuyên suốt**: dữ liệu mẫu chung của canvas (Truyện «Mùa gió chướng», Chương 12 «Cầu Bến Gió») hoặc ví dụ của bảng nguồn nhóm; ghi ở câu dẫn mục 1. Chữ trên bản thử viết như sẽ hiện thật, không mã phiếu, không chữ kỹ thuật.
6. **Tên và lớp**: `<title>Lilikan · <Tên bảng></title>`. Dùng biến token (`--bg`, `--surface`, `--ink`, `--ink2`, `--muted`, `--line`, `--line2`, `--ctl`, `--accent`) và lớp chung `.btn`, `.seg`, `.dd`; chép khối `<style>` trong `<helmet>` của A10 rồi bỏ phần không dùng. Không dùng bộ chạy canvas (`support.js`, `{{…}}`).
8. **HTML + CSS là chính, JS chỉ cho logic mô phỏng** (quyết định chủ dự án 16/12):
   - **HTML**: đầu trang, các mục và mọi màn, trạng thái viết sẵn bằng thẻ HTML với chữ thật và thuộc tính ARIA. **Không dựng giao diện bằng JS**: không `innerHTML`, không chuỗi mẫu `` `${…}` `` sinh thẻ, không vẽ cả màn trong hàm.
   - **CSS**: hình và trạng thái: token theo chủ đề qua `[data-chu-de="…"]` ở gốc trang; `:hover`, `:focus-visible`; trạng thái theo thuộc tính `[aria-expanded]`, `[aria-selected]`, `[aria-checked]`, `[hidden]`, `[data-…]`; `<details>` cho khối thu gọn.
   - **JS**: một khối `<script>` ngắn cuối tệp, chỉ đổi thuộc tính và lớp (`dataset`, `aria-*`, `hidden`, `classList`, `textContent`) để mô phỏng: đổi Chủ đề, Đặt lại, mở đóng menu và hộp, chuyển tab, chọn hàng, đếm số, trạng thái lỗi hay trống. Không thư viện, không gọi mạng.
   - Danh sách dài cho dữ liệu mẫu (500 Chương, 300 hồ sơ): hàng mẫu viết trong `<template>` HTML, JS chỉ sao chép (`cloneNode`) và điền `textContent`.
7. **Cỡ tệp**: một tệp một bảng, khoảng 150 KB trở xuống (thay mức 50 KB ở §8.3 cho tệp theo khuôn này). Nhiều nhóm màn thì tách thành vài bảng, mỗi bảng vẫn đủ đầu trang và mục đánh số; không tách mỗi màn một tệp.

## 9. Chỉnh hợp

Claude 1 chịu trách nhiệm để các bảng nói cùng một ngôn ngữ: một việc một tên, một thành phần một hình, một phím một lệnh. Mỗi phiếu tự rà phần mình chạm; sau mỗi lô có lượt rà chéo [P-T21](../phieu/P-T21-thiet-ke-chinh-hop-sau-moi-lo.md). Thấy lệch với quyết định đã chốt ở A1.2 thì ghi vào A1.2 thành hàng mới, không tự sửa quyết định cũ.

## 10. Nhóm không có phiếu

N7, N12 đã xong 16/12. N13 «Để sau» (tiện ích AI, bản đồ, hướng dẫn lần đầu, trạng thái khó còn lại) chưa có phiếu; các màn khác giữ lối vào hiện tại cho các việc này hoặc ẩn nút, không vẽ nút cụt mới.

## 11. Phần chung của mọi phiếu thiết kế

Các phiếu P-T08…P-T21 trỏ về mục này thay vì chép lại; phiếu chỉ ghi phần riêng.

### 11.1. Phạm vi sửa

- `docs/quy-trinh/tra-cuu-thiet-ke.md` §D (đăng ký thành phần mới, qua PR nhỏ riêng như §2).
- `docs/thiet-ke/mau/<mã phiếu>/` (HTML tĩnh, dữ liệu mẫu tạm) và `docs/thiet-ke/dac-ta/` (đặc tả + lát cắt) khi dùng các dạng ở §8.1.
- Canvas gốc: bảng riêng của phiếu; sửa nhỏ theo neo ở bảng nguồn của nhóm; A1.2 (hàng quyết định mới); F1, F2, F4, F5. **Không sửa A0** (ghép ở P-T21, §8.3).
- Không chạm mã. Chép về `docs/thiet-ke/`, `vi.json` và viết phiếu dựng là việc của TL.

### 11.2. Hợp đồng

Không đổi lệnh, mã lỗi hay schema. Dữ liệu chưa có ghi dòng **Cần chốt** trong bảng đối chiếu (§7), không tự đặt mã, tên lệnh hay số.

### 11.3. Miền hỗ trợ

- Trong miền: Windows 10 và 11, khung 1440 × 900 và 1100 px, mọi chủ đề trong `THEMES` lúc làm và Tương phản cao, chuột và bàn phím, bộ gõ Telex, VNI.
- **Ngoài miền:** cảm ứng, trình đọc màn hình ngoài thuộc tính ARIA ghi trong đặc tả, hệ điều hành khác, ngôn ngữ giao diện ngoài tiếng Việt.
- «Năm chủ đề» trong phiếu viết trước 24/12 đọc là mọi chủ đề của `THEMES` lúc làm. Có `sang` ([P-B90](../phieu/P-B90-chu-de-sang.md)) thì kiểm `sang` với `colorScheme: "dark"`: ở máy sáng nó luôn trùng `sys`.

### 11.4. Nghiệm thu chung

Mỗi phiếu tick một ô «Đạt §11.4»; ô nào dưới đây không áp dụng cho phiếu thì phiếu ghi tên ô và lý do ngay dưới.

1. Mọi việc ở «Việc cần vẽ» có màn (bảng, HTML tĩnh hoặc lát cắt) hoặc dòng ghi lý do không vẽ; F5 đổi nhãn tương ứng.
2. Mỗi màn có Đặc tả màn đủ chín phần (§8.2), Bảng tương tác không để trống cột nào. Mục phức tạp được thay bằng tài liệu đặc tả + lát cắt; HTML tĩnh dùng dữ liệu mẫu ghi rõ là tạm.
3. Chỉ số đích (§3 và của phiếu) đạt, hoặc ghi lý do từng chỗ vượt; không còn lối vào cụt trong phạm vi nhóm.
4. Thiết kế ngoài phần dùng chung đã có hàng ở tra cứu §D trước khi vẽ (được vẽ thêm mẫu song song) và đã chuyển «đã vẽ» khi xong.
5. Phím mới không trùng bảng phím đã dùng (tra cứu §A6) và theo quy tắc bộ gõ ở §5.
6. Việc nhãn [Luồng] chỉ có hàng ở mục «Luồng ghép vào A0» và lát cắt phần A0 thêm, không vẽ lại màn đã có (§2.1).
7. Mẫu trình bày theo khuôn bảng A (§8.5): đầu trang có câu ý chính, Chủ đề, Đặt lại; các mục đánh số có câu dẫn nguồn và bản thử trong hộp; có mục Nguyên tắc và Lối vào và số thao tác; giao diện viết bằng HTML + CSS, JS chỉ đổi thuộc tính để mô phỏng (§8.5 mục 8).
