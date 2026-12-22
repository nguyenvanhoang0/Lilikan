<!-- Nội dung một nhóm mẫu của `demo-library`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../registry";
  import { viewState } from "../view-state";
  import ViewStateNotice from "../ViewStateNotice.svelte";

  let { params }: FeatureViewProps = $props();
</script>

<ViewStateNotice state={viewState(params)} />
<p>{t("demo.library.second_text")}</p>
