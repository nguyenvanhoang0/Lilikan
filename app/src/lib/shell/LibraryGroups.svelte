<!-- Dải tab «Mục khác trong Thư viện» dưới Kệ Truyện (phiếu P-B62; B1 `.sh-tabbed`). Nhận danh sách qua props để
     màn mẫu dựng thử được mà không vào Thư viện thật. Không có tab nào thì không vẽ gì. Tab «Bản thảo» (P-B59) do
     trang Thư viện đưa vào, vì nó cần lệnh và số đếm mà màn đăng ký không có; luôn đứng đầu như B1. -->
<script module lang="ts">
  import type { FeatureView } from "./registry";
  // Vỏ giữ cùng danh sách màn suốt phiên. Mỗi bản mẫu có danh sách riêng.
  const choices = new WeakMap<
    readonly FeatureView[],
    {
      folder: string | null;
      id: string;
      // Chỗ cuộn của trang lúc rời từng tab (phiếu P-E79).
      tops: Record<string, number>;
    }
  >();
</script>

<script lang="ts">
  import { appCommands } from "../bridge/app-commands";
  import { tick, untrack, type Snippet } from "svelte";
  import { t } from "../i18n/translate";
  import Tabs from "../ui/basic/Tabs.svelte";
  import FirstPaintPanel from "./FirstPaintPanel.svelte";
  import { pageScroller } from "./scroll-pane";

  interface Props {
    views: readonly FeatureView[];
    // Nhãn đã dịch và nội dung của tab Bản thảo.
    drafts?: { label: string; panel: Snippet };
  }

  let { views, drafts }: Props = $props();

  // Dấu `:` không có trong id của màn đăng ký nên không trùng.
  const DRAFTS = "library:drafts";

  // Màn nằm trong tab không mở qua tuyến: không có tham số, và không có nơi để quay lại nên `onback` giữ nguyên
  // tab đang chọn (quyết định TL, duyệt vòng 1 #569).
  const params = new URLSearchParams();
  const stay = () => {};
  const tabs = $derived([
    ...(drafts ? [{ id: DRAFTS, label: drafts.label }] : []),
    ...views.map(({ id, titleKey }) => ({ id, label: t(titleKey) })),
  ]);
  const commands = appCommands();
  const folder = $derived(commands.vaultFolder());
  let selected = $derived.by(() => {
    const previous = choices.get(views);
    if (
      previous?.folder === folder &&
      tabs.some((tab) => tab.id === previous.id)
    )
      return previous.id;
    // Bản thảo luôn đứng đầu nếu có. Khi kho trống dùng tab đăng ký đầu tiên.
    return tabs[0]?.id ?? "";
  });
  // Tab đầu tự hiện ở kho trống chưa phải lựa chọn. Khi có bản thảo đầu tiên,
  // đường về từ vùng viết vẫn phải mở danh sách Bản thảo (P-B59).
  // Trang vẫn cuộn ở chỗ của tab cũ cho tới khi vẽ lại; tab đã xem thì về đúng chỗ lúc rời.
  let root = $state<HTMLElement>();
  let left = untrack(() => selected);
  let hold = $state(0);
  function remember(id: string) {
    const previous = choices.get(views);
    const tops = previous?.folder === folder ? previous.tops : {};
    choices.set(views, { folder, id, tops });
    if (!root) return;
    const pane = pageScroller(root);
    tops[left] = pane.scrollTop;
    hold = root.querySelector('[role="tabpanel"]')?.clientHeight ?? 0;
    left = id;
    const top = tops[id];
    if (top !== undefined) void tick().then(() => (pane.scrollTop = top));
  }
  $effect(() => {
    const previous = choices.get(views);
    if (
      previous &&
      (previous.folder !== folder ||
        !tabs.some((tab) => tab.id === previous.id))
    ) {
      choices.delete(views);
    }
  });
</script>

{#if tabs.length > 0}
  <div class="groups" bind:this={root}>
    <Tabs
      label={t("shell.library_groups.label")}
      {tabs}
      bind:selected
      onselect={remember}
    >
      {#snippet panel(selected)}
        {@const view = views.find(({ id }) => id === selected)}
        {#if selected === DRAFTS}
          {@render drafts?.panel()}
        {:else if view}
          {#key view}
            <FirstPaintPanel {hold}>
              <view.component {params} onback={stay} />
            </FirstPaintPanel>
          {/key}
        {/if}
      {/snippet}
    </Tabs>
  </div>
{/if}

<style>
  /* B1 `.sh-tab`: cao 44 px (32 + 12), đệm 14 px (12 + 2), cách nhau 2 px. */
  .groups :global([role="tablist"]) {
    gap: calc(var(--space-1) / 2);
  }

  .groups :global([role="tab"]) {
    min-block-size: calc(var(--control-height) + var(--space-3));
    padding-inline: calc(var(--space-3) + var(--space-1) / 2);
  }
</style>
