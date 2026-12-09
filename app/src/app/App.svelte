<!-- Vỏ app (phiếu P-B03): thanh điều hướng và vùng trang theo tuyến hash. Mọi lệnh đi qua `WritingCommands`:
     trong Tauri là lõi thật, trên trình duyệt là bản mẫu cùng kiểu (phiếu P-B10). Khởi động (B05-R3): mở kho
     rồi đọc điểm Viết tiếp của không gian; có điểm thì vào Studio, không thì vào Thư viện. Địa chỉ đã chỉ định
     trang (tải lại một tuyến) thì giữ trang đó. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { newOpId, type WritingCommands } from "../lib/bridge/commands";
  import { t } from "../lib/i18n/translate";
  import {
    libraryAdapter,
    type LibraryAdapter,
  } from "../lib/features/library/library-adapter";
  import LibraryPage from "../lib/features/library/LibraryPage.svelte";
  import type { ShelfReturn } from "../lib/features/library/page-size";
  import StoryPage from "../lib/features/library/StoryPage.svelte";
  import VolumePage from "../lib/features/library/VolumePage.svelte";
  import type { DocTarget } from "../lib/types/gen/DocTarget";
  import type { OpId } from "../lib/types/gen/OpId";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import type { VolumeId } from "../lib/types/gen/VolumeId";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import {
    isStartupLibrary,
    markReady,
    type StartupScreen,
  } from "../lib/workspace/diagnostics";
  import {
    endActiveSession,
    findStartupResume,
    isWindowClosing,
    type StartupResume,
  } from "../lib/workspace/writing-session";
  import Navbar from "./Navbar.svelte";
  import {
    navigate,
    parseRoute,
    replaceRoute,
    routeHref,
    type Route,
  } from "./router";
  import StudioPage from "./StudioPage.svelte";
  import VaultStatusPage from "./VaultStatusPage.svelte";

  interface Props {
    commands: WritingCommands;
    // `location.hash` lúc mở app; sau đó tuyến đổi theo sự kiện hashchange.
    initialHash: string;
  }

  let { commands, initialHash }: Props = $props();

  const shelfAdapter = libraryAdapter(untrack(() => commands));
  let shelfLoad = 0;
  const library: LibraryAdapter = {
    ...shelfAdapter,
    async listShelf(query) {
      const load = ++shelfLoad;
      try {
        return await shelfAdapter.listShelf(query);
      } catch (error) {
        // Đo lỗi của lượt tải Kệ đang hiện. Trang vẫn nhận cùng lỗi để xử lý như cũ.
        if (
          load === shelfLoad &&
          phase === "ready" &&
          route.page === "library"
        ) {
          observeStartupScreen("error");
        }
        throw error;
      }
    },
  };
  let route = $state<Route>(parseRoute(untrack(() => initialHash)));
  // Mở kho: đang mở, tác giả bấm Hủy hộp chọn, lỗi, đọc điểm Viết tiếp lỗi, hoặc đã mở.
  let phase = $state<
    "opening" | "closed" | "failed" | "resume_failed" | "ready"
  >("opening");
  let startError = $state<unknown>(null);
  // Tuyến đích đang chờ cổng kết phiên: rời Studio chỉ sau khi phiên cũ chốt xong (17 §5.2).
  let leavingTo: Route | null = null;
  // Tăng mỗi lần đổi tuyến, để Studio dựng lại kể cả khi quay về đúng Doc vừa rời.
  let routeVersion = $state(0);
  // `op_id` của lượt mở kho chưa có kết quả, gửi lại khi thử lại (MHT-06).
  let vaultOp: OpId | null = null;
  // Điểm Viết tiếp lúc khởi động, chỉ dùng cho lần mở Studio đầu tiên.
  let startupResume = $state<StartupResume | null>(null);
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

  function docHref(target: DocTarget): string {
    return routeHref({ page: "studio", target });
  }

  function openStory(storyId: StoryId) {
    navigate({ page: "story", storyId });
  }

  function openDoc(target: DocTarget) {
    navigate({ page: "studio", target });
  }

  const startupScreens: StartupScreen[] = [];

  function observeStartupScreen(screen: StartupScreen) {
    if (!startupScreens.includes(screen)) startupScreens.push(screen);
  }

  $effect(() => {
    // Hộp chọn do lệnh mở kho giữ. Chờ lệnh và chờ tải Kệ không tính là một màn làm việc.
    if (route.page === "vault_status" || phase === "closed") {
      observeStartupScreen("other");
    } else if (phase === "failed" || phase === "resume_failed") {
      observeStartupScreen("error");
    } else if (phase === "ready" && route.page !== "library") {
      observeStartupScreen("other");
    }
  });

  function libraryReady() {
    void tick().then(() => {
      if (
        phase !== "ready" ||
        route.page !== "library" ||
        startupScreens.includes("library")
      ) {
        return;
      }
      observeStartupScreen("library");
      if (isStartupLibrary(startupScreens))
        markReady(commands, "library_ready");
    });
  }

  function show(next: Route) {
    route = next;
    routeVersion += 1;
    startupResume = null;
  }

  // Rời Studio đi qua cổng kết phiên: lưu xong mới đổi tuyến; lưu lỗi thì ở lại Doc và trả địa chỉ cũ.
  // Cửa sổ đang đóng thì không nhận điều hướng nào (17 §5.2, bất biến 7).
  function followHash(event: HashChangeEvent) {
    const next = parseRoute(new URL(event.newURL).hash);
    if (isWindowClosing()) {
      replaceRoute(route);
      return;
    }
    if (route.page !== "studio") {
      show(next);
      return;
    }
    const waiting = leavingTo !== null;
    leavingTo = next;
    if (waiting) return;
    const stay = route;
    void endActiveSession().then((ended) => {
      const target = leavingTo;
      leavingTo = null;
      if (ended && target !== null && !isWindowClosing()) show(target);
      else replaceRoute(stay);
    });
  }

  // Điểm Viết tiếp cấp không gian: có điểm thì vào Studio, đọc được mà không có điểm thì ở Thư viện, đọc lỗi thì
  // hiện lỗi kèm nút đọc lại với mọi mã lỗi (17 §5.2, bất biến 5).
  async function resumeAtStartup() {
    phase = "opening";
    startError = null;
    try {
      const resume = await findStartupResume(commands);
      if (resume !== null) {
        startupResume = resume;
        route = { page: "studio", target: resume.target };
        replaceRoute(route);
      }
      phase = "ready";
    } catch (received) {
      startError = received;
      phase = "resume_failed";
    }
  }

  async function start() {
    phase = "opening";
    startError = null;
    vaultOp ??= newOpId();
    try {
      const opened = await commands.vaultOpen({
        op_id: vaultOp,
        vault_folder: null,
      });
      vaultOp = null;
      if (opened.status === "cancelled") {
        phase = "closed";
        return;
      }
    } catch (received) {
      startError = received;
      phase = "failed";
      return;
    }
    if (initialHash === "") {
      await resumeAtStartup();
      return;
    }
    phase = "ready";
  }

  onMount(() => {
    markReady(commands, "first_window");
    void start();
  });
