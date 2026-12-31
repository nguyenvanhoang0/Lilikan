// Tổng mà lõi chỉ trả ở trang đầu, cho hàm đếm của màn đăng ký (phiếu P-E73). Vắng là lỗi, không phải 0: kho
// chưa đếm được thì không được coi là kho trống.
export function counted(total: number | null | undefined): number {
  if (total == null) throw new Error("The first page has no total");
  return total;
}
