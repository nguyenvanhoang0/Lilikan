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
  import type { LibraryArrival } from "./library-arrival";
  import { isFocusIdle, pageScroller } from "./scroll-pane";
  import { showsReadOnly } from "./shown-notice";

  interface Props {
    views: readonly FeatureView[];
    // Nhãn đã dịch, số bản thảo và nội dung của tab Bản thảo; số `null` là chưa đọc xong.
    drafts?: { label: string; count: number | null; panel: Snippet };
    // Số hàng của từng màn theo `id`; vắng hoặc `null` thì tab không hiện số.
    counts?: Readonly<Record<string, number | null>>;
    // `false`: số bản thảo và số hàng còn là của lần trước hoặc chưa đọc xong, nên tab tự mở còn đổi được (P-E79).
    settled?: boolean;
    arrival?: LibraryArrival | undefined;
    // Tác giả vừa đổi tab; `null` là tab Bản thảo, tab không có địa chỉ riêng.
    onchoose?: (id: string | null) => void;
    // Trang chứa dải tab đang hiện dải «chỉ đọc»: các tab không hiện lại.
    readOnly?: boolean;
  }

  let {
    views,
    drafts,
    counts = {},
    settled = true,
    arrival,
    onchoose,
    readOnly = false,
  }: Props = $props();
  showsReadOnly(() => readOnly);

  // Dấu `:` không có trong id của màn đăng ký nên không trùng.
  const DRAFTS = "library:drafts";
  // Màn chỉ có tham số khi địa chỉ mở nó. Không có nơi để quay lại nên `onback` giữ nguyên tab đang chọn (quyết định
  // TL, duyệt vòng 1 #569).
  const NO_PARAMS = new URLSearchParams();
  const stay = () => {};
  // B1, tab Bản thảo; các tab khác có `iconPath` ở nơi đăng ký.
  const DRAFTS_ICON = "M7 3h8l4 4v14H7ZM15 3v4h4M10 12h6M10 16h6";
  const withCount = (count: number | null | undefined) =>
    count == null ? {} : { count };
  const tabs = $derived([
    ...(drafts
      ? [
          {
            id: DRAFTS,
            label: drafts.label,
            iconPath: DRAFTS_ICON,
            ...withCount(drafts.count),
          },
        ]
      : []),
    ...views.map(({ id, titleKey, iconPath }) => ({
      id,
      label: t(titleKey),
      ...(iconPath && { iconPath }),
      ...withCount(counts[id]),
    })),
  ]);
  const commands = appCommands();
  const folder = $derived(commands.vaultFolder());
  // Tab tự mở của lần dựng này. Giữ nguyên khi số đếm đổi, để nội dung đang xem không bị thay dưới tay tác giả.
  let opening: { folder: string | null; id: string } | null = null;
  let host = $state<HTMLElement>();
  // Không tính là lựa chọn của tác giả: về lại Thư viện vẫn gặp tab đã chọn. Tác giả chọn tab khác thì vỏ bỏ nó.
  const arrived = $derived(
    arrival && tabs.some(({ id }) => id === arrival.params.get("tab"))
      ? arrival
      : undefined,
  );
  let selected = $derived.by(() => {
    const addressed = arrived?.params.get("tab");
    if (addressed) return addressed;
    const kept = [choices.get(views), opening].find(
      (choice) =>
        choice?.folder === folder && tabs.some((tab) => tab.id === choice.id),
    );
    if (kept) return kept.id;
    // Chưa có bản thảo thì mở tab đầu tiên có nội dung (MD-186); không tab nào có thì tab đầu.
    const id =
      (drafts && drafts.count !== 0
        ? DRAFTS
        : views.find((view) => (counts[view.id] ?? 0) > 0)?.id) ??
      tabs[0]?.id ??
      "";
    if (settled) opening = { folder, id };
    return id;
  });
  // Trang vẫn cuộn ở chỗ của tab cũ cho tới khi vẽ lại; tab đã xem thì về đúng chỗ lúc rời. Theo tab đang vẽ, vì tab
  // tự mở có thể đổi mà không qua `remember`.
  let left = "";
  $effect(() => {
    left = selected;
  });
  let hold = $state(0);

  // Tab tự mở chưa phải lựa chọn. Khi có bản thảo đầu tiên, đường về từ vùng viết vẫn phải mở danh sách Bản thảo
  // (P-B59).
  function remember(id: string) {
    onchoose?.(id === DRAFTS ? null : id);
    const previous = choices.get(views);
    const tops = previous?.folder === folder ? previous.tops : {};
    choices.set(views, { folder, id, tops });
    if (!host) return;
    const pane = pageScroller(host);
    tops[left] = pane.scrollTop;
    hold = host.querySelector('[role="tabpanel"]')?.clientHeight ?? 0;
    const top = tops[id];
    if (top !== undefined) void tick().then(() => (pane.scrollTop = top));
  }

  const openTab = () =>
    host?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]');

  // Mở một tab từ chỗ khác của trang và đưa focus tới nó.
  export async function open(id: string) {
    selected = id;
    remember(id);
    await tick();
    openTab()?.focus();
  }

  // Địa chỉ vừa mở một tab: dải tab nằm dưới Kệ nên phải cuộn tới, trước khi màn con đọc xong và tự cuộn tới mục của
  // nó. Lúc này nội dung tab còn trống, nên giữ sẵn một khung nhìn thì dải mới lên được tới đỉnh.
  async function arrive() {
    if (!host) return;
    hold = pageScroller(host).clientHeight;
    await tick();
    // Màn con đã đặt focus, như hàng vừa rời ở Wiki, thì chỗ đó đúng hơn.
    if (!host || !isFocusIdle(host.ownerDocument)) return;
    host.scrollIntoView({ block: "start" });
    openTab()?.focus({ preventScroll: true });
  }

  $effect(() => {
    if (arrived?.fresh) untrack(() => void arrive());
  });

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
  <div class="groups" bind:this={host}>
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
          <!-- Địa chỉ mở lại đúng tab đang xem, với mục khác, thì dựng lại màn để nó đọc từ đầu. -->
          {#key arrived ?? view}
            <FirstPaintPanel {hold}>
              <view.component
                params={arrived?.params ?? NO_PARAMS}
                onback={stay}
              />
            </FirstPaintPanel>
          {/key}
        {/if}
      {/snippet}
    </Tabs>
  </div>
{/if}

<style>
  .groups {
    --tab-height: calc(var(--control-height) + var(--space-3));
  }

  /* B1 `.sh-tab`: cao 44 px (32 + 12), đệm 14 px (12 + 2), cách nhau 2 px. Dính ở đỉnh vùng cuộn, tức ngay dưới dải
     khung, để đổi được tab khi đã cuộn xuống cuối. */
  .groups :global(.tabs > [role="tablist"]) {
    position: sticky;
    z-index: 1;
    inset-block-start: 0;
    gap: calc(var(--space-1) / 2);
    background: var(--color-bg);
  }

  .groups :global(.tabs > [role="tablist"] > [role="tab"]) {
    min-block-size: var(--tab-height);
    padding-inline: calc(var(--space-3) + var(--space-1) / 2);
  }

  /* Phần tử nhận focus trong nội dung không nằm khuất sau dải tab dính, tính cả viền của dải và vòng focus (dày bằng
     khoảng hở của nó). */
  .groups :global([role="tabpanel"] *) {
    scroll-margin-block-start: calc(
      var(--tab-height) + var(--border-width) + 2 * var(--focus-ring-width)
    );
  }

  /* Lưu trữ đứng cuối, sau một vạch ngăn. */
  .groups :global([role="tab"][id$="-tab-archive"]:not(:first-child)) {
    margin-inline-start: var(--space-3);
    border-inline-start: var(--border-width) solid var(--color-line);
  }
</style>