</script>

<svelte:window onhashchange={followHash} />

{#if route.page === "vault_status"}
  <VaultStatusPage />
{:else if phase === "opening"}
  <main class="gate"><LoadingState /></main>
{:else if phase === "resume_failed"}
  <!-- Đọc lại không phụ thuộc cờ `retry` (cờ đó dành cho gửi lại mutation): đọc điểm không phải mutation. -->
  <main class="gate">
    <ErrorState error={startError} />
    <div>
      <Button
        variant="primary"
        label={t("shell.startup.read_again")}
        onclick={() => void resumeAtStartup()}
      />
    </div>
  </main>
{:else if phase === "closed" || phase === "failed"}
  <main class="gate">
    <h1>{t("shell.startup.closed_title")}</h1>
    {#if startError !== null}
      <ErrorState error={startError} />
    {:else}
      <p>{t("shell.startup.closed_description")}</p>
    {/if}
    <div>
      <Button
        variant="primary"
        label={t("shell.startup.open_vault")}
        onclick={() => void start()}
      />
    </div>
  </main>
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
          {openStory}
          onready={libraryReady}
        />
      {:else if route.page === "story"}
        {@const storyId = route.storyId}
        <StoryPage
          {library}
          {storyId}
          {libraryHref}
          volumeHref={volumeHrefIn(storyId)}
          {docHref}
          {openDoc}
        />
      {:else if route.page === "volume"}
        <VolumePage
          {library}
          storyId={route.storyId}
          volumeId={route.volumeId}
          storyHref={storyHref(route.storyId)}
          {docHref}
        />
      {:else if route.page === "studio"}
        {#key routeVersion}
          <StudioPage
            {commands}
            target={route.target}
            resume={startupResume}
            {libraryHref}
          />
        {/key}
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

  .gate {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    box-sizing: border-box;
    min-block-size: 100vh;
    padding: var(--space-6);
    font-family: var(--font-ui);
    color: var(--color-text);
    background: var(--color-bg);
  }

  .gate h1 {
    margin: 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
  }

  .gate p {
    margin: 0;
  }

  .content {
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: var(--content-max-width);
    padding: var(--space-6);
  }

  @media (width < 840px) {
    .gate {
      display: flex;
      flex-direction: column;
      gap: var(--space-4);
      box-sizing: border-box;
      min-block-size: 100vh;
      padding: var(--space-6);
      font-family: var(--font-ui);
      color: var(--color-text);
      background: var(--color-bg);
    }

    .gate h1 {
      margin: 0;
      font-size: var(--font-size-page-title);
      line-height: var(--line-height-page-title);
    }

    .gate p {
      margin: 0;
    }

    .content {
      padding: var(--space-4);
    }
  }
</style>
