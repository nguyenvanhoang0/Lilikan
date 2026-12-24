<!-- Hộp đổi ảnh bìa (phiếu P-B58, A3 F26, A21 §4): chọn ảnh ở thư viện ảnh hoặc từ máy, xem trước theo khung bìa
     2:3 cắt giữa. Bìa chỉ đổi sau khi Lưu; hủy thì ảnh vừa nhập vẫn ở thư viện ảnh. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { LibraryImage } from "../../types/gen/LibraryImage";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import type { CoverTarget } from "./cover-target";
  import { ImagePages, NO_IMAGE_PAGES } from "./image-pages";
  import type { LibraryAdapter } from "./library-adapter";
  import { serialReader, type ReadImage } from "./serial-reader";
  import StoredImage from "./StoredImage.svelte";

  interface Props {
    open: boolean;
    library: LibraryAdapter;
    // Truyện của trang; trang Quyển dùng Truyện cha.
    storyId: StoryId;
    target: CoverTarget;
    // Bìa đang dùng, xem trước khi chưa chọn ảnh mới.
    assetId: string | null;
    // Xong thì hộp tự đóng; lỗi thì hộp ở lại.
    onsave: (opId: OpId, assetId: string) => Promise<void>;
  }

  let {
    open = $bindable(),
    library,
    storyId,
    target,
    assetId,
    onsave,
  }: Props = $props();

  type Source = "library" | "device";

  let list = $state.raw(NO_IMAGE_PAGES);
  const pages = new ImagePages(
    (offset, name) => library.listImages(storyId, offset, name),
    (view) => (list = view),
  );
  const readInGrid = serialReader((assetId, mime) =>
    library.readImage(assetId, mime),
  );
  const readPreview: ReadImage = (assetId, mime) =>
    library.readImage(assetId, mime);
  let source = $state<Source>("library");
  let filter = $state("");
  let selected = $state<LibraryImage | null>(null);
  let grid = $state<HTMLElement>();
  let importing = $state(false);
  let importError = $state<unknown>(null);
  // Giữ `op_id` khi chưa có kết quả để «Thử lại» dùng lại tệp đã chọn (MHT-06).
  let importOp = $state<OpId | null>(null);
  let saving = $state(false);
  let saveError = $state<unknown>(null);
  let saveOp: OpId | null = null;
  // Mỗi lần mở một số; kết quả của lần mở trước về muộn thì bỏ.
  let session = 0;

  $effect(() => {
    if (!open) return;
    untrack(() => {
      session += 1;
      source = "library";
      filter = "";
      importing = false;
      importError = null;
      importOp = null;
      saving = false;
      saveError = null;
      select(null);
      void load(pages.restart(""));
    });
  });

  // Tệp không dùng được: thử lại cùng tệp vô ích, chỉ còn chọn tệp khác.
  const unusableFile = $derived.by(() => {
    if (!isAppError(importError)) return undefined;
    if (importError.code === "input.invalid")
      return t("library.cover.error_not_image");
    if (importError.code === "input.too_large")
      return t("library.cover.error_too_large");
    return undefined;
  });

  function select(image: LibraryImage | null): void {
    selected = image;
    saveOp = null;
    saveError = null;
  }

  // Còn dưới một khung là tới cuối, hoặc ảnh chưa lấp đầy khung, thì tải tiếp.
  function nearEnd(): boolean {
    if (!grid) return false;
    const { scrollHeight, scrollTop, clientHeight } = grid;
    return scrollHeight - scrollTop - clientHeight < clientHeight;
  }

  async function load(turn: Promise<void>): Promise<void> {
    await turn;
    await tick();
    fill();
  }

  function fill(): void {
    const idle = list.ready && !list.loading && list.error === null;
    if (open && idle && list.more && nearEnd()) void load(pages.next());
  }

  function choose(next: Source): void {
    source = next;
    void tick().then(fill);
  }

  async function importFile(opId: OpId): Promise<void> {
    if (importing) return;
    const current = session;
    importOp = opId;
    importing = true;
    importError = null;
    try {
      const result = await library.importImage(opId);
      if (current !== session || !open) return;
      importOp = null;
      if (result.status === "imported") {
        select(result.image);
        // Ảnh mới đứng đầu danh sách nên các lượt đã tải không còn đúng vị trí.
        void load(pages.restart());
      }
    } catch (received) {
      if (current === session) importError = received;
    } finally {
      if (current === session) importing = false;
    }
  }

  function retryImport(): void {
    if (importOp !== null) void importFile(importOp);
  }

  async function save(): Promise<void> {
    if (selected === null || saving) return;
    const current = session;
    saveOp ??= newOpId();
    saving = true;
    saveError = null;
    try {
      await onsave(saveOp, selected.asset_id);
      if (current === session) open = false;
    } catch (received) {
      if (current === session) saveError = received;
    } finally {
      if (current === session) saving = false;
    }
  }
</script>

<svelte:window onresize={fill} />

