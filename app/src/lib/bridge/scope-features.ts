// Hàm dùng chung đọc và nhớ tính năng hiệu lực theo phạm vi (phiếu P-C26).
// Không gọi sẵn cho mọi Truyện; bỏ nhớ khi đổi kho hoặc khi bên gọi báo gặp `module.off`.
import type { CfgScopeGetRes } from "../types/gen/CfgScopeGetRes";
import type { ScopeTarget } from "../types/gen/ScopeTarget";

export interface ScopeFeatureSource {
  readonly cfgScopeGet: (req: {
    target: ScopeTarget;
  }) => Promise<CfgScopeGetRes>;
  readonly vaultFolder: () => string | null;
}

export interface ScopeFeatures {
  // Đọc một mã tính năng tại phạm vi; ném lỗi khi đọc lỗi hoặc mã không có trong kết quả.
  isEnabled(target: ScopeTarget, featureKey: string): Promise<boolean>;
  // Đọc nhiều mã tính năng tại cùng một phạm vi; gộp các lượt hỏi trùng đang chờ.
  read<const K extends readonly string[]>(
    target: ScopeTarget,
    featureKeys: K,
  ): Promise<Record<K[number], boolean>>;
  // Bỏ kết quả đã nhớ của một phạm vi (khi gặp `module.off`) hoặc cả kho (khi mở lại kho).
  invalidate(target?: ScopeTarget): void;
}

interface InflightEntry {
  readonly promise: Promise<CfgScopeGetRes>;
}

function scopeKey(target: ScopeTarget): string {
  return `${target.kind}:${target.id}`;
}

function featureEnabled(res: CfgScopeGetRes, featureKey: string): boolean {
  if (!Object.prototype.hasOwnProperty.call(res.features, featureKey)) {
    throw new Error(`Unknown feature key: ${featureKey}`);
  }
  const entry = res.features[featureKey];
  if (entry === undefined) {
    throw new Error(`Unknown feature key: ${featureKey}`);
  }
  return entry.value;
}

export function createScopeFeatures(source: ScopeFeatureSource): ScopeFeatures {
  let activeVault = source.vaultFolder();
  const cache = new Map<string, CfgScopeGetRes>();
  const inflight = new Map<string, InflightEntry>();

  function syncVault(): void {
    const current = source.vaultFolder();
    if (current !== activeVault) {
      cache.clear();
      inflight.clear();
      activeVault = current;
    }
  }

  function load(target: ScopeTarget): Promise<CfgScopeGetRes> {
    syncVault();
    const key = scopeKey(target);
    const cached = cache.get(key);
    if (cached !== undefined) return Promise.resolve(cached);
    const pending = inflight.get(key);
    if (pending !== undefined) return pending.promise;

    const entry: InflightEntry = {
      promise: source.cfgScopeGet({ target }).then(
        (res) => {
          // Chỉ ghi khi lượt này chưa bị bỏ vì đổi kho hay `invalidate()`.
          if (inflight.get(key) === entry) {
            inflight.delete(key);
            cache.set(key, res);
          }
          return res;
        },
        (error: unknown) => {
          if (inflight.get(key) === entry) {
            inflight.delete(key);
          }
          throw error;
        },
      ),
    };
    inflight.set(key, entry);
    return entry.promise;
  }

  return {
    async isEnabled(target, featureKey) {
      return featureEnabled(await load(target), featureKey);
    },
    async read(target, featureKeys) {
      const res = await load(target);
      const out = {} as Record<(typeof featureKeys)[number], boolean>;
      for (const key of featureKeys) {
        out[key as (typeof featureKeys)[number]] = featureEnabled(res, key);
      }
      return out;
    },
    invalidate(target) {
      syncVault();
      if (target === undefined) {
        cache.clear();
        inflight.clear();
        return;
      }
      const key = scopeKey(target);
      cache.delete(key);
      inflight.delete(key);
    },
  };
}
