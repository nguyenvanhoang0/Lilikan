"""Sinh chữ ký lệnh và hằng TypeScript từ hợp đồng v0 và tham số mặc định."""

import json
import tomllib
from hashlib import sha256
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CONTRACTS = ROOT / "docs/phat-trien/hop-dong"
SQLITE = ROOT / "docs/phat-trien/sqlite"
COMMANDS_DIR = ROOT / "app/src/lib/bridge/gen"
TYPES_DIR = ROOT / "app/src/lib/types/gen"
HEADER = "// Sinh bởi tools/gen_ts.py. Không sửa tay."
INTERNAL_ERROR = "internal.bug"


def read_toml(path: Path) -> tuple[dict, str]:
    text = path.read_text(encoding="utf-8")
    digest = sha256(text.encode("utf-8")).hexdigest()
    return tomllib.loads(text), f"// {path.relative_to(ROOT).as_posix()} · SHA-256 {digest}"


def code_map(codes) -> dict[str, str]:
    return {code: code for code in codes}


def generate_tool_catalog(catalog: dict) -> str:
    """Mô-đun, tính năng, cách viết và gói cho màn Bộ công cụ. Giữ thứ tự của danh mục."""
    requires = catalog["mo_dun_can"]

    def kits(entries: dict) -> list[dict]:
        # `group` chỉ có ở gói.
        return [
            {"key": key, "name": kit["ten"], "features": kit["tinh_nang"]}
            | ({"group": kit["nhom"]} if "nhom" in kit else {})
            for key, kit in entries.items()
        ]

    tools = {
        "modules": [
            {
                "id": module,
                "requires": requires.get(module, []),
                "features": [
                    {"key": key, "level": feature["muc"], "name": feature["ten"]}
                    # Bản này chưa có màn hay lệnh nào cho tính năng (P-F62).
                    | ({"missing": True} if feature.get("chua_co") else {})
                    for key, feature in catalog["feature"].items()
                    if feature["chu"] == module
                ],
            }
            # Tính năng của phần nền luôn bật nên phần nền không có hàng.
            for module in catalog["phan"]
            if module.startswith("m")
        ],
        "bases": kits(catalog["kit_base"]),
        "packs": kits(catalog["kit_pack"]),
        "packGroups": [
            {"key": key, "name": name} for key, name in catalog["kit_pack_group"].items()
        ],
        "newStoryBase": catalog["kit_new_story"]["base"],
    }
    return f"export const TOOL_CATALOG = {json.dumps(tools, ensure_ascii=False, indent=2)} as const;"


def generate_codes(catalog: dict, errors: dict) -> str:
    groups = {
        "KIND": code_map(catalog["kind"]),
        "OPEN_KIND": {
            name: code_map(entry["ma"]) for name, entry in catalog["ma_mo"].items()
        },
        "EVENT_KIND": code_map(catalog["event_kind"]),
        "SETTING_KEY": {
            scope: code_map(entries) for scope, entries in catalog["setting"].items()
        },
        "ERROR_CODE": code_map(errors["ma"]),
        "ERROR_RETRY": {code: entry["retry"] for code, entry in errors["ma"].items()},
    }
    blocks = []
    for name, group in groups.items():
        values = json.dumps(group, ensure_ascii=False, indent=2, sort_keys=True)
        blocks.append(f"export const {name} = {values} as const;")
    return "\n\n".join(blocks)


def generate_params(defaults: dict) -> str:
    lines = ["export const PARAMS = {"]
    for group, entries in sorted(defaults.items()):
        group_key = json.dumps(group, ensure_ascii=False)
        lines.append(f"  {group_key}: {{")
        for name, entry in sorted(entries.items()):
            value = entry["gia_tri"]
            if not isinstance(value, (int, float, str, bool)):
                raise ValueError(f"Unsupported default parameter value: {group}.{name}")
            key = json.dumps(name, ensure_ascii=False)
            literal = json.dumps(value, ensure_ascii=False, allow_nan=False)
            unit = " ".join(entry["don_vi"].splitlines())
            lines.append(f"    {key}: {literal}, // Đơn vị: {unit}")
        lines.append("  },")
    lines.append("} as const;")
    return "\n".join(lines)


