// Một ô tự lưu của trang soạn hồ sơ (phiếu P-E31): giữ chữ đang gõ tách khỏi bản đã lưu, để đọc lại hồ sơ không
// ghi đè ô còn chữ chưa lưu. Mọi kiểu trường đều quy về một chuỗi; nơi tạo ô biết cách đổi sang giá trị của lõi.
import { t } from "../../i18n/translate";

export interface CellProblem {
  readonly text: string;
  // Lỗi khi ghi thì gửi lại được; giá trị sai kiểu thì phải sửa chữ.
  readonly retry: boolean;
}

interface CellRules {
  // Câu báo khi chuỗi không đổi được sang giá trị.
  readonly check?: (value: string) => string | undefined;
  readonly send: (value: string, saved: string) => Promise<void>;
  readonly explain: (error: unknown) => string;
}

export class EditCell {
  value = $state("");
  saved = $state("");
  problem = $state.raw<CellProblem>();
  readonly #rules: CellRules;
  #running: Promise<boolean> | undefined;
  // Chữ của lượt lưu lỗi gần nhất.
  #failed: string | undefined;

  constructor(saved: string, rules: CellRules) {
    this.value = this.saved = saved;
    this.#rules = rules;
  }

  get dirty(): boolean {
    return this.value !== this.saved;
  }

  // Nhận bản vừa đọc từ kho.
  adopt(saved: string): void {
    if (!this.dirty) this.value = saved;
    this.saved = saved;
    // Lượt mất phản hồi hóa ra đã ghi rồi.
    if (!this.dirty) this.problem = undefined;
  }

  discard(): void {
    this.value = this.saved;
    this.#failed = undefined;
    this.problem = undefined;
  }

  // Rời ô: chữ vừa lỗi mà chưa sửa thì chờ tác giả bấm Thử lại, không tự gửi mỗi lần con trỏ đi qua.
  commit(): void {
    if (this.value !== this.#failed) void this.flush();
  }

  // Lưu tới khi ô không còn gì khác bản đã lưu. Trả `false` khi còn chữ chưa lưu được.
  flush(): Promise<boolean> {
    this.#running ??= this.#save().finally(() => (this.#running = undefined));
    return this.#running;
  }

  async #save(): Promise<boolean> {
    while (this.dirty) {
      // Ô chỉ còn khoảng trắng là ô trống.
      if (!this.value.trim()) this.value = "";
      const { value, saved } = this;
      if (value === saved) break;
      const invalid = value && this.#rules.check?.(value);
      if (invalid) {
        this.#failed = value;
        this.problem = { text: invalid, retry: false };
        return false;
      }
      try {
        await this.#rules.send(value, saved);
      } catch (error) {
        this.#failed = value;
        this.problem = { text: this.#rules.explain(error), retry: true };
        return false;
      }
      this.saved = value;
    }
    this.#failed = undefined;
    this.problem = undefined;
    return true;
  }
}

// Lõi giữ số dạng thập phân thường; quá 15 chữ số thì số đọc lại khác số đã gõ.
const MAX_DIGITS = 15;

export function numberProblem(text: string): string | undefined {
  const number = text.trim();
  // «1.500» là một nghìn rưỡi hay một phẩy rưỡi thì không đoán.
  if (
    !/^[+-]?\d+([.,]\d+)?$/.test(number) ||
    /^[+-]?[1-9]\d{0,2}[.,]\d{3}$/.test(number)
  )
    return t("wiki_edit.live.number_invalid");
  return number.replaceAll(/\D/g, "").length > MAX_DIGITS
    ? t("wiki_edit.live.number_long")
    : undefined;
}

export const parseNumber = (text: string): number =>
  Number(text.trim().replace(",", "."));

export const numberText = (value: number): string =>
  String(value).replace(".", ",");
