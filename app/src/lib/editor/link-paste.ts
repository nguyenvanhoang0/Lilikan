// Dán liên kết từ Word hay trình duyệt (phiếu P-F88, ca 12): kiểu của liên kết mang sẵn gạch chân, mà tác giả không đặt.
// Trình soạn chép luật của khối `<style>` vào từng thẻ rồi mới đọc, nên phải chặn trên thẻ chứ không chỉ gỡ thuộc
// tính. Thẻ `<u>` là gạch chân tác giả tự đặt nên giữ.
const LINKED = "a[href], a[href] *, .MsoHyperlink, .MsoHyperlinkFollowed";

export function dropLinkUnderline(html: string, document: Document): string {
  if (!/<a\s/i.test(html) || !/text-decoration/i.test(html)) return html;
  const template = document.createElement("template");
  template.innerHTML = html;
  for (const element of template.content.querySelectorAll<HTMLElement>(
    LINKED,
  )) {
    const struck = element.style.textDecoration.includes("line-through");
    // Có `important` thì luật chép vào sau không đè được.
    element.style.setProperty(
      "text-decoration",
      struck ? "line-through" : "none",
      "important",
    );
  }
  return template.innerHTML;
}
