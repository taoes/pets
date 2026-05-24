# Windows 打包快速指南 🚀

## ✅ 已完成的配置

1. **Rust 目标平台**: 已添加 `x86_64-pc-windows-msvc`
2. **Tauri 配置**: 已更新支持 NSIS 和 MSI 格式
3. **GitHub Actions**: 已创建自动化构建工作流
4. **构建脚本**: 已创建支持多种方式的本地脚本

## 🎯 三种构建方式对比

| 方式 | 难度 | 速度 | 推荐场景 |
|------|------|------|----------|
| GitHub Actions | ⭐ 简单 | 中 (5-10分钟) | ✅ 生产环境、正式发布 |
| 本地 MinGW | ⭐⭐ 中等 | 快 (2-5分钟) | 快速测试、开发调试 |
| Docker | ⭐⭐⭐ 复杂 | 慢 (首次拉取镜像) | 环境隔离、CI/CD |

## 📝 立即开始

### 方式一:GitHub Actions (推荐)

```bash
# 1. 提交代码
git add .
git commit -m "feat: add windows build support"

# 2. 推送到 GitHub
git push

# 3. 在 GitHub Actions 页面查看进度
# https://github.com/YOUR_USERNAME/pets/actions
```

**下载位置**: Actions → 最新构建 → Artifacts → `windows-installers`

---

### 方式二:本地构建

```bash
# 1. 安装 MinGW (仅首次需要)
brew install mingw-w64

# 2. 运行构建
./build-windows.sh local

# 3. 查找生成的文件
ls src-tauri/target/x86_64-pc-windows-gnu/release/bundle/
```

---

### 方式三:Docker

```bash
# 确保已安装 Docker Desktop
./build-windows.sh docker
```

---

## 📦 生成的文件

```
src-tauri/target/x86_64-pc-windows-*/release/bundle/
├── nsis/
│   └── pets_x.x.x_x64-setup.exe     # NSIS 安装程序 (推荐)
└── msi/
    └── pets_x.x.x_x64_en-US.msi      # MSI 安装程序
```

## 🔍 验证构建

在 Windows 系统上测试:
1. 双击 `.exe` 或 `.msi` 文件
2. 按照安装向导完成安装
3. 启动应用,检查宠物是否正常显示

## ❗ 注意事项

- ⚠️ Windows 版本需要 WebView2 Runtime (大多数 Win10/11 已预装)
- ⚠️ 透明窗口在 Windows 上可能需要启用亚克力效果
- ⚠️ 首次构建会下载大量依赖,请确保网络畅通

## 📚 详细文档

完整说明请查看: [WINDOWS_BUILD.md](./WINDOWS_BUILD.md)

## 🆘 遇到问题?

1. 检查 [WINDOWS_BUILD.md](./WINDOWS_BUILD.md) 的常见问题部分
2. 查看 GitHub Actions 日志
3. 清理缓存重试: `cd src-tauri && cargo clean`

---

**祝你构建顺利! 🎉**
