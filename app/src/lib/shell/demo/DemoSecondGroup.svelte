<!-- Nội dung một nhóm mẫu của `demo-library`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import type { FeatureViewProps } from "../registry";

  let { onback }: FeatureViewProps = $props();
</script>

<p>{t("demo.library.second_text")}</p>
<Button label={t("demo.library.leave_group")} onclick={onback} />
