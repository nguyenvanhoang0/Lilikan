<!-- Danh mục `#/p` (phiếu P-B62): mọi màn đã đăng ký, theo nơi màn sẽ nằm. Chỉ có ở bản dev trên trình duyệt. -->
<script lang="ts">
  import { t } from "../i18n/translate";
  import { featureViews, type FeaturePlace } from "./registry";

  interface Props {
    viewHref: (id: string) => string;
  }

  let { viewHref }: Props = $props();

  const PLACES: readonly FeaturePlace[] = [
    "page",
    "library",
    "story",
    "tab",
    "tool",
    "settings",
  ];
  const groups = PLACES.map((place) => ({
    place,
    views: featureViews(place),
  })).filter(({ views }) => views.length > 0);
</script>

<section class="list">
  <h1>{t("shell.preview.title")}</h1>
  {#each groups as { place, views } (place)}
    <section aria-labelledby={`feature-list-${place}`}>
      <h2 id={`feature-list-${place}`}>{t(`shell.preview.place.${place}`)}</h2>
      <ul>
        {#each views as { id, titleKey } (id)}
          <li>
            <a href={viewHref(id)}>{t(titleKey)}</a>
            <code>{id}</code>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</section>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  h1,
  h2 {
    margin: 0;
  }

  h1 {
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
  }

  h2 {
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
  }

  a {
    color: var(--color-accent);
  }

  code {
    margin-inline-start: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }
</style>
