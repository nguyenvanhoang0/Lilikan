<!-- Nối Bộ công cụ với cấu hình mẫu (phiếu P-B84): `#/p/toolset`, `?scope=volume`, `?scope=new-story`,
     `?focus=<mô-đun>`, `?case=stale`. -->
<script lang="ts" module>
  import {
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import { SAMPLE_SETTINGS } from "./sample";
  import type { ToolsetSettings } from "./toolset";

  // Giữ ở mức mô-đun để rời màn rồi quay lại vẫn còn; tải lại trang thì về như đầu.
  let settings = $state.raw<ToolsetSettings>(SAMPLE_SETTINGS);
  let undoable: ToastRequest | undefined;
</script>

<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import {
    CATALOG,
    SAMPLE_STORY_TITLE,
    SAMPLE_VOLUMES,
    SAMPLE_WIKI_PROFILES,
    withOutsideChange,
  } from "./sample";
  import { NEW_STORY_SCOPE, STORY_SCOPE, type ToolScope } from "./toolset";
  import ToolsetPage from "./ToolsetPage.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const requested = $derived(params.get("scope"));
  let scope = $derived<ToolScope>(
    requested === NEW_STORY_SCOPE
      ? NEW_STORY_SCOPE
      : ((requested === "volume" ? SAMPLE_VOLUMES[0]?.id : undefined) ??
          STORY_SCOPE),
  );
  // Lối «Xem cách bật gắn cảnh…» của cột Timeline là lối duy nhất mở đúng dòng Timeline (A22 §7).
  const fromScene = $derived(params.get("focus") === "m04_tl");
  const backTo = $derived.by(() => {
    if (scope === NEW_STORY_SCOPE) return t("toolset.page.back_settings");
    return fromScene ? t("toolset.page.back_timeline") : SAMPLE_STORY_TITLE;
  });
  let stale = $derived(params.get("case") === "stale");

  // Kho chuyển sang chỉ đọc khi thông báo còn trên màn: Hoàn tác cũng là một lần ghi nên phải gỡ.
  $effect(() => {
    if (undoable && ["read_only", "busy", "locked"].includes(situation))
      dismissToast(undoable);
  });

  function apply(next: ToolsetSettings, title: string): void {
    const previous = settings;
    settings = next;
    undoable = showToast({
      message: t("toolset.toast.done", { title }),
      onundo: () => {
        settings = previous;
        showToast({ message: t("toolset.toast.undone", { title }) });
      },
    });
  }

  function reload(): void {
    settings = withOutsideChange(settings);
    stale = false;
  }
</script>

<ToolsetPage
  catalog={CATALOG}
  {settings}
  {scope}
  storyTitle={SAMPLE_STORY_TITLE}
  volumes={SAMPLE_VOLUMES}
  wikiProfiles={SAMPLE_WIKI_PROFILES}
  {situation}
  {stale}
  focusModule={params.get("focus")}
  {fromScene}
  {backTo}
  onscope={(next: ToolScope) => (scope = next)}
  onreload={reload}
  onapply={apply}
  {onback}
/>
