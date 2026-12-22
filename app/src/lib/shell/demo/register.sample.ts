// Hai màn mẫu của vỏ (phiếu P-B62), cũng là ví dụ cho người viết phiếu màn: chép tệp này sang
// `lib/features/<tên>/`, đổi id và tiền tố khóa chữ.
import type { FeatureView } from "../registry";
import DemoLibrary from "./DemoLibrary.svelte";
import DemoTool from "./DemoTool.svelte";

export default [
  {
    id: "demo-library",
    place: "library",
    titleKey: "demo.library.title",
    order: 900,
    component: DemoLibrary,
  },
  {
    id: "demo-tool",
    place: "tool",
    titleKey: "demo.tool.title",
    order: 900,
    component: DemoTool,
  },
] satisfies readonly FeatureView[];
