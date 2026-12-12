<script lang="ts">
  import { t } from "../lib/i18n/translate";
</script>

<div class="opening" role="status">
  <span class="mark" aria-hidden="true">L<i></i></span>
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
    position: relative;
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-6) + var(--space-5));
    aspect-ratio: 1;
    border-radius: var(--space-4);
    background: var(--color-rail);
    color: var(--color-rail-text);
    font: var(--font-weight-medium) calc(var(--space-6) + var(--space-1)) / 1
      var(--font-writing);
  }

  .mark i {
    position: absolute;
    inset-inline-end: var(--space-4);
    inset-block-end: var(--space-3);
    inline-size: var(--space-2);
    aspect-ratio: 1;
    border-radius: var(--radius-pill);
    background: var(--color-warm);
  }
</style>
