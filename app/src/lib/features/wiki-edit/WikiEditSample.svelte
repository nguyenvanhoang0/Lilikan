<!-- Màn `wiki-edit-sample?profile=<id>&section=<mã mục>`: nối trang soạn với dữ liệu mẫu. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { BOAT, EMPTY_BOAT, SAMPLE_REDIRECTS } from "./sample";
  import { findProfile } from "./sample-store";
  import SampleEditor from "./SampleEditor.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const id = $derived.by(() => {
    if (situation === "first") return EMPTY_BOAT;
    const asked = params.get("profile") ?? BOAT;
    return SAMPLE_REDIRECTS.get(asked) ?? asked;
  });
  const profile = $derived(findProfile(id));
  const section = $derived(params.get("section") ?? undefined);
</script>

{#if profile}
  <!-- Editor và các hộp giữ trạng thái riêng của một hồ sơ, nên đổi hồ sơ, tình huống hay mục cần mở thì dựng lại. -->
  {#key `${id} ${situation} ${section}`}
    <SampleEditor {profile} {situation} startSection={section} />
  {/key}
{:else}
  <p class="missing" role="status">{t("wiki_edit.not_found")}</p>
{/if}

<style>
  .missing {
    padding: var(--space-6);
    color: var(--color-text-muted);
  }
</style>
