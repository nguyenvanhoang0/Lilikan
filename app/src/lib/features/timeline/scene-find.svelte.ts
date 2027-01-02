// Trạng thái của ô «Tìm cảnh» (phiếu P-F82). Gõ thì chỉ tới cảnh khớp đầu; Enter lần đầu đứng vào cảnh đó, các lần sau
// sang cảnh kế và quay vòng.
import { tick } from "svelte";
import { findScenes, needleOf } from "./scene-find";
import type { BoardScene } from "./timeline";

interface FindHost {
  // Các cảnh đang hiện, theo thứ tự trên màn.
  readonly shown: () => readonly BoardScene[];
  // Mọi cảnh của bảng, kể cả cảnh đang bị lọc.
  readonly all: () => readonly BoardScene[];
  // Dòng của một cảnh, và vùng cuộn chứa danh sách; thiếu khi màn chưa dựng.
  readonly row: (sceneId: string) => HTMLElement | null;
  readonly pane: () => Element | null;
}

export class SceneFind {
  readonly #host: FindHost;
  query = $state("");
  #at = $state<string | null>(null);
  // Chỗ cuộn trước khi tìm; null khi không đang tìm.
  #before: number | null = null;
  readonly #needle = $derived(needleOf(this.query));
  readonly hits = $derived.by(() =>
    findScenes(this.#host.shown(), this.#needle),
  );
  // Số cảnh khớp đang bị lọc mất.
  readonly hidden = $derived.by(
    () => findScenes(this.#host.all(), this.#needle).size - this.hits.size,
  );
  readonly active = $derived(this.#needle !== "");
  // Cảnh đã bấm Enter tới.
  readonly current = $derived(
    this.#at !== null && this.hits.has(this.#at) ? this.#at : null,
  );
  // Cảnh màn đang chỉ: cảnh đã tới, hoặc cảnh khớp đầu khi mới gõ.
  readonly standing = $derived(
    this.current ?? this.hits.keys().next().value ?? null,
  );

  constructor(host: FindHost) {
    this.#host = host;
  }

  // Chữ trong ô vừa đổi: tới cảnh khớp đầu, hoặc về chỗ cuộn cũ khi đã xóa hết chữ.
  async typed(): Promise<void> {
    if (!this.active) {
      this.#at = null;
      this.#goBack();
      return;
    }
    this.#before ??= this.#host.pane()?.scrollTop ?? null;
    await this.show(this.standing);
  }

  async next(): Promise<void> {
    const ids = [...this.hits.keys()];
    const index = this.current === null ? -1 : ids.indexOf(this.current);
    this.#at = ids[(index + 1) % ids.length] ?? null;
    await this.show(this.#at);
  }

  async show(id: string | null): Promise<void> {
    await tick();
    if (id !== null) this.#host.row(id)?.scrollIntoView({ block: "center" });
  }

  // Đang chỉ một cảnh thì focus vào cảnh đó và giữ nguyên chỗ của nó trên màn; không thì về chỗ cuộn cũ.
  async close(): Promise<void> {
    const id = this.standing;
    const rowOf = () => (id === null ? null : this.#host.row(id));
    const top = rowOf()?.getBoundingClientRect().top;
    this.query = "";
    this.#at = null;
    await tick();
    const row = rowOf();
    const pane = this.#host.pane();
    if (!row || !pane || top === undefined) {
      this.#goBack();
      return;
    }
    this.#before = null;
    pane.scrollTop += row.getBoundingClientRect().top - top;
    (row.querySelector<HTMLElement>("[data-open]") ?? row).focus({
      preventScroll: true,
    });
  }

  #goBack(): void {
    const pane = this.#host.pane();
    if (pane && this.#before !== null) pane.scrollTop = this.#before;
    this.#before = null;
  }
}
