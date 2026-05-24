#!/bin/bash

# Tauri Windows 打包脚本
# 支持 macOS 上通过不同方式构建 Windows 安装程序

set -e

echo "🐾 Pets - Windows 安装包构建脚本"
echo "=================================="

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 检查是否安装了必要的工具
check_requirements() {
    echo -e "\n${YELLOW}检查构建环境...${NC}"
    
    # 检查 Rust
    if ! command -v rustc &> /dev/null; then
        echo -e "${RED}❌ Rust 未安装${NC}"
        exit 1
    fi
    
    # 检查 Node.js
    if ! command -v node &> /dev/null; then
        echo -e "${RED}❌ Node.js 未安装${NC}"
        exit 1
    fi
    
    # 检查 pnpm
    if ! command -v pnpm &> /dev/null; then
        echo -e "${RED}❌ pnpm 未安装${NC}"
        exit 1
    fi
    
    echo -e "${GREEN}✅ 基础环境检查通过${NC}"
}

# 显示帮助信息
show_help() {
    echo -e "\n使用方法:"
    echo "  ./build-windows.sh [选项]"
    echo ""
    echo "选项:"
    echo "  local     在本地尝试构建 (需要 MinGW-w64)"
    echo "  github    触发 GitHub Actions 构建"
    echo "  docker    使用 Docker 容器构建"
    echo "  help      显示此帮助信息"
    echo ""
    echo "说明:"
    echo "  - local:   需要在 macOS 上安装 MinGW-w64 (brew install mingw-w64)"
    echo "  - github:  推送代码到 GitHub,自动触发 CI/CD 构建"
    echo "  - docker:  使用跨平台 Docker 镜像构建 (需要 Docker Desktop)"
}

# 本地构建 (需要 MinGW)
build_local() {
    echo -e "\n${YELLOW}准备本地 Windows 构建...${NC}"
    
    # 检查 MinGW
    if ! command -v x86_64-w64-mingw32-gcc &> /dev/null; then
        echo -e "${YELLOW}⚠️  MinGW-w64 未安装${NC}"
        echo "正在通过 Homebrew 安装..."
        brew install mingw-w64 || {
            echo -e "${RED}❌ 安装 MinGW-w64 失败${NC}"
            echo -e "${YELLOW}提示: 请手动运行 'brew install mingw-w64'${NC}"
            exit 1
        }
    fi
    
    # 添加 GNU 目标
    echo "添加 Windows GNU 目标..."
    rustup target add x86_64-pc-windows-gnu
    
    # 清理之前的构建
    echo "清理之前的构建..."
    cd src-tauri
    cargo clean
    
    # 构建
    echo -e "\n${GREEN}开始构建 Windows 安装程序...${NC}"
    cd ..
    pnpm tauri build --target x86_64-pc-windows-gnu
    
    echo -e "\n${GREEN}✅ 构建完成!${NC}"
    echo "安装包位置: src-tauri/target/x86_64-pc-windows-gnu/release/bundle/"
}

# 触发 GitHub Actions 构建
trigger_github_actions() {
    echo -e "\n${YELLOW}准备触发 GitHub Actions 构建...${NC}"
    
    # 检查 git 状态
    if [[ -z $(git status -s) ]]; then
        echo -e "${GREEN}✅ 工作区干净${NC}"
    else
        echo -e "${YELLOW}⚠️  检测到未提交的更改${NC}"
        read -p "是否提交并推送? (y/n): " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            git add .
            git commit -m "chore: trigger windows build"
            git push
        else
            echo -e "${YELLOW}跳过提交,仅推送现有代码${NC}"
            git push
        fi
    fi
    
    echo -e "\n${GREEN}✅ 代码已推送${NC}"
    echo -e "${YELLOW}请在 GitHub 上查看构建进度:${NC}"
    echo "https://github.com/YOUR_USERNAME/pets/actions"
    echo ""
    echo "构建完成后,可以在 Actions 页面下载 artifacts"
}

# 使用 Docker 构建
build_docker() {
    echo -e "\n${YELLOW}准备使用 Docker 构建...${NC}"
    
    if ! command -v docker &> /dev/null; then
        echo -e "${RED}❌ Docker 未安装${NC}"
        echo "请访问 https://www.docker.com/products/docker-desktop 下载安装"
        exit 1
    fi
    
    echo "使用 Tauri 官方 Docker 镜像构建..."
    docker run --rm \
        -v "$(pwd):/project" \
        -w /project/src-tauri \
        ghcr.io/tauri-apps/tauri-action:latest \
        bash -c "cargo tauri build --target x86_64-pc-windows-msvc"
    
    echo -e "\n${GREEN}✅ Docker 构建完成!${NC}"
}

# 主逻辑
main() {
    check_requirements
    
    case "${1:-help}" in
        local)
            build_local
            ;;
        github)
            trigger_github_actions
            ;;
        docker)
            build_docker
            ;;
        help|*)
            show_help
            ;;
    esac
}

main "$@"
