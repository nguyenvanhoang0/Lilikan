<!-- Nối trang Ý tưởng với kho mẫu (phiếu P-B68). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import type { DetailActions, TagActions } from "./actions";
  import { NO_FILTER } from "./ideas";
  import IdeasPage from "./IdeasPage.svelte";
  import {
    SAMPLE_PLACE,
    SAMPLE_SCOPES,
    SAMPLE_TARGETS,
    sampleStore,
  } from "./sample";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));

  const actions: DetailActions & TagActions = {
    onbody: (ideaId, body) => store.setBody(ideaId, body),
    onlinktag: (ideaId, tagId, linked) => store.linkTag(ideaId, tagId, linked),
    oncreatetag: (scopeId, name) => store.createTag(scopeId, name),
    onrenametag: (tagId, name) => store.renameTag(tagId, name),
    onremovetag: (tagId) => store.removeTag(tagId),
    onuse: (ideaId, useId, code) => store.setUse(ideaId, useId, code),
    onattach: (ideaId, target) => store.attach(ideaId, target),
    ondetach: (ideaId, useId) => store.detach(ideaId, useId),
    onrestoreuse: (useId) => store.restoreUse(useId),
    onopenuse: (use) =>
      showToast({
        message: t("ideas.sample.open_use", { target: use.target_label }),
      }),
    onignorename: (ideaId) => store.ignoreName(ideaId),
    onrestorename: (ideaId) => store.restoreName(ideaId),
    oncreateprofile: () => (globalThis.location.hash = "#/p/wiki-new-sample"),
  };
</script>

{#key situation}
  <IdeasPage
    ideas={store.ideas}
    tags={store.tags}
    scopes={SAMPLE_SCOPES}
    targets={SAMPLE_TARGETS}
    place={SAMPLE_PLACE}
    situation={store.situation}
    initialFilter={situation === "no_match"
      ? { ...NO_FILTER, query: "tuyết rơi" }
      : NO_FILTER}
    onrecover={() => store.recover()}
    {...actions}
  />
{/key}
