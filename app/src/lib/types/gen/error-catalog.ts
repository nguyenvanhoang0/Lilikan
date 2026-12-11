// Sinh từ docs/phat-trien/hop-dong/loi.toml. Không sửa tay.
export const ERROR_CATALOG = {
  "conflict.edit_rights": {
    "retry": false,
    "presentation": "toast"
  },
  "conflict.stale": {
    "retry": false,
    "presentation": "dialog"
  },
  "conflict.state": {
    "retry": false,
    "presentation": "toast"
  },
  "contract.provider_off": {
    "retry": false,
    "presentation": "inline"
  },
  "contract.version": {
    "retry": false,
    "presentation": "banner"
  },
  "db.busy": {
    "retry": true,
    "presentation": "toast"
  },
  "db.disk_full": {
    "retry": true,
    "presentation": "banner"
  },
  "db.integrity": {
    "retry": false,
    "presentation": "dialog"
  },
  "input.invalid": {
    "retry": false,
    "presentation": "inline"
  },
  "input.too_large": {
    "retry": false,
    "presentation": "inline"
  },
  "internal.bug": {
    "retry": false,
    "presentation": "dialog"
  },
  "io.disk_full": {
    "retry": true,
    "presentation": "banner"
  },
  "io.legacy_encoding": {
    "retry": false,
    "presentation": "dialog"
  },
  "io.permission": {
    "retry": false,
    "presentation": "dialog"
  },
  "io.unreadable": {
    "retry": false,
    "presentation": "dialog"
  },
  "module.off": {
    "retry": false,
    "presentation": "inline"
  },
  "notfound.archived": {
    "retry": false,
    "presentation": "toast"
  },
  "notfound.object": {
    "retry": false,
    "presentation": "toast"
  },
  "op.cancelled": {
    "retry": true,
    "presentation": "toast"
  },
  "op.timeout": {
    "retry": true,
    "presentation": "toast"
  },
  "vault.format_newer": {
    "retry": false,
    "presentation": "dialog"
  },
  "vault.id_mismatch": {
    "retry": false,
    "presentation": "dialog"
  },
  "vault.locked": {
    "retry": true,
    "presentation": "dialog"
  },
  "vault.not_found": {
    "retry": false,
    "presentation": "dialog"
  },
  "vault.read_only": {
    "retry": false,
    "presentation": "banner"
  }
} as const;
