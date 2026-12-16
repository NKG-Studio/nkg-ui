# NKG UI

[用这个模板创建仓库](https://github.com/NKG-Studio/nkg-ui/generate) · [AI 提示词](PROMPTS.md) · [界面约定](AGENTS.md)

![图形工坊：搜索预设、调节参数并导出 SVG](preview.webp)

选 Web 或 Rust 跑起来，再把[提示词](PROMPTS.md)里的方括号换成你的需求。两个示例互相独立，桌面端不需要 Node.js，Web 端也不需要 Rust。

## Web · 图形工坊

安装 Node.js 22.12+，在仓库根目录执行：

```sh
npm ci
npm run dev
```

打开终端显示的地址。选一个预设，拖动滑杆或用方向键调整参数，点击「导出 SVG」下载矢量图。`npm run build` 检查类型并生成 `dist/`。

换项目时从 [src/main.tsx](src/main.tsx) 开始，改标题、入口和业务内容。[ui/](ui/) 里有七个 React 组件：`Panel`、`Button`、`NavItem`、`Search`、`Slider`、`Switch` 和 `Dialog`。已有 React 19 项目可以复制整个 `ui/`，安装 `lucide-react`，从页面里直接导入：

```tsx
import { useState } from 'react'
import { Panel, Slider } from '../ui'

export function Zoom() {
  const [zoom, setZoom] = useState(100)
  return <Panel style={{ padding: 10 }}>
    <Slider label="缩放" min={25} max={200} value={zoom} unit="%" onChange={setZoom} />
  </Panel>
}
```

[主题文件](ui/tokens.css) 同时设置全局颜色和滚动条。接入已有页面时，留意同名 CSS 变量和全局滚动条规则。

## Rust · 桌面笔记

![原生笔记：列表、检索、编辑与字号调节](notes.webp)

安装 Rust stable 和系统中文字体，在仓库根目录运行：

```sh
cargo run --locked --manifest-path native/Cargo.toml --example notes
```

[海岸手记](native/examples/notes.rs) 用 eframe + wgpu 渲染。点顶栏图标收起侧栏或切换封面，拖动底栏滑杆调整字号。支持新建、检索和编辑，笔记只保留在当前会话。桌面背景用渐变和半透明面板，没开实时背景模糊。

[原生组件](native/src/lib.rs) 只依赖 egui。初始化时调用 `nkg_ui::configure`，在面板里用 `glass`、`search`、`primary`、`slider` 和 `scroll`。已有项目可以用路径依赖引用 `native/`。

### 需要表格或停靠窗口时

模板锁定 egui 0.33.3。下面是兼容版本，按需选择，不用全装。

| 场景 | 组件库 |
| --- | --- |
| 表格、分栏、图片加载 | [egui_extras 0.33.3](https://docs.rs/egui_extras/0.33.3/egui_extras/) |
| 标签拖动、面板停靠 | [egui_dock 0.18.0](https://docs.rs/egui_dock/0.18.0/egui_dock/) |
| 多视口、嵌套网格 | [egui_tiles 0.14.1](https://docs.rs/egui_tiles/0.14.1/egui_tiles/) |

加依赖后用 `cargo tree --manifest-path native/Cargo.toml -d` 检查有没有多份 egui。即使后端同为 wgpu，不同版本的 `egui::Ui` 也不能直接混用。