def error_handling() -> str:
    return f"""function isFieldError(field: unknown): field is FieldError {{
  return (
    typeof field === "object" &&
    field !== null &&
    "field" in field &&
    typeof field.field === "string" &&
    "reason_key" in field &&
    typeof field.reason_key === "string"
  );
}}

// MHT-03: giá trị lỗi IPC phải khớp danh mục, kể cả cờ thử lại.
export function isAppError(error: unknown): error is AppError {{
  return (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    typeof error.code === "string" &&
    Object.prototype.hasOwnProperty.call(ERROR_RETRY, error.code) &&
    "retry" in error &&
    error.retry === ERROR_RETRY[error.code as keyof typeof ERROR_RETRY] &&
    "detail" in error &&
    (error.detail === null || typeof error.detail === "string") &&
    "fields" in error &&
    (error.fields === null ||
      (Array.isArray(error.fields) && Array.from(error.fields).every(isFieldError)))
  );
}}

function throwAppError(error: unknown): never {{
  if (isAppError(error)) throw error;

  // Lỗi vận chuyển IPC có thể là chuỗi hoặc đối tượng ngoài hợp đồng.
  throw {{
    code: ERROR_CODE["{INTERNAL_ERROR}"],
    retry: ERROR_RETRY["{INTERNAL_ERROR}"],
    detail: error instanceof Error ? error.message : typeof error === "string" ? error : null,
    fields: null,
  }} satisfies AppError;
}}"""


def command_type_stem(command: str) -> str:
    return "".join(word.capitalize() for word in command.split("_"))


def generate_commands(commands: dict) -> str:
    type_import = "../../types/gen"
    imports = [
        'import { invoke } from "@tauri-apps/api/core";',
        f'import type {{ AppError }} from "{type_import}/AppError";',
        f'import type {{ FieldError }} from "{type_import}/FieldError";',
        f'import {{ ERROR_CODE, ERROR_RETRY }} from "{type_import}/codes";',
    ]
    placeholders = []
    wrappers = []
    for command in sorted(commands):
        type_stem = command_type_stem(command)
        name = type_stem[:1].lower() + type_stem[1:]
        req, res = f"{type_stem}Req", f"{type_stem}Res"
        for type_name in (req, res):
            if (TYPES_DIR / f"{type_name}.ts").is_file():
                imports.append(f'import type {{ {type_name} }} from "{type_import}/{type_name}";')
            else:
                placeholders.append(f"type {type_name} = unknown; // Chờ ts-rs sinh kiểu.")
        wrappers.append(
            f"export function {name}(req: {req}): Promise<{res}> {{\n"
            f'  return invoke<{res}>("{command}", {{ req }}).catch(throwAppError);\n'
            "}"
        )

    blocks = ["\n".join(imports)]
    if placeholders:
        blocks.append("\n".join(placeholders))
    blocks.extend([error_handling(), *wrappers])
    return "\n\n".join(blocks)


def generate() -> dict[Path, str]:
    catalog, catalog_source = read_toml(SQLITE / "danh_muc_ma.toml")
    errors, errors_source = read_toml(CONTRACTS / "loi.toml")
    commands, commands_source = read_toml(CONTRACTS / "lenh_nen_v0.toml")
    defaults, defaults_source = read_toml(SQLITE / "tham_so_mac_dinh.toml")
    return {
        TYPES_DIR / "codes.ts": f"{HEADER}\n{catalog_source}\n{errors_source}\n\n{generate_codes(catalog, errors)}\n",
        TYPES_DIR / "tool-catalog.ts": f"{HEADER}\n{catalog_source}\n\n{generate_tool_catalog(catalog)}\n",
        TYPES_DIR / "params.ts": f"{HEADER}\n{defaults_source}\n\n{generate_params(defaults)}\n",
        COMMANDS_DIR / "commands.ts": f"{HEADER}\n{commands_source}\n{errors_source}\n\n{generate_commands(commands['lenh'])}\n",
    }


def write_generated_files() -> None:
    for path, content in generate().items():
        if path.is_file() and path.read_text(encoding="utf-8") == content:
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    write_generated_files()
