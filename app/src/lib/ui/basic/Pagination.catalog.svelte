<script lang="ts">
  import { t } from "../../i18n/translate";
  import Pagination from "./Pagination.svelte";

  let page = $state(1);
</script>

<Pagination
  label={t("ui.basic.pagination.catalog_label")}
  summary={t("ui.basic.pagination.catalog_summary", { page })}
  {page}
  pages={8}
  onchange={(next: number) => {
    page = next;
  }}
/>
