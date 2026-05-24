# Windows 安装包构建指南

本文档说明如何在 macOS 上为 Pets 应用构建 Windows 安装程序。

## 📋 前置要求

- macOS 系统
- Rust 工具链 (已安装)
- Node.js 和 pnpm (已安装)
- Git

## 🚀 构建方式

### 方式一:GitHub Actions (推荐) ⭐

这是最简单、最可靠的方式,无需在本地配置复杂的交叉编译环境。

#### 步骤:

1. **推送代码到 GitHub**
   ```bash
   git add .
   git commit -m "chore: add windows build support"
   git push
   ```

2. **自动触发构建**
   - 推送到 `main` 或 `master` 分支会自动触发 Windows 构建
   - 或者手动触发: 在 GitHub 仓库的 Actions 页面点击 "Run workflow"

3. **下载安装包**
   - 进入 GitHub Actions 页面
   - 找到最新的构建任务
   - 下载 `windows-installers` artifact
   - 包含 `.exe` (NSIS) 和 `.msi` 两种格式

#### 优点:
- ✅ 无需配置本地环境
- ✅ 使用原生 Windows 环境构建,兼容性最好
- ✅ 自动化,每次提交都会构建
- ✅ 支持版本标签触发

---

### 方式二:本地构建 (需要 MinGW-w64)

如果你需要在本地快速测试,可以使用此方式。

#### 步骤:

1. **安装 MinGW-w64**
   ```bash
   brew install mingw-w64
   ```

2. **添加 Rust Windows 目标**
   ```bash
   rustup target add x86_64-pc-windows-gnu
   ```

3. **运行构建脚本**
   ```bash
   ./build-windows.sh local
   ```

#### 注意事项:
- ⚠️ 使用 GNU 工具链,可能与 MSVC 有细微差异
- ⚠️ 首次构建需要下载大量依赖
- ⚠️ 某些 Windows 特定功能可能无法完全测试

---

### 方式三:Docker 构建

使用 Tauri 官方提供的 Docker 镜像进行跨平台构建。

#### 步骤:

1. **安装 Docker Desktop for Mac**
   - 下载地址: https://www.docker.com/products/docker-desktop

2. **运行构建脚本**
   ```bash
   ./build-windows.sh docker
   ```

#### 优点:
- ✅ 环境隔离,不影响本地系统
- ✅ 可复现的构建环境

#### 缺点:
- ⚠️ 需要安装 Docker (占用空间较大)
- ⚠️ 首次拉取镜像较慢

---

## 📦 生成的文件

构建完成后会生成以下文件:

### NSIS 安装程序 (推荐)
- 文件名: `pets_x.x.x_x64-setup.exe`
- 位置: `src-tauri/target/x86_64-pc-windows-*/release/bundle/nsis/`
- 特点: 体积小,安装速度快,支持自定义安装路径

### MSI 安装程序
- 文件名: `pets_x.x.x_x64_en-US.msi`
- 位置: `src-tauri/target/x86_64-pc-windows-*/release/bundle/msi/`
- 特点: 企业级部署标准格式,支持组策略分发

---

## 🔧 配置说明

### tauri.conf.json 中的 Windows 配置

```json
{
  "bundle": {
    "targets": ["nsis", "msi", "dmg", "app"],
    "windows": {
      "certificateThumbprint": null,
      "digestAlgorithm": "sha256",
      "timestampUrl": "",
      "webviewInstallMode": {
        "type": "embedBootstrapper"
      }
    }
  }
}
```

- **targets**: 指定打包格式,包括 Windows (nsis, msi) 和 macOS (dmg, app)
- **webviewInstallMode**: 嵌入 WebView2 引导程序,确保在没有 WebView2 的系统上也能运行

---

## ❓ 常见问题

### Q1: 为什么不在 macOS 上直接交叉编译?
A: Tauri 基于 WebView2,Windows 版本需要 MSVC 工具链和 Windows SDK,在 macOS 上配置复杂且容易出错。推荐使用 CI/CD 或虚拟机。

### Q2: 构建失败怎么办?
A: 
- 检查网络连接 (需要下载 Rust crates 和 npm 包)
- 清理缓存后重试: `cd src-tauri && cargo clean && cd .. && pnpm tauri build`
- 查看 GitHub Actions 日志获取详细错误信息

### Q3: 如何自定义安装包图标?
A: 替换 `src-tauri/icons/icon.ico` 文件,然后重新构建。建议使用 256x256 或更高分辨率的 ICO 文件。

### Q4: 能否同时构建 macOS 和 Windows 版本?
A: 可以!GitHub Actions 工作流可以扩展为多平台并行构建。当前配置已包含 macOS 打包目标 (dmg, app)。

---

## 📚 相关资源

- [Tauri 官方文档 - Cross Compilation](https://tauri.app/v2/guides/building/cross-platform/)
- [Tauri GitHub Actions](https://github.com/tauri-apps/tauri-action)
- [MinGW-w64 项目](https://www.mingw-w64.org/)

---

## 🤝 贡献

如果你改进了构建流程或发现了问题,欢迎提交 PR!
