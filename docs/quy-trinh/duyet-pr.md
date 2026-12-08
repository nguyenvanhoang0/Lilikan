# Lilikan · Danh sách kiểm khi duyệt PR

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [.github/pull_request_template.md](../../.github/pull_request_template.md) (người mở PR điền theo cùng các mục). Cập nhật 04/12: duyệt hết danh sách một lần, phân mức góp ý, luật các vòng (mục 7). Cập nhật 05/12: bốn điều kiện của lỗi Chặn (điều kiện 4 tính theo đầu vào có thể xuất hiện thật), câu hỏi cho chủ dự án, ngân sách bản sửa (mục 7); loại phiếu, gộp sớm, đóng băng quy ước (mục 8); tra tài liệu trước khi hỏi, câu trả lời đòi thêm cơ chế (mục 7). Xem lại sau đợt 2 theo số vòng ghi ở phiếu; không giảm so với đợt đầu thì gỡ phần thêm.
- **Bản sửa của** Không có.

Người duyệt (bạn, hoặc một AI khác duyệt chéo trước khi bạn duyệt lần cuối) đi **hết** danh sách theo thứ tự và báo mọi lỗi trong một lần; không dừng ở mục đầu tiên không đạt. Mục 1 đỏ (CI) là lỗi chặn, nhưng vẫn duyệt các mục còn lại để người làm sửa một lượt. Cách phân mức và số vòng ở mục 7.

## 1. Máy kiểm

- [ ] CI xanh cả Linux và Windows. Không gộp khi đỏ, kể cả lỗi "không liên quan".
- [ ] Kiểu TS sinh ra đã commit (CI bước cuối).

## 2. Phạm vi

- [ ] PR trỏ đúng một phiếu; kết quả khớp mục Mục tiêu.
- [ ] Chỉ chạm thư mục của làn (SO_HUU.toml); ngoài làn có lý do và chấp nhận được.
- [ ] Không có tính năng ngoài phiếu, không có "dọn dẹp" lan sang tệp khác.

## 3. Dữ liệu

- [ ] Không sửa migration đã có; thay đổi schema là tệp mới đúng thư mục chủ, `kiem_tra.py --tao-so` đã chạy.
- [ ] Chỉ ghi bảng của phần sở hữu; FK chỉ tới bảng của mình và bảng nền.
- [ ] Đổi định dạng mà bản cũ không đọc đúng: có khóa `vault_capabilities`.
- [ ] Sự kiện nền ghi cùng giao dịch với thay đổi; mutation có `op_id`; sửa Doc kiểm `expected_rev`.

## 4. Hợp đồng

- [ ] Tên lệnh, kiểu, mã lỗi, mã loại, tham số lấy từ danh mục; không có hằng mới trong mã.
- [ ] Có đổi hợp đồng: bên dùng được liệt kê và đã theo, bản giả cập nhật, `kiem_hop_dong.py` đạt.
- [ ] Mô-đun không import mô-đun khác; đọc qua `contracts`.

## 4b. Quy ước mã

- [ ] Định danh, tên tệp mã, chuỗi chẩn đoán tiếng Anh; chú thích tiếng Việt; từ khớp bảng từ ([quy-uoc-ma.md](quy-uoc-ma.md) §1).
- [ ] Chữ hiện cho tác giả qua `t()`, không viết cứng; không `TODO` trống.
- [ ] Thư viện mới qua `[workspace.dependencies]`, `Cargo.lock` đã commit.

## 5. Hành vi

- [ ] Ca nghiệm thu của phiếu có bộ thử tương ứng và chạy.
- [ ] Lỗi có đường hiện cho tác giả (loi.toml `hien`), không nuốt lỗi.
- [ ] Giao diện: ảnh chụp các trạng thái đặt cạnh bảng **canvas gốc** (chuẩn, quyết định 08/12; `docs/thiet-ke` chỉ là bản sao); lệch canvas không có lý do trong Bàn giao là lỗi có căn cứ; bàn phím đi được, đóng hộp thoại trả focus. Phiếu UI/UX do tài khoản Claude mở được canvas duyệt; người duyệt không mở được thì ghi **Duyệt hạn chế** cho phần hình.
- [ ] Mô-đun: ba bộ thử (một mình, phụ thuộc tắt, kết hợp).

## 6. Bàn giao

- [ ] Mục Bàn giao của phiếu đã điền; phần tạm thời có mã việc; trạng thái phiếu đúng.
- [ ] Gộp bằng merge commit; phiếu kế được đổi `san_sang` nếu đủ phụ thuộc.

