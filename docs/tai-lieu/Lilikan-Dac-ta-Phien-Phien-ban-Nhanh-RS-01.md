# Lilikan — Phiên làm việc, phiên bản, nhánh truyện và khóa ghi

**Ngày 18/11/2026**  
**Phạm vi** · Soạn thảo, Ngôn ngữ & đối chiếu, Thư viện, Wiki, Timeline, Ý tưởng và Hành trình viết.

Quy tắc RS-01 trong tài liệu này thay cho cách xử lý khóa ghi được đề xuất trong bản rà soát tám mô-đun. Các chi tiết còn cần thử hoặc quyết định nằm ở mục 7.

## 1. Các cấp lịch sử

| Cấp | Phạm vi và cách dùng |
|---|---|
| **Bước chỉnh sửa** | Một thao tác nhận ra được, như gõ liên tục trong một đoạn, dán, xóa đoạn, di chuyển cảnh hoặc xác nhận đổi một trường Wiki. Các phiên gần đây giữ chi tiết đến cấp này, kể cả sau khi đóng ứng dụng. |
| **Phiên làm việc** | Ghi các thay đổi trong một lần làm việc. Một phiên có thể sửa nhiều bản thảo và bản dịch, cập nhật Wiki hoặc Timeline, duyệt ý tưởng, tạo nhánh, hoặc đi qua nhiều nhánh. Mỗi thay đổi ghi rõ mục, nhánh và phiên bản liên quan. |
| **Mốc theo phiên** | Trạng thái đã lưu của từng bản thảo vào cuối một phiên có thay đổi, ví dụ `v1.1`, `v1.2`. Bản thảo nào chỉ được mở để đọc giữ nguyên số phiên bản. |
| **Phiên bản lớn** | Một phương án của một bản thảo có thể mở để sửa riêng. Tên mặc định là `v1`, `v2`, `v3` và tác giả có thể đặt tên riêng. Mỗi phiên bản lớn có lịch sử phiên riêng. |
| **Nhánh truyện** | Một mạch truyện độc lập kể từ điểm rẽ đã chọn, có trạng thái bản thảo, Wiki, Timeline và ý tưởng theo nhánh. |

### Ví dụ một phiên sửa nhiều bản thảo

| Phiên | Bản thảo 1 | Bản thảo 2 | Bản thảo 3 | Việc khác |
|---|---|---|---|---|
| **1** | Tạo `v1` | Tạo `v1` | Tạo `v1` | |
| **2** | Sửa thành `v1.1` | Sửa thành `v1.1` | Vẫn ở `v1` | Duyệt một ý tưởng |
| **3** | Sửa thành `v1.2` | Tạo phiên bản lớn `v2` | Vẫn ở `v1` | Tách một nhánh truyện |

Số mốc chạy riêng theo nhánh, bản thảo và phiên bản lớn. Nếu một phiên sửa hai phiên bản lớn của cùng bản thảo, mỗi phiên bản ghi mốc riêng theo nội dung đã sửa. Phiên chỉ có thao tác duyệt ý tưởng hoặc tách nhánh vẫn xuất hiện trong lịch sử. **Phiên viết** dùng để thống kê thời gian soạn thảo thực tế, còn **phiên làm việc** bao quát cả các công việc khác.

- **Cơ bản** hiển thị các phiên bản lớn. Mở một phiên bản lớn để viết tiếp dùng trạng thái mới nhất trong phiên bản đó.
- **Nâng cao** hiển thị các mốc theo phiên và các bước chỉnh sửa còn lưu. Tác giả có thể mở theo bản thảo hoặc theo phiên làm việc để xem các mục đã đổi trong cùng buổi.
- Tự lưu phục vụ phục hồi và có thể diễn ra nhiều lần trong một phiên. Khi khôi phục một đoạn hoặc một mục, Lilikan cho xem trước và ghi kết quả thành một thay đổi mới. Những chỗ có thể lệch với Wiki hoặc Timeline được đưa ra để tác giả xem xét.
- Khi rút gọn lịch sử phiên cũ, giữ mốc đầu–cuối và tóm tắt thay đổi. Giữ các trạng thái chính xác đã ghim hoặc được tham chiếu bởi bản dịch, lượt rà, lần xuất hoặc điểm rẽ nhánh.

