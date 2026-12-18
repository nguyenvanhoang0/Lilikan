<script lang="ts">
  import { t } from "../../i18n/translate";
  import SegmentedControl from "./SegmentedControl.svelte";

  let value = $state<"basic" | "advanced">("basic");
</script>

<SegmentedControl
  label={t("search.level.label")}
  options={[
    { value: "basic", label: t("search.level.basic") },
    { value: "advanced", label: t("search.level.advanced") },
  ]}
  {value}
  onchange={(next: "basic" | "advanced") => {
    value = next;
  }}
/>
