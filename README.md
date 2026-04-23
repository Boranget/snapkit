# SnapKit - 跨平台截图贴图工具

一个类似 Snipaste 的跨平台截图/贴图工具，使用 Rust + Tauri 2.0 + Vue 3 技术栈开发。

## 🚀 功能特性

- ✅ **截图功能** - 全屏截图、区域截图、多显示器支持
- 📌 **贴图功能** - 将截图固定在屏幕最上层
- 🎨 **标注工具** - 箭头、矩形、圆形、文字、马赛克
- 📋 **历史记录** - 自动保存截图历史
- ⌨️ **全局热键** - 自定义快捷键
- 🌍 **跨平台** - 支持 Windows、macOS、Linux

## 📦 技术栈

| 层级 | 技术 |
|------|------|
| 后端 | Rust + Tauri 2.0 |
| 前端 | Vue 3 + TypeScript |
| 状态管理 | Pinia |
| 绘图 | Konva.js (vue-konva) |
| 构建工具 | Vite |

## 🛠️ 开发环境要求

- Node.js >= 18
- Rust >= 1.70
- pnpm (推荐) 或 npm/yarn

### Windows 额外要求
- Visual Studio Build Tools (C++)

## 🚦 快速开始

```bash
# 1. 安装依赖
pnpm install

# 2. 开发模式
pnpm tauri:dev

# 3. 构建发布版本
pnpm tauri:build
```

## 📁 项目结构

```
snapkit/
├── src/                    # Vue 前端源码
│   ├── components/         # Vue 组件
│   ├── views/             # 页面组件
│   ├── stores/            # Pinia 状态管理
│   ├── styles/            # 样式文件
│   └── utils/             # 工具函数
├── src-tauri/             # Rust 后端源码
│   ├── src/
│   │   ├── main.rs        # 入口文件
│   │   ├── lib.rs         # 库导出
│   │   ├── screenshot.rs  # 截图功能
│   │   ├── clipboard.rs   # 剪贴板功能
│   │   └── app.rs         # 应用信息
│   ├── Cargo.toml         # Rust 依赖
│   └── tauri.conf.json    # Tauri 配置
├── package.json
├── vite.config.ts
└── tsconfig.json
```

## 🎯 当前进度

- ✅ 项目初始化完成
- ✅ 基础结构搭建完成
- ✅ 前端构建成功
- 🚧 核心功能开发中...

## 📝 License

MIT