## 2. Tạo phiên bản lớn và quản lý bản dịch

Tác giả có thể chủ động tạo phiên bản lớn từ bản hiện hành hoặc từ một mốc đã lưu. Ví dụ, giữ hai kết thúc của cùng một chương ở `VI v3` và `VI v4`. Việc quay lại sau một thời gian, sửa nhiều qua nhiều phiên hoặc sửa nguồn đã có bản dịch có thể kích hoạt việc giữ mốc hoặc gợi ý tách. Lilikan đánh giá từng bản thảo độc lập. Các ngưỡng thời gian và lượng thay đổi cần thử trước khi chốt. Tác giả quyết định tạo phiên bản lớn theo luồng mặc định. Tự tách khi sửa bản được đánh dấu giữ làm nguồn dịch là tùy chọn đã thảo luận.

| Phiên bản nguồn | Bản dịch có liên kết |
|---|---|
| `VI v1`, `VI v2` | Chưa có |
| `VI v3` | `EN v1`, `EN v2`, `JA v1`, `JA v2` |
| `VI v4` | Chưa có khi vừa tạo |

Bản dịch trỏ tới **đúng nhánh, bản nguồn, phiên bản và trạng thái nội dung** đã dùng. Nếu nguồn được sửa trong cùng phiên bản, bản dịch liên quan có thể chuyển sang **Cần rà** và mở phần chênh lệch. Khi tạo `VI v4`, tác giả có thể chủ động dùng lại nội dung từ một bản dịch của `VI v3` để tạo bản dịch cho `VI v4`. Cách đánh số tiếp theo theo từng tài liệu ngôn ngữ là đề xuất, ví dụ `EN v3` dành cho `VI v4`.

## 3. Rẽ nhánh từ một mốc trong câu chuyện

Tác giả chọn vị trí trong mạch truyện và có thể chọn phiên bản lớn làm nội dung ở điểm rẽ. Lilikan cho xem trước trạng thái đi cùng và ghi lại các mốc nội dung cụ thể khi xác nhận. Với tuyến chính đã có 30 chương, tách ở **cuối Chương 20 · v2** tạo nhánh mới có Chương 1–20. Tác giả có thể tiếp tục viết Chương 21 theo hướng khác.

| Thành phần | Trạng thái ở nhánh mới |
|---|---|
| **Bản thảo** | Giữ các chương và trạng thái đã chọn đến điểm rẽ. Những chương tiếp theo được viết theo mạch mới. |
| **Wiki** | Kế thừa trạng thái tại điểm rẽ. Nếu Hope nhận kiếm ở Chương 18 và trả ở Chương 24, nhánh ở cuối Chương 20 bắt đầu với Hope đang giữ kiếm. |
| **Timeline** | Kế thừa các sự kiện thuộc trạng thái tại điểm rẽ, gồm cả lịch sử thế giới liên quan trước Chương 1. Kế hoạch cho phần tiếp theo có thể được tác giả chọn mang sang. |
| **Ý tưởng** | Giữ dấu vết sử dụng tới điểm rẽ. Tác giả có thể mang ý tưởng cho các chương sau sang để cân nhắc. |

Wiki và Timeline giữ lịch sử phiên bản **riêng theo nhánh**. Mốc sự kiện trong thế giới truyện và thời điểm tác giả chỉnh sửa được ghi riêng. Nếu chọn một bản văn cũ mà chưa xác định được phiên bản Wiki hoặc Timeline tương ứng, Lilikan hiển thị mục **Cần chọn** trong bước xem trước.

