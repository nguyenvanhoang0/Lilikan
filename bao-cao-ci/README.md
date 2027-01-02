# Báo cáo CI main định kì

**Không gộp thư mục này và PR chứa nó.** Nhánh chỉ dùng để gom báo cáo theo dõi CI trên `main`.

Mỗi lượt theo dõi có lượt CI mới thì thêm một tệp `bao-cao-ci/YYYY-MM-DD/HHMM.md` (giờ GMT+7). Lượt không có CI mới thì không thêm tệp.
Bản tổng hợp đầu ngày (khoảng 6 giờ) là `bao-cao-ci/YYYY-MM-DD/sang.md`, gom mọi lượt đỏ hoặc bị hủy từ bản tổng hợp trước.

Mỗi lượt đỏ được xếp một trong ba loại:

- **Lỗi code:** bước fmt, clippy, build, lint, format, kiểm tài liệu hay kiểu sinh đỏ; hoặc cùng ca thử đỏ lại ở lượt main kế tiếp của cùng job.
- **Môi trường/hạ tầng:** bước dựng (checkout, cài đặt, cache) đỏ, runner mất kết nối, lỗi mạng, GitHub 5xx, job bị hủy.
- **Chập chờn:** ca thử đỏ (thường do hết giờ) rồi lượt main kế tiếp cùng job không lặp lại ca đó.

Chỉ đọc GitHub: không chạy lại job, không sửa mã.
