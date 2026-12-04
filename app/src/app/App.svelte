<script lang="ts">
  import { vault_status, type VaultStatusRes } from "../lib/bridge/vault";
  import type { AppError } from "../lib/types/gen/AppError";

  let trangThai = $state<VaultStatusRes | null>(null);
  let loi = $state<AppError | null>(null);
  let dangGoi = $state(false);

  async function kiemTra(path?: string) {
    trangThai = null;
    loi = null;
    dangGoi = true;

    try {
      trangThai = await vault_status(path === undefined ? {} : { path });
    } catch (received) {
      // Bridge luôn chuẩn hóa giá trị bị từ chối thành AppError.
      loi = received as AppError;
    } finally {
      dangGoi = false;
    }
  }
</script>

<main>
  <h1>Lilikan</h1>
  <p>Kiểm tra lệnh mẫu <code>vault_status</code>.</p>

  <div class="actions">
    <button type="button" disabled={dangGoi} onclick={() => kiemTra()}>Gọi lệnh mẫu</button>
    <button type="button" disabled={dangGoi} onclick={() => kiemTra("kho-khong-ton-tai")}>
      Thử lỗi kho
    </button>
  </div>

  {#if loi}
    <p role="alert">Lệnh thất bại · <code>{loi.code}</code></p>
  {:else if dangGoi}
    <p role="status">Đang gọi lệnh…</p>
  {:else if trangThai}
    <section aria-label="Kết quả lệnh mẫu">
      <dl>
        <dt>Thư mục kho</dt>
        <dd>{trangThai.folder_exists ? "Có" : "Không tìm thấy"}</dd>
        <dt>Chế độ</dt>
        <dd>{trangThai.read_only ? "Chỉ đọc" : "Đọc và ghi"}</dd>
        <dt>Sao lưu gần nhất</dt>
        <dd>
          {trangThai.last_backup_utc_ms === null
            ? "Chưa có"
            : new Date(trangThai.last_backup_utc_ms).toLocaleString("vi-VN")}
        </dd>
      </dl>
    </section>
  {:else}
    <p>Chưa có kết quả.</p>
  {/if}
</main>

<style>
  main {
    font: 1rem/1.5 system-ui, sans-serif;
    max-width: 40rem;
    margin: 2rem auto;
    padding: 0 1rem;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  button {
    font: inherit;
    padding: 0.35rem 0.65rem;
  }

  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 0.25rem 1rem;
  }

  dd {
    margin: 0;
  }
</style>