<Dialog
  bind:open
  title={t("library.cover.dialog_title", { name: target.name })}
  size="impact"
  busy={saving}
>
  {#if open}
    <p class="crumb">
      {t("library.cover.crumb", { parent: target.parent, name: target.name })}
    </p>
    <div class="layout">
      <figure>
        <span class="frame">
          <StoredImage
            assetId={selected?.asset_id ?? assetId}
            mime={selected?.mime}
            alt={t("library.cover.preview")}
            read={readPreview}
          >
            <span class="default">
              <b>{target.name}</b>
              {#if target.detail}<small>{target.detail}</small>{/if}
            </span>
          </StoredImage>
        </span>
        <figcaption>
          {selected?.display_name ?? t("library.cover.preview_none")}
        </figcaption>
      </figure>
      <div class="source">
        <SegmentedControl
          label={t("library.cover.source")}
          options={[
            { value: "library", label: t("library.cover.source_library") },
            { value: "device", label: t("library.cover.source_device") },
          ]}
          value={source}
          onchange={choose}
        />
        {#if source === "library"}
          <TextField
            label={t("library.cover.filter")}
            bind:value={filter}
            disabled={saving}
            oninput={(value: string) => void load(pages.restart(value))}
          />
          <div
            class="grid"
            role="group"
            aria-label={t("library.cover.source_library")}
            bind:this={grid}
            onscroll={fill}
          >
            {#each list.images as image (image.asset_id)}
              <button
                type="button"
                class="thumb"
                aria-pressed={selected?.asset_id === image.asset_id}
                disabled={saving}
                onclick={() => select(image)}
              >
                <span class="frame">
                  <StoredImage
                    assetId={image.asset_id}
                    mime={image.mime}
                    read={readInGrid}
                    lazy
                  />
                </span>
                <span class="name">{image.display_name}</span>
              </button>
            {/each}
            <div class="end">
              {#if list.error !== null}
                <ErrorState
                  error={list.error}
                  onretry={() => void load(pages.retry())}
                />
              {:else if list.loading}
                <LoadingState />
              {:else if list.ready && list.images.length === 0}
                <p>
                  {filter === ""
                    ? t("library.cover.empty")
                    : t("library.cover.no_match")}
                </p>
              {/if}
            </div>
          </div>
        {:else}
          <p>{t("library.cover.device_hint")}</p>
          {#if importError !== null}
            <ErrorState
              error={importError}
              message={unusableFile}
              onretry={unusableFile === undefined ? retryImport : undefined}
            />
          {/if}
          <div>
            <Button
              label={importError === null
                ? t("library.cover.choose_file")
                : t("library.cover.choose_other")}
              busy={importing}
              disabled={saving}
              onclick={() => void importFile(newOpId())}
            />
          </div>
        {/if}
      </div>
    </div>
    <p class="note">{t("library.cover.save_note")}</p>
    {#if saveError !== null}
      <ErrorState error={saveError} onretry={() => void save()} />
    {/if}
  {/if}
  {#snippet footer()}
    <Button
      label={t("library.cover.cancel")}
      disabled={saving}
      onclick={() => (open = false)}
    />
    <Button
      label={t("library.cover.save")}
      variant="primary"
      busy={saving}
      disabled={selected === null}
      onclick={() => void save()}
    />
  {/snippet}
</Dialog>

<style>
  .layout {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
  }

  .source {
    display: flex;
    flex: 1 1 calc(var(--space-8) * 4);
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(var(--space-8) * 1.25), 1fr)
    );
    gap: var(--space-3);
    align-content: start;
    block-size: calc(var(--space-8) * 4);
    padding: var(--space-1);
    overflow-y: auto;
  }

  .thumb {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
    padding: var(--space-1);
    background: transparent;
    color: inherit;
    border: var(--focus-ring-width) solid transparent;
    border-radius: var(--radius-control);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .thumb:hover {
    background: var(--color-selected);
  }

  .thumb[aria-pressed="true"] {
    border-color: var(--color-accent);
  }

  /* Tương phản cao đổi viền trong suốt thành viền thật, nên ô đang chọn cần màu riêng. */
  @media (forced-colors: active) {
    .thumb[aria-pressed="true"] {
      border-color: Highlight;
    }
  }

  .thumb:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .frame {
    position: relative;
    display: block;
    inline-size: 100%;
    aspect-ratio: 2 / 3;
    background: var(--color-selected);
    border-radius: var(--radius-control);
    overflow: hidden;
  }

  .name {
    overflow: hidden;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .end {
    grid-column: 1 / -1;
  }

  figure {
    inline-size: calc(var(--space-8) * 2);
    margin: 0;
  }

  figcaption {
    margin-block-start: var(--space-2);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
  }

  .crumb {
    margin-block-end: var(--space-3);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }

  .default {
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    box-sizing: border-box;
    block-size: 100%;
    padding: var(--space-2);
    overflow-wrap: anywhere;
  }

  .note {
    margin-block-start: var(--space-3);
  }
</style>
