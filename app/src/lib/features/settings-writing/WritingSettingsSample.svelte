<!-- Nối nhóm Soạn thảo với kho mẫu (phiếu P-B78). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { WritingChoices } from "./choices";
  import { changeMessage } from "./labels";
  import {
    applyChange,
    LIST_CODES,
    libraryView,
    referenceCount,
    type ListChange,
    type ListCode,
  } from "./lists";
  import { SAMPLE_NO_MATCH_QUERY } from "./sample";
  import { sampleStore } from "./sample-store";
  import WritingSettings from "./WritingSettings.svelte";

  let { params }: FeatureViewProps = $props();

  const state = $derived(viewState(params));
  const store = $derived(sampleStore(state));
  const lists = $derived(libraryView(store.lists));
  const list = $derived(LIST_CODES.find((code) => code === params.get("list")));

  function change(code: ListCode, request: ListChange): void {
    const target = store;
    const before = target.lists;
    const message = changeMessage(lists[code], code, request);
    target.setLists(
      applyChange(before, null, code, request, () =>
        globalThis.crypto.randomUUID(),
      ),
    );
    showToast({ message, onundo: () => target.setLists(before) });
  }

  const notConnected = () =>
    showToast({ message: t("settings_writing.sample.not_connected") });
</script>

<div class="notice"><ViewStateNotice {state} /></div>
{#key params}
  <WritingSettings
    choices={store.choices}
    {lists}
    references={referenceCount(store.lists)}
    disabled={state === "read_only" || state === "locked"}
    initialList={list}
    initialQuery={state === "no_match" ? SAMPLE_NO_MATCH_QUERY : ""}
    focusId={params.get("focus")}
    onchoices={(choices: WritingChoices) => store.setChoices(choices)}
    onchange={change}
    onroles={notConnected}
    onkit={notConnected}
  />
{/key}

<style>
  .notice:not(:empty) {
    margin-block-end: var(--space-3);
  }
</style>
