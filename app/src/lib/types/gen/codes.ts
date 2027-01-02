// Sinh bởi tools/gen_ts.py. Không sửa tay.
// docs/phat-trien/sqlite/danh_muc_ma.toml · SHA-256 057a2bc126f6b9f53500f98d9a2dbfb71ed4980ca14efe34c9e771c82f7749cf
// docs/phat-trien/hop-dong/loi.toml · SHA-256 71d0c748e9677299fff7e46f729b35aac3018015f607a26d8d337e790d6f014f

export const KIND = {
  "asset": "asset",
  "cal_calendar": "cal_calendar",
  "cal_event": "cal_event",
  "chapter": "chapter",
  "context": "context",
  "doc": "doc",
  "doc_version": "doc_version",
  "idea": "idea",
  "library": "library",
  "prop_proposition": "prop_proposition",
  "pub_target": "pub_target",
  "rel_rank_system": "rel_rank_system",
  "rel_relation": "rel_relation",
  "rel_skill_tree": "rel_skill_tree",
  "rel_type": "rel_type",
  "story": "story",
  "tl_arc": "tl_arc",
  "tl_scene": "tl_scene",
  "volume": "volume",
  "wiki_profile": "wiki_profile"
} as const;

export const OPEN_KIND = {
  "asset_use": {
    "cover": "cover",
    "icon": "icon",
    "map_asset": "map_asset",
    "moodboard": "moodboard",
    "place_map": "place_map",
    "portrait": "portrait",
    "reference": "reference",
    "scene_art": "scene_art"
  },
  "cal_recurring": {
    "birth": "birth",
    "death": "death",
    "festival": "festival",
    "other": "other"
  },
  "chapter_note": {
    "beta_read": "beta_read",
    "feedback": "feedback",
    "note": "note"
  },
  "import_source": {
    "docx": "docx",
    "md": "md",
    "package": "package",
    "txt": "txt",
    "vault": "vault"
  },
  "route_node": {
    "chapter": "chapter",
    "choice": "choice",
    "ending": "ending",
    "scene": "scene"
  },
  "tl_lane": {
    "pov": "pov",
    "subject": "subject",
    "thread": "thread"
  },
  "tr_context_item": {
    "excerpt": "excerpt",
    "free": "free",
    "profile": "profile",
    "scene_note": "scene_note",
    "term": "term"
  }
} as const;

export const EVENT_KIND = {
  "asset.replaced": "asset.replaced",
  "cal.calendar_changed": "cal.calendar_changed",
  "cal.time_changed": "cal.time_changed",
  "doc.created": "doc.created",
  "doc.language_changed": "doc.language_changed",
  "doc.main_changed": "doc.main_changed",
  "doc.renamed": "doc.renamed",
  "doc.saved": "doc.saved",
  "idea.changed": "idea.changed",
  "import.completed": "import.completed",
  "moc.fact_changed": "moc.fact_changed",
  "object.archived": "object.archived",
  "object.purged": "object.purged",
  "object.restored": "object.restored",
  "rel.transferred": "rel.transferred",
  "rel.type_removed": "rel.type_removed",
  "scope.level_changed": "scope.level_changed",
  "scope.setting_changed": "scope.setting_changed",
  "structure.created": "structure.created",
  "structure.moved": "structure.moved",
  "structure.updated": "structure.updated",
  "tl.anchor_lost": "tl.anchor_lost",
  "tl.order_changed": "tl.order_changed",
  "tl.scene_changed": "tl.scene_changed",
  "tl.scenes_moved": "tl.scenes_moved",
  "tr.terms_copied": "tr.terms_copied",
  "version.created": "version.created",
  "version.removed": "version.removed",
  "version.renamed": "version.renamed",
  "wiki.profile_changed": "wiki.profile_changed",
  "wiki.profile_merged": "wiki.profile_merged",
  "wiki.profile_taken_over": "wiki.profile_taken_over"
} as const;