## 4. Sơ đồ quan hệ và dòng thời gian

```mermaid
flowchart TD
    S["Phiên làm việc"] -->|"ghi nhiều mục đã đổi"| C["Thay đổi đã lưu"]
    C -->|"thuộc"| B["Nhánh truyện"]
    C -->|"cập nhật"| M["Mốc bản thảo theo phiên"]
    C -->|"cập nhật"| W["Lịch sử Wiki, Timeline và Ý tưởng"]
    M -->|"nằm trong"| V["Phiên bản lớn của bản thảo"]
    B -->|"giữ trạng thái riêng"| W
    C -->|"có thể ghi"| F["Thao tác tạo nhánh"]
    F -->|"tạo từ điểm rẽ"| B
```

```mermaid
flowchart TD
    P1["Phiên 1 · Tạo ba bản thảo v1"] --> P2["Phiên 2 · Sửa bản thảo 1 và 2 thành v1.1"]
    P2 --> P3["Qua các phiên tiếp theo · Tuyến chính có 30 chương"]
    P3 --> R["Chọn điểm rẽ · Cuối Chương 20, v2"]
    R --> MAIN["Tuyến chính · Chương 1–30"]
    R --> BR["Nhánh mới · Chương 1–20 và trạng thái tại điểm rẽ"]
    BR --> NEW["Phiên tiếp theo · Viết Chương 21, sửa Wiki và Timeline của nhánh"]
```

Sơ đồ thứ hai đi theo thứ tự tác giả làm việc. Chương 20 là điểm rẽ trong câu chuyện, dù thao tác tách diễn ra sau khi đã viết đến Chương 30.

## 5. RS-01 — Một khung được sửa tại một thời điểm

Trong cùng không gian sáng tác, tối đa **một khung được sửa**, kể cả khi đang đối chiếu các bản thảo, ngôn ngữ hoặc phiên bản khác nhau. Cả ba khung có thể cùng khóa.

| Vai trò | Hành vi |
|---|---|
| **Bản thảo chính** | Hiển thị tài liệu làm việc chính. Tác giả có thể khóa để đọc hoặc rà. |
| **Bản thảo phụ** | Ghim một tài liệu để tham chiếu. Các lần mở nhanh tài liệu khác giữ nguyên tài liệu đã ghim. |
| **Bản thảo phụ linh hoạt** | Đổi nội dung nhanh. Ví dụ, nhấp một từ khóa Wiki trong bản thảo chính để mở hồ sơ ở khung này. |

Tác giả có thể đổi vai trò và sắp xếp vị trí các khung theo bố cục. Quyền sửa đi theo tài liệu và phiên bản đang được sửa khi đổi vai trò hoặc vị trí. Trạng thái khóa và trạng thái lưu hiển thị trên từng khung.

- **Cấp quyền sửa.** Mở bằng nút, phím tắt khi đang ở khung hoặc nhấp nhiều lần trong vùng có hiệu lực. Một lần nhấp dùng cho thao tác thông thường như chọn văn bản hoặc mở liên kết. Tài liệu cũng cần có quyền ghi.
- **Chuyển quyền sửa.** Hoàn tất thao tác nhập đang diễn ra và lưu khung cũ trước khi chuyển. Nếu lưu lỗi, khung cũ giữ nội dung đang sửa, báo lỗi và cho thử lại.
- **Mở tham chiếu nhanh.** Nếu khung linh hoạt đang khóa, mở hồ sơ Wiki giữ quyền sửa ở khung hiện tại. Nếu khung linh hoạt đang được sửa, lưu trước khi đổi nội dung. Nội dung mới mở ở trạng thái khóa.
- **Định tuyến thao tác.** Lưu, tự lưu, định dạng, thay thế, hoàn tác và phục hồi dùng đúng nhánh, tài liệu và phiên bản. Khung khóa vẫn cho đọc, cuộn, chọn để sao chép, tìm và mở liên kết. Nếu hai khung cùng mở một bản, mỗi khung giữ vị trí đọc riêng.
- **Phạm vi nhiều cửa sổ.** Áp dụng chung quyền sửa nếu các cửa sổ cùng mở một không gian sáng tác. Đây là cách diễn giải phạm vi đã dùng khi tóm tắt RS-01.

