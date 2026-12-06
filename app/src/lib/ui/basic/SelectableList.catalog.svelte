<!-- Ví dụ catalog của SelectableList: danh sách Chương, một mục đang chọn, báo mục vừa mở. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import SelectableList from "./SelectableList.svelte";
  import type { ListItem } from "./types";

  // Tên Chương là dữ liệu của tác giả, không phải chữ giao diện.
  const items: readonly ListItem[] = [
    {
      id: "c11",
      lead: "11",
      label: "Lá thư gấp tư",
      meta: t("ui.basic.selectable_list.sample_draft_done"),
    },
    {
      id: "c12",
      lead: "12",
      label: "Cầu Bến Gió",
      meta: t("ui.basic.selectable_list.sample_writing"),
    },
    {
      id: "c13",
      lead: "13",
      label: "Nhà ngoại",
      meta: t("ui.basic.selectable_list.sample_not_started"),
    },
  ];

  let selected = $state<string | null>("c12");
  let opened = $state<string | null>(null);
  const openedName = $derived(
    items.find((item) => item.id === opened)?.label ?? null,
  );
</script>

<SelectableList
  label={t("ui.basic.selectable_list.sample_label")}
  {items}
  bind:selected
  onactivate={(id: string) => (opened = id)}
/>
<p class="opened" data-testid="list-opened">
  {#if openedName !== null}
    {t("ui.basic.selectable_list.sample_activated", { name: openedName })}
  {/if}
</p>

<style>
  .opened {
    min-block-size: var(--line-height-secondary);
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
