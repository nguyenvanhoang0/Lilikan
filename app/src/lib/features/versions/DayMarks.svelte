<!--
  Nhóm «24 giờ qua» trong «Các mốc» của một phiên bản (phiếu P-E95): bản sau cùng của mỗi 10 phút có viết, và dòng
  «Vài phút gần nhất» cho các lần tự lưu cuối. Số tiếng không có sẵn trong kho nên đọc lần lượt từng mốc đang thấy.
-->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import type { RevisionInfo } from "../../types/gen/RevisionInfo";
  import type { VerListRes } from "../../types/gen/VerListRes";
  import { revisionName, wordGap } from "./labels";
  import { dayMarks, type DayMarkActions } from "../../workspace/version-book";

  interface Props {
    list: VerListRes;
    version: DocVersionInfo;
    gone: ReadonlySet<string>;
    // Các dòng đang mở, dùng chung với «Các mốc».
    expanded: SvelteSet<string>;
    actions: DayMarkActions;
  }

  let { list, version, gone, expanded, actions }: Props = $props();

  const id = $derived(version.version_id);
  const groupKey = $derived(`${id}:day`);
  const savesKey = $derived(`${id}:saves`);
  const marks = $derived(dayMarks(list, id));
  const workingId = $derived(list.working_revision_id);

  // Mốc đang nằm trong phần thấy được của cột.
  const visible = new SvelteSet<string>();
  // Mốc đọc lỗi: để trống số tiếng, không đọc lại mãi.
  const failed = new SvelteSet<string>();
  // Bản đang viết được đọc lại một lần: thiếu số của nó thì không hàng nào có số chênh.
  let retried: string | undefined;
  let reading = $state(false);
  // Giữ số cũ của bản đang viết trong lúc đọc bản vừa lưu, để hàng không nháy sau mỗi lần tự lưu.
  let workingWords = $state<number>();

  $effect(() => {
    const words = actions.words.get(workingId);
    if (words !== undefined) workingWords = words;
  });

  $effect(() => {
    if (reading || visible.size === 0) return;
    const shown = [...marks.points, ...marks.saves].map(
      (item) => item.revision_id,
    );
    const next = [workingId, ...shown.filter((item) => visible.has(item))].find(
      (item) =>
        !actions.words.has(item) && !failed.has(item) && !gone.has(item),
    );
    if (next === undefined) return;
    reading = true;
    const retry = next === workingId && retried !== next;
    void actions
      .count(next)
      .catch(() => {
        if (retry) retried = next;
        else failed.add(next);
      })
      .finally(() => (reading = false));
  });

  // Hàng gỡ khi đóng nhóm, nên đóng nhóm là thôi đọc.
  const watch = (revisionId: string) => (row: Element) => {
    const observer = new IntersectionObserver((entries) => {
      if (entries.at(-1)?.isIntersecting) visible.add(revisionId);
      else visible.delete(revisionId);
    });
    observer.observe(row);
    return () => {
      observer.disconnect();
      visible.delete(revisionId);
    };
  };

  const toggle = (key: string) =>
    expanded.has(key) ? expanded.delete(key) : expanded.add(key);
</script>

{#snippet heading(key: string, label: string)}
  <button
    type="button"
    aria-expanded={expanded.has(key)}
    onclick={() => toggle(key)}
  >
    <span aria-hidden="true">{expanded.has(key) ? "▾" : "▸"}</span>
    {label}
  </button>
{/snippet}

{#snippet rows(items: readonly RevisionInfo[], group: "day" | "save")}
  <ul>
    {#each items as item (item.revision_id)}
      {@const name = revisionName(version, item, group === "save")}
      {@const words = actions.words.get(item.revision_id)}
      {@const command = `${group}-${item.revision_id}`}
      <li data-command={command} {@attach watch(item.revision_id)}>
        <button
          type="button"
          aria-label={t("versions.marks.open", { name })}
          onclick={() => actions.open(item, name, command)}
        >
          {name}
        </button>
        {#if words !== undefined && workingWords !== undefined}
          <small>{wordGap(words - workingWords)}</small>
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<div class="day" data-day-marks>
  {@render heading(groupKey, t("versions.day.title"))}
  {#if expanded.has(groupKey)}
    <div class="body">
      <p>{t("versions.day.note")}</p>
      {#if marks.saves.length > 0}
        {@render heading(
          savesKey,
          t("versions.day.saves", { count: marks.saves.length }),
        )}
        {#if expanded.has(savesKey)}{@render rows(marks.saves, "save")}{/if}
      {/if}
      {@render rows(marks.points, "day")}
    </div>
  {/if}
</div>

<style>
  .day,
  .body {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    padding-inline-start: var(--space-4);
  }

  p,
  small {
    margin: 0;
    padding-inline: var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ul:not(:last-child) {
    padding-inline-start: var(--space-4);
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
  }

  button {
    min-block-size: 24px;
    padding: 0 var(--space-1);
    border: 0;
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    text-align: start;
    cursor: pointer;
  }

  button:hover {
    background: var(--color-selected);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
