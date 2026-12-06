<!-- Ví dụ catalog của Tabs: ba tab, một tab nhãn dài bị cắt có chú giải đủ tên. Đóng tab đang chọn
     bằng nút (focus ở ngoài Tabs) hoặc phím Delete trên tab (focus ở trong Tabs) để xem Tabs tự chọn
     tab kề và dòng dưới cùng hiện ID mà bên gọi nhận qua bind:selected. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "./Button.svelte";
  import Tabs from "./Tabs.svelte";
  import type { TabItem } from "./types";

  let tabs = $state<TabItem[]>([
    { id: "chapter", label: t("ui.basic.tabs.sample_chapter") },
    { id: "wiki", label: t("ui.basic.tabs.sample_wiki") },
    { id: "long", label: t("ui.basic.tabs.sample_long") },
  ]);
  let selected = $state("chapter");
  let host: HTMLDivElement;

  const bodies: Readonly<Record<string, string>> = {
    chapter: t("ui.basic.tabs.sample_chapter_body"),
    wiki: t("ui.basic.tabs.sample_wiki_body"),
    long: t("ui.basic.tabs.sample_long_body"),
  };

  function closeSelected() {
    tabs = tabs.filter((tab) => tab.id !== selected);
  }

  // Chỉ ở catalog: Delete trên một tab đóng tab đang chọn, như lệnh đóng tab của vỏ.
  function handleKeydown(event: KeyboardEvent) {
    const target = event.target;
    if (
      event.key === "Delete" &&
      target instanceof HTMLElement &&
      target.getAttribute("role") === "tab" &&
      host.contains(target)
    ) {
      event.preventDefault();
      closeSelected();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div bind:this={host}>
  <Tabs label={t("ui.basic.tabs.sample_label")} {tabs} bind:selected>
    {#snippet panel(id: string)}
      <p class="body">{bodies[id]}</p>
    {/snippet}
  </Tabs>
  <div class="controls">
    <Button
      label={t("ui.basic.tabs.sample_close")}
      disabled={tabs.length === 0}
      onclick={closeSelected}
    />
    <p class="selected" data-testid="tabs-selected">
      {t("ui.basic.tabs.sample_selected", { id: selected })}
    </p>
  </div>
</div>

<style>
  .body {
    margin: 0;
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .selected {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
</style>
