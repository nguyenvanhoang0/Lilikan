<!-- Ví dụ catalog của Tabs: ba tab, một tab nhãn dài bị cắt có chú giải đủ tên. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Tabs from "./Tabs.svelte";
  import type { TabItem } from "./types";

  const tabs: readonly TabItem[] = [
    { id: "chapter", label: t("ui.basic.tabs.sample_chapter") },
    { id: "wiki", label: t("ui.basic.tabs.sample_wiki") },
    { id: "long", label: t("ui.basic.tabs.sample_long") },
  ];

  const bodies: Readonly<Record<string, string>> = {
    chapter: t("ui.basic.tabs.sample_chapter_body"),
    wiki: t("ui.basic.tabs.sample_wiki_body"),
    long: t("ui.basic.tabs.sample_long_body"),
  };
</script>

<Tabs label={t("ui.basic.tabs.sample_label")} {tabs}>
  {#snippet panel(id: string)}
    <p class="body">{bodies[id]}</p>
  {/snippet}
</Tabs>

<style>
  .body {
    margin: 0;
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }
</style>
