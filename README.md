# bobotyping 萝卜打字

> 一个五月天萝卜（Bobo）打字的桌宠，陪伴你的每一次敲击。
> A Mayday Radish (Bobo) typing desktop pet that accompanies your every keystroke.

![Bobo Preview](public/bobo_body.PNG)

## ✨ 特性 (Features)

- **全局按键同步**：萝卜的打字动作会根据你的真实键盘输入实时同步。
- **置顶显示**：始终在窗口最前端，陪伴你的工作与学习。
- **透明背景**：无边框设计，完美融入你的桌面。
- **可交互性**：
  - **拖拽**：鼠标左键按住即可在桌面任意位置移动。
  - **缩放**：使用鼠标滚轮即可调整萝卜的大小。
  - **装饰边框**：双击萝卜可切换装饰边框（5秒后自动隐藏）。
- **轻量级**：基于 Tauri 2.0 开发，占用资源极低。

## 🚀 安装 (Installation)

你可以从 [Releases](https://github.com/leedusty91-prog/bobotyping/releases) 页面下载适合你系统的安装包：

- **macOS**: 下载 `.dmg` 文件，安装后将 `bobotyping` 拖入应用程序。
- **Windows**: 下载 `.msi` 或 `.exe` 文件进行安装。

> **注意 (Note)**: 由于未进行开发者签名，macOS 用户在第一次打开时可能需要前往 `系统设置 > 隐私与安全性` 允许运行。

## 🛠️ 开发 (Development)

如果你想在本地运行或参与开发：

1. **环境准备**：
   - 安装 [Rust](https://www.rust-lang.org/)
   - 安装 [Node.js](https://nodejs.org/) (建议 v20+)
   - (macOS 专用) `xcode-select --install`

2. **克隆仓库**：
   ```bash
   git clone https://github.com/leedusty91-prog/bobotyping.git
   cd bobotyping
   ```

3. **安装依赖**：
   ```bash
   npm install
   ```

4. **启动开发服务器**：
   ```bash
   npm run tauri dev
   ```

5. **构建安装包**：
   ```bash
   npm run tauri build
   ```

## 📄 开源协议 (License)

[MIT](LICENSE) © [leedusty](https://github.com/leedusty91-prog)

---

*Made with ❤️ for Mayday fans.*