export const SETTING_KEY = {
  "local": {
    "backup.destination": "backup.destination",
    "ed.auto_pair": "ed.auto_pair",
    "ed.chapter_length": "ed.chapter_length",
    "ed.check_items": "ed.check_items",
    "ed.font": "ed.font",
    "ed.font_size": "ed.font_size",
    "ed.frame_actions": "ed.frame_actions",
    "ed.highlight_roles": "ed.highlight_roles",
    "ed.quick_open_target": "ed.quick_open_target",
    "ed.quote_style": "ed.quote_style",
    "ed.restore_tabs": "ed.restore_tabs",
    "ed.scene_break_backspace": "ed.scene_break_backspace",
    "ed.spellcheck": "ed.spellcheck",
    "journal.active_gap_min": "journal.active_gap_min",
    "journal.enabled": "journal.enabled",
    "journal.in_backup": "journal.in_backup",
    "journal.span_retention": "journal.span_retention",
    "journey.streak": "journey.streak",
    "lib.page_size": "lib.page_size",
    "lib.view": "lib.view",
    "ui.frame_gap": "ui.frame_gap",
    "ui.lang": "ui.lang",
    "ui.layout_style": "ui.layout_style",
    "ui.nav_position": "ui.nav_position",
    "ui.navbar_size": "ui.navbar_size",
    "ui.page_target": "ui.page_target",
    "ui.paper_chapter_pos": "ui.paper_chapter_pos",
    "ui.paper_lined": "ui.paper_lined",
    "ui.paper_margin": "ui.paper_margin",
    "ui.scrollbar": "ui.scrollbar",
    "ui.status_items": "ui.status_items",
    "ui.theme": "ui.theme"
  },
  "scope": {
    "cal.default_calendar": "cal.default_calendar",
    "cfg.defaults_version": "cfg.defaults_version",
    "check.background": "check.background",
    "ed.quote_style": "ed.quote_style",
    "lang.default": "lang.default",
    "lib.first_chapter_no": "lib.first_chapter_no",
    "prop.hide_orphans_on_delete": "prop.hide_orphans_on_delete",
    "tl.color_layer": "tl.color_layer",
    "ver.main_auto": "ver.main_auto",
    "wiki.review_after_chapter": "wiki.review_after_chapter",
    "wiki.suggest": "wiki.suggest"
  }
} as const;

export const ERROR_CODE = {
  "conflict.edit_rights": "conflict.edit_rights",
  "conflict.stale": "conflict.stale",
  "conflict.state": "conflict.state",
  "contract.provider_off": "contract.provider_off",
  "contract.version": "contract.version",
  "db.busy": "db.busy",
  "db.disk_full": "db.disk_full",
  "db.integrity": "db.integrity",
  "input.invalid": "input.invalid",
  "input.too_large": "input.too_large",
  "internal.bug": "internal.bug",
  "io.disk_full": "io.disk_full",
  "io.legacy_encoding": "io.legacy_encoding",
  "io.permission": "io.permission",
  "io.unreadable": "io.unreadable",
  "module.off": "module.off",
  "notfound.archived": "notfound.archived",
  "notfound.object": "notfound.object",
  "op.cancelled": "op.cancelled",
  "op.timeout": "op.timeout",
  "vault.format_newer": "vault.format_newer",
  "vault.id_mismatch": "vault.id_mismatch",
  "vault.locked": "vault.locked",
  "vault.not_found": "vault.not_found",
  "vault.read_only": "vault.read_only"
} as const;

export const ERROR_RETRY = {
  "conflict.edit_rights": false,
  "conflict.stale": false,
  "conflict.state": false,
  "contract.provider_off": false,
  "contract.version": false,
  "db.busy": true,
  "db.disk_full": true,
  "db.integrity": false,
  "input.invalid": false,
  "input.too_large": false,
  "internal.bug": false,
  "io.disk_full": true,
  "io.legacy_encoding": false,
  "io.permission": false,
  "io.unreadable": false,
  "module.off": false,
  "notfound.archived": false,
  "notfound.object": false,
  "op.cancelled": true,
  "op.timeout": true,
  "vault.format_newer": false,
  "vault.id_mismatch": false,
  "vault.locked": true,
  "vault.not_found": false,
  "vault.read_only": false
} as const;
