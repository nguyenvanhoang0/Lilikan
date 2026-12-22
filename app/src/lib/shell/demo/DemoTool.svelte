<!-- Màn mẫu `place: "tool"`: thử thông báo ngắn trong cột công cụ. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import type { FeatureViewProps } from "../registry";
  import { showToast } from "../toast";
  import { viewState } from "../view-state";
  import ViewStateNotice from "../ViewStateNotice.svelte";

  let { params, onback }: FeatureViewProps = $props();

  let undone = 0;

  function undo() {
    undone += 1;
    showToast({ message: t("demo.tool.undone", { count: undone }) });
  }
</script>

<div class="demo">
  <ViewStateNotice state={viewState(params)} />
  <Button label={t("demo.back")} onclick={onback} />
  <Button
    label={t("demo.tool.show_archived")}
    onclick={() =>
      showToast({
        message: t("demo.tool.archived"),
        onundo: undo,
        onview: () => {},
      })}
  />
  <Button
    label={t("demo.tool.show_saved")}
    onclick={() => showToast({ message: t("demo.tool.saved") })}
  />
</div>

<style>
  .demo {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
  }
</style>
