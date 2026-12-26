<script lang="ts">
  import { t } from "../lib/i18n/translate";
  import LogoMark from "./LogoMark.svelte";
</script>

<div class="opening" role="status">
  <span class="mark" aria-hidden="true"><LogoMark size={40} /></span>
  <p>{t("incident.opening.status")}</p>
</div>

<style>
  .opening {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: var(--space-4);
    color: var(--color-text-muted);
    font: var(--font-size-body) / var(--line-height-body) var(--font-ui);
  }

  .opening p {
    margin: 0;
  }

  .mark {
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-6) + var(--space-5));
    aspect-ratio: 1;
    border-radius: var(--space-4);
    background: var(--color-logo-tile);
    color: var(--color-logo-text);
  }
</style>
