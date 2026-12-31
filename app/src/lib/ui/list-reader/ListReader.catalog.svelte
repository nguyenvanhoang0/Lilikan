<!-- Ví dụ catalog của khung «Danh sách và trang đọc» (phiếu P-F73): mục lục một Truyện, đủ tình huống của hai nửa. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../basic/Button.svelte";
  import Dropdown from "../overlay/Dropdown.svelte";
  import type { ListGroup } from "./layout";
  import ListReader from "./ListReader.svelte";

  const SITUATIONS = [
    "normal",
    "many",
    "loading",
    "list_error",
    "page_error",
    "empty",
  ] as const;
  type Situation = (typeof SITUATIONS)[number];

  interface Chapter {
    readonly id: string;
    readonly number: number;
    readonly name: string;
    readonly words: number;
  }

  // Tên Quyển, tên Chương là dữ liệu của tác giả, không phải chữ giao diện.
  const VOLUMES = ["Con nước lớn", "Bến Gió", "Mùa khô"];
  const NAMES = ["Lá thư gấp tư", "Cầu Bến Gió", "Con nước ròng", "Nhà ngoại"];
  const LAST_LINE = "Nước dâng tới bậc thứ ba thì ông lái đò dừng tay chèo.";
  const DOTS = ["done", "active", "planned", "none"] as const;
  const DOT_KEYS = {
    done: "ui.basic.selectable_list.sample_draft_done",
    active: "ui.basic.selectable_list.sample_writing",
    planned: "ui.basic.selectable_list.sample_not_started",
    none: "ui.basic.selectable_list.sample_not_started",
  };

  const chaptersOf = (count: number): readonly Chapter[] =>
    Array.from({ length: count }, (_, index) => ({
      id: `c${String(index + 1)}`,
      number: index + 1,
      name: NAMES[index % NAMES.length] ?? "",
      words: 1200 + ((index * 37) % 900),
    }));

  let situation = $state<Situation>("normal");
  let gone = $state.raw<readonly string[]>([]);
  let opened = $state<Chapter | null>(null);

  const chapters = $derived(
    situation === "empty" ? [] : chaptersOf(situation === "many" ? 3000 : 90),
  );
  const groups = $derived.by((): readonly ListGroup<Chapter>[] => {
    const size = Math.ceil(chapters.length / VOLUMES.length);
    return VOLUMES.map((label, index) => ({
      id: `v${String(index + 1)}`,
      label,
      items: chapters
        .slice(index * size, (index + 1) * size)
        .filter(({ id }) => !gone.includes(id)),
    }));
  });

  // Chương 2 đọc lâu hơn các Chương khác, để thấy trang đọc báo «Đang tải…» và bỏ kết quả về trễ.
  async function readLastLine({ number }: Chapter): Promise<string> {
    const wait = number === 2 ? 1000 : 20;
    await new Promise((resolve) => globalThis.setTimeout(resolve, wait));
    if (situation === "page_error") throw new Error("sample read failed");
    return LAST_LINE;
  }

  function choose(value: string): void {
    situation = SITUATIONS.find((name) => name === value) ?? "normal";
  }
</script>

<Dropdown
  label={t("ui.list_reader.sample_situation")}
  options={SITUATIONS.map((value) => ({
    value,
    label: t(`ui.list_reader.sample_situation.${value}`),
  }))}
  value={situation}
  onchange={choose}
/>
{#key situation}
  <ListReader
    view={`catalog:${situation}`}
    label={t("ui.list_reader.sample_label")}
    {groups}
    row={({ number, name, words }: Chapter) => {
      const kind = DOTS[number % DOTS.length] ?? "none";
      return {
        number: String(number),
        name,
        fact: t("ui.list_reader.sample_count", { count: words }),
        dot: { kind, label: t(DOT_KEYS[kind]) },
      };
    }}
    rowHeight={38}
    onprimary={(chapter: Chapter) => (opened = chapter)}
    filter={({ name, number }: Chapter, query: string) =>
      foldVi(`${String(number)} ${name}`).includes(foldVi(query))}
    loading={situation === "loading"}
    error={situation === "list_error" ? new Error("sample") : undefined}
    onretry={() => choose("normal")}
    load={readLastLine}
    title={({ name }: Chapter) => name}
  >
    {#snippet tools()}
      <Button label={t("ui.list_reader.sample_add")} />
    {/snippet}
    {#snippet empty()}
      <p>{t("ui.list_reader.sample_empty")}</p>
    {/snippet}
    {#snippet readerHead(chapter: Chapter)}
      <span class="about">{chapter.number}</span>
      <Button
        label={t("ui.list_reader.sample_gone")}
        onclick={() => (gone = [...gone, chapter.id])}
      />
      <Button
        label={t("ui.list_reader.sample_open")}
        variant="primary"
        onclick={() => (opened = chapter)}
      />
    {/snippet}
    {#snippet reader(chapter: Chapter, line: string)}
      <p>{line}</p>
      <p>{t("ui.list_reader.sample_count", { count: chapter.words })}</p>
    {/snippet}
  </ListReader>
{/key}
<p class="opened" data-testid="reader-opened">
  {#if opened}
    {t("ui.list_reader.sample_opened", { name: opened.number })}
  {/if}
</p>

<style>
  .about {
    flex: 1;
  }

  .opened {
    min-block-size: var(--line-height-secondary);
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