## 7. Phân mức và các vòng duyệt

**Kết luận Đạt cần đã chạy bộ thử.** Người duyệt chỉ ghi Đạt khi đã tự chạy các lệnh kiểm của AGENTS.md (hoặc phần áp dụng cho phiếu) trên đúng commit. Không chạy được (thiếu checkout, công cụ, máy) thì ghi **Duyệt hạn chế**, nêu phần đã và chưa kiểm; kết luận đó là tạm, chủ dự án không gộp phiếu Khó dựa trên nó (thêm 07/12 sau PR #64: lượt Đạt hạn chế bỏ sót hai lỗi Chặn).

**Không duyệt khi chưa có commit mới.** Từ vòng 2, người duyệt `git fetch` rồi so commit đã duyệt vòng trước với đầu nhánh. Diff rỗng (người làm chưa đẩy bản sửa) thì không viết báo cáo và không tính là một vòng; chỉ ghi một dòng "Chưa có bản sửa" nếu cần (thêm 06/12 sau PR #61).

**Không duyệt PR nháp.** PR ở trạng thái nháp (`draft`) chưa vào vòng duyệt: người duyệt không viết báo cáo, không ghi lỗi Chặn cho phần chưa làm. Vòng 1 bắt đầu khi PR chuyển sang sẵn sàng duyệt. Ngoại lệ: người làm ghi rõ trong PR cần xem trước một phần cụ thể; khi đó chỉ góp ý phần đó và không tính là vòng duyệt (thêm 06/12 sau PR #58).

### Mức góp ý

| Mức | Nghĩa | Xử lý |
|---|---|---|
| **Chặn** | Đủ bốn điều kiện dưới đây, và thuộc một trong: sai ca nghiệm thu hoặc vi phạm mục "Không làm" của phiếu; vi phạm danh sách này hoặc [quy-uoc-ma.md](quy-uoc-ma.md); CI đỏ; mất hoặc hỏng dữ liệu | Sửa trước khi gộp |
| **Nên sửa** | Đúng nhưng chưa gọn, thiếu bộ thử phụ, tên chưa hay; lỗi thật nhưng đầu vào ngoài [miền hỗ trợ](mien-ho-tro.md) | Gộp trước; người duyệt ghi thành đề xuất phiếu dọn dẹp |
| **Gợi ý** | Sở thích, cách khác cũng được; ca ngoài miền chỉ để biết | Người làm tự quyết, không cần trả lời |

**Bốn điều kiện của lỗi Chặn.** Thiếu một điều kiện thì hạ xuống Nên sửa hoặc Gợi ý.

1. **Có bằng chứng:** bộ thử thất bại, hoặc ca tái hiện theo [mau-duyet.md](mau-duyet.md#ca-tái-hiện).
2. **Có căn cứ:** điều khoản của phiếu (Nghiệm thu, Không làm), tệp này, [quy-uoc-ma.md](quy-uoc-ma.md) hoặc mục đặc tả phiếu chỉ tới.
3. **Đầu vào thuộc miền hỗ trợ:** dòng MHT trong [mien-ho-tro.md](mien-ho-tro.md), hoặc điều phiếu ghi ở mục **Miền hỗ trợ**.
4. **Ảnh hưởng thật:** làm sai một ca nghiệm thu, hoặc phiếu phụ thuộc không dùng được, với đầu vào có thể xuất hiện thật: do một bên trong hệ thống tạo ra (mã, bản giả và dữ liệu mẫu đã commit, `JSON.stringify` của giao diện), hoặc đến qua đường dùng bình thường của tác giả và hệ điều hành. Bản giả hay đầu vào người duyệt tự dựng mà không bên nào tạo ra không tính; ghi ở mức Gợi ý hoặc Câu hỏi.

Lỗi ngoài miền vẫn được ghi, nhưng chỉ ở mức Nên sửa hoặc Gợi ý. **Ngoại lệ:** lỗi mất hoặc hỏng dữ liệu do chính PR đưa vào (ví dụ ghi vào tệp ngoài miền mà đáng lẽ để nguyên) vẫn là Chặn.

Chỗ đặc tả mơ hồ là **câu hỏi cho chủ dự án**, không phải lỗi, nếu người làm đã chọn cách hẹp và ghi câu hỏi ở Bàn giao. Người duyệt không hạ câu hỏi thành lỗi Chặn. Lỗi thật mà cách sửa đúng còn phụ thuộc một câu hỏi chưa trả lời thì ghi ở mục Câu hỏi, kèm hướng sửa dự kiến cho từng câu trả lời; lỗi mà đặc tả hoặc DDL đã quyết hướng sửa thì vẫn là Chặn.

**Lỗi ở mã của phiếu đã gộp** (không do PR này đưa vào) không chặn PR đang duyệt. Người duyệt đề xuất phiếu mới ở mục Câu hỏi.

**Tra tài liệu trước khi hỏi hoặc nêu vấn đề** (05/12). Trước khi ghi một câu hỏi, hoặc một lỗi dựa trên chỗ "đặc tả chưa nói", người duyệt tra theo thứ tự:

1. Phiếu này và các phiếu kề: Miền hỗ trợ, Nghiệm thu, Không làm, Bàn giao của phiếu đang duyệt, phiếu phụ thuộc và phiếu nó mở khóa (một việc có thể đã giao cho phiếu khác).
2. Các mục đặc tả phiếu dẫn tới.
3. [mien-ho-tro.md](mien-ho-tro.md).
4. Quyết định đã ghi: các khối "Quyết định dd/mm" trong tài liệu sở hữu, [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md), tài liệu xử lý duyệt trong `docs/phat-trien/` (ví dụ [đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md)) và bình luận quyết định của chủ dự án trên PR.
5. Danh mục và hợp đồng: `lenh_nen_v0.toml`, `loi.toml`, `danh_muc_ma.toml`, `tham_so_mac_dinh.toml`, `so_chu_so_huu.toml`, JSON Schema trong `docs/phat-trien/`.

Kết quả tra quyết định cách ghi:

| Tài liệu | Ghi |
|---|---|
| Đã trả lời | Không hỏi. Ghi lỗi hoặc hướng sửa, dẫn tệp và mục |
| Đã giao việc đó cho phiếu khác | Không phải lỗi của PR này. Ghi một dòng dẫn tới phiếu đó, nếu cần |
| Trả lời một phần | Câu hỏi nêu đoạn đã tra và phần còn thiếu |
| Không nói | Câu hỏi kèm dòng **Đã tra:** liệt kê các nguồn ở trên đã xem |

Câu hỏi thiếu dòng **Đã tra** thì chủ dự án trả về cho người duyệt.

**Câu trả lời đòi thêm cơ chế** (05/12). Khi câu trả lời của chủ dự án buộc người làm thêm một cơ chế (chế độ tương tác, bảng, cột, bước CI, công cụ kiểm), câu trả lời ghi kèm miền hỗ trợ và các bất biến của cơ chế đó: giá trị rỗng nghĩa là gì, đồng hồ đổi, hủy hoặc ngắt giữa chừng, các ca kề nhau, công cụ dùng. Người làm và người duyệt đọc ranh giới ở đó, không tự suy. Lý do: ở đợt 2, mọi lỗi Chặn vòng 3 nằm trong cơ chế sinh từ câu trả lời thiếu phần này (chế độ chọn dấu phân cảnh, `NULL` của cột phạm vi, công cụ kiểm schema).

**Bản sửa không tự mở rộng.** *Bản sửa* là commit người làm đẩy sau một vòng duyệt. Bản sửa thêm tệp mới ngoài phiếu, đổi feature hoặc phụ thuộc cấp workspace (`Cargo.toml` gốc, `[workspace.dependencies]`) là Chặn, trừ khi có phiếu `TL` đã gộp cho thay đổi đó. Người làm gặp ca cần mở rộng thì dừng và hỏi ở mục Câu hỏi cho chủ dự án.

Lượt làm đầu (trước vòng duyệt 1) được thêm thư viện mới qua `[workspace.dependencies]` kèm `Cargo.lock`, như prompt Bắt đầu phiếu cho phép. Lượt làm đầu **đổi feature hoặc phiên bản của thư viện đã có** trong workspace thì người duyệt ghi Câu hỏi cho chủ dự án (feature đó ảnh hưởng mọi crate), không ghi Chặn (làm rõ 06/12 sau duyệt P-A04).

### Phiếu Cơ chế và PR của TL

- **Phiếu Cơ chế** có một lượt duyệt kế hoạch trước khi có mã ([phien-code.md](phien-code.md) §2). Lượt này không tính là vòng duyệt. Kiểm: bất biến hiểu đúng; mỗi ô của Bảng ca có ca đỏ; ca đỏ thật sự chạm điểm ngắt hay thứ tự. Từ vòng 1, ô nào của Bảng ca không có bộ thử là lỗi Chặn có căn cứ.
- **PR của TL** chạm bất biến, miền hỗ trợ hay phạm vi sửa của phiếu được duyệt như mã ([phieu-viec.md](phieu-viec.md), Quyết định của TL): mỗi câu có ví dụ số chưa; thuật ngữ mới đã định nghĩa chưa; câu nào hiểu được hai cách; ca nào vô tình bị đưa vào miền hay ra khỏi miền.

### Các vòng

Trước mỗi vòng, kể cả vòng 1: kiểm điều kiện bằng `python3 tools/check_phieu_doc.py --gate duyet-1|duyet-2 <mã-phiếu> <số PR>` trên nhánh của PR (08/12, [mục lục theo bước](muc-luc-doc-theo-buoc.md) Bước 0). Còn điều kiện DỪNG thì không đọc tài liệu, không viết báo cáo, không tính vòng.

1. **Vòng 1** duyệt đủ danh sách, báo mọi lỗi một lần, mỗi lỗi ghi mức. Câu hỏi về đặc tả hoặc miền ghi riêng ở mục **Câu hỏi cho chủ dự án**, để chủ dự án trả lời song song lúc người làm sửa, không chờ vòng 3.
2. **Từ vòng 2**: kiểm các lỗi Chặn của vòng trước đã sửa chưa, và chỉ xem phần đã đổi (`git diff <commit đã duyệt>..HEAD`). Không nêu góp ý mới về mã không đổi, trừ lỗi Chặn có bằng chứng.
3. **Người làm phản biện được**: không đồng ý thì trả lời kèm lý do; hai bên giữ ý thì chủ dự án chốt, quyết định ghi vào tài liệu sở hữu hành vi để không hỏi lại.
4. **Vòng 3 vẫn còn lỗi Chặn có bằng chứng**: dừng vá. Chủ dự án chọn một hướng và ghi vào ghi chú phiếu:

| Nguyên nhân | Hướng |
|---|---|
| Phiếu quá to hoặc gom nhiều cơ chế | Gộp phần đã chắc, tách phần còn lỗi thành phiếu mới |
| Đặc tả mơ hồ, mỗi vòng hiểu một kiểu | Chốt đặc tả trước rồi mới sửa mã |
| Tài khoản làm yếu ở loại việc này | Đổi người làm hoặc model |
| Thiết kế phần đó sai | Viết lại phần đó theo hướng mới, không vá tiếp |

Cùng một tài khoản duyệt cả các vòng của một PR. Ghi số vòng vào ghi chú phiếu.

### Dấu hiệu lặp

Lỗi đã sửa bị nêu lại; người duyệt trái với chính mình ở vòng trước; số lỗi Chặn không giảm; góp ý dồn vào mã PR không chạm. Gặp dấu hiệu nào thì dừng duyệt, chủ dự án tự đọc danh sách và phân mức.

## 8. Tiêu chuẩn theo loại phiếu, gộp sớm, đóng băng quy ước

### Loại phiếu

Loại suy từ phiếu, không cần ghi: phiếu mô-đun M1–M10 và phiếu đấu luồng (như P-B05) là `nghiep-vu`; phiếu hợp đồng đọc và bản giả (như P-D02) là `hop-dong`; còn lại là `nen`. Phiếu chỉ ghi **Loại** khi khác cách suy này.

| Loại | Áp dụng |
|---|---|
| `nen` | Mục 1, 2, 4, 4b, 6; mục 3 nếu có migration; ở mục 5 chỉ ca nghiệm thu và đường hiện lỗi |
| `hop-dong` | Mục 1, 2, 4, 4b, 6; schema, bản giả và ca mẫu |
| `nghiep-vu` | Cả danh sách |

Mục bỏ qua của `nen` (ảnh chụp đủ trạng thái, chuẩn focus đầy đủ) do phiếu bộ UI chung P-B02, P-B06, P-B07 nhận.

### Gộp sớm

Hết lỗi Chặn thì gộp, không chờ mục Nên sửa. Mục Nên sửa dồn vào một phiếu `TL` dọn dẹp mỗi đợt. Ca đã ghi **Người kiểm:** trong phiếu (ví dụ chạy trên Windows) không chặn gộp, trừ khi phiếu ghi rõ đó là điều kiện gộp; người làm ghi ca còn lại vào Bàn giao để chủ dự án kiểm sau.

### Đóng băng quy ước theo đợt

Thay đổi quy ước mã hoặc luật duyệt chỉ áp dụng cho phiếu mở sau thời điểm đổi (ghi ở dòng "Cập nhật" đầu tài liệu). PR đang duyệt giữ quy ước lúc phiếu mở. Ngoại lệ: lỗi an toàn dữ liệu.