**ST-03** cần ghi rõ quy tắc một khung được sửa trên toàn không gian sáng tác. **NDO-04** vẫn hỗ trợ mở hai hoặc ba bản song song và chuyển quyền sửa lần lượt. Cần đồng bộ cả đoạn *Quan hệ với Soạn thảo* trong đặc tả Ngôn ngữ & đối chiếu, nơi bản trước mô tả quyền sửa theo từng cặp Doc–phiên bản.

## 6. Ca nghiệm thu

| Ca | Kết quả mong đợi |
|---|---|
| Một phiên tạo ba bản thảo, phiên sau chỉ sửa hai | Hai bản có `v1.1`, bản còn lại giữ `v1`. Lịch sử phiên mở được từng bản. |
| Sửa một đoạn rồi đóng và mở lại ứng dụng | Phiên gần đây cho xem các bước đã lưu và khôi phục phần được chọn thành bước mới. |
| Đã có bản dịch từ `VI v3`, sau đó tạo `VI v4` | Liên kết bản dịch hiện có vẫn trỏ tới trạng thái nguồn của `VI v3`. |
| Tách tại cuối Chương 20 khi tuyến chính có 30 chương | Nhánh mới mở với Chương 1–20 và Wiki, Timeline tại điểm rẽ. Các sửa đổi trong nhánh được ghi vào lịch sử nhánh. |
| Mở `VI v3`, `VI v4` và `EN v2`, rồi lần lượt mở khóa | Mỗi thời điểm có tối đa một khung sửa được, kể cả khi mở cùng không gian qua nhiều cửa sổ. |
| Bấm từ khóa Wiki khi đang viết, trong khi khung phụ đã ghim một tài liệu | Hồ sơ mở ở khung linh hoạt. Tài liệu ghim và quyền sửa của bản thảo đang viết được giữ. |
| Chuyển quyền sửa khi lưu khung cũ thất bại | Thay đổi còn trong khung cũ. Khung đích chưa nhận quyền sửa. |
| Đổi vai trò hoặc bố cục trong lúc soạn thảo | Khung hiển thị đúng vai trò mới. Thao tác ghi tiếp tục vào đúng bản đang sửa. |

## 7. Chi tiết cần chốt tiếp

- Điều kiện bắt đầu và kết thúc phiên, chính sách giữ lịch sử chi tiết, cách gom các lượt gõ thành bước.
- Ngưỡng gợi ý tách phiên bản lớn và cài đặt tự tách cho nguồn dịch.
- Hai hay ba lần nhấp, vùng nhận thao tác và phím tắt mở khóa.
- Cách chọn trạng thái đi cùng một phiên bản văn bản cũ khi dữ liệu Wiki hoặc Timeline thiếu mốc, và quy tắc mang kế hoạch sang nhánh mới.
- Rà liên quan đến **RS-02** về mức triển khai các khung, **RS-03** về đích Viết tiếp, **RS-05** về định danh chương và tài liệu, **RS-12** về cách đếm phiên, **RS-15** về tham chiếu tới trạng thái nội dung chính xác.

## Tài liệu đối chiếu

- [Lilikan — Tổng hợp và rà soát 8 mô-đun](https://chatgpt.com/library?file_id=libfile_0fda61d38da4819189235db3d14da1c9&account_id=personal)
- [Lilikan — Bộ đặc tả 8 mô-đun](https://chatgpt.com/library?file_id=libfile_c8fc18b0c00c8191a4f29a9a82ded41c&account_id=personal)
