<!-- Vỏ app (phiếu P-B03): thanh điều hướng và vùng trang theo tuyến hash. Dữ liệu đọc qua `LibraryAdapter`;
     P-B03 dùng adapter mẫu, P-B05 thay bằng adapter thật cùng kiểu. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../lib/i18n/translate";
  import LibraryPage from "../lib/features/library/LibraryPage.svelte";
  import type { ShelfReturn } from "../lib/features/library/page-size";
  import StoryPage from "../lib/features/library/StoryPage.svelte";
  import VolumePage from "../lib/features/library/VolumePage.svelte";
  import type { LibraryAdapter } from "../lib/samples";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import type { VolumeId } from "../lib/types/gen/VolumeId";
  import Navbar from "./Navbar.svelte";
  import { parseRoute, routeHref, type Route } from "./router";
  import VaultStatusPage from "./VaultStatusPage.svelte";

  interface Props {
    library: LibraryAdapter;
    // `location.hash` lúc mở app; sau đó tuyến đổi theo sự kiện hashchange.
    initialHash: string;
  }

  let { library, initialHash }: Props = $props();

  let route = $state<Route>(parseRoute(untrack(() => initialHash)));
  // Trang và cỡ trang của Thư viện giữ ở vỏ: quay lại từ Truyện về đúng trang (16 §2).
  let shelfPage = $state(1);
  let shelfPageSize = $state<number | null>(null);
  let shelfReturn = $state<ShelfReturn | null>(null);

  const libraryHref = routeHref({ page: "library" });
  const inLibrary = $derived(
    route.page === "library" ||
      route.page === "story" ||
      route.page === "volume",
  );

  function storyHref(storyId: StoryId): string {
    return routeHref({ page: "story", storyId });
  }

  function volumeHrefIn(storyId: StoryId): (volumeId: VolumeId) => string {
    return (volumeId) => routeHref({ page: "volume", storyId, volumeId });
  }

  function followHash(event: HashChangeEvent) {
    route = parseRoute(new URL(event.newURL).hash);
  }
</script>

<svelte:window onhashchange={followHash} />

{#if route.page === "vault_status"}
  <VaultStatusPage />
{:else}
  <div class="shell">
    <div class="rail-slot">
      <Navbar {inLibrary} {libraryHref} />
    </div>
    <main class="content">
      {#if route.page === "library"}
        <LibraryPage
          {library}
          bind:page={shelfPage}
          bind:pageSize={shelfPageSize}
          bind:returnTo={shelfReturn}
          {storyHref}
        />
      {:else if route.page === "story"}
        {@const storyId = route.storyId}
        <StoryPage
          {library}
          {storyId}
          {libraryHref}
          volumeHref={volumeHrefIn(storyId)}
        />
      {:else if route.page === "volume"}
        <VolumePage
          {library}
          storyId={route.storyId}
          volumeId={route.volumeId}
          storyHref={storyHref(route.storyId)}
        />
      {:else}
        <h1>{t("shell.not_found.title")}</h1>
        <p>{t("shell.not_found.description")}</p>
        <a href={libraryHref}>{t("shell.not_found.back")}</a>
      {/if}
    </main>
  </div>
{/if}

<style>
  .shell {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    min-block-size: 100vh;
    background: var(--color-bg);
  }

  /* Thanh điều hướng đứng yên khi cuộn trang, Cài đặt luôn ở đáy cửa sổ (A1.1 §2). */
  .rail-slot {
    position: sticky;
    inset-block-start: 0;
    block-size: 100vh;
  }

  .content {
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: var(--content-max-width);
    padding: var(--space-6);
  }

  @media (width < 840px) {
    .content {
      padding: var(--space-4);
    }
  }
</style>
