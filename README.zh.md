<div align="center">
<img width="1408" height="704" alt="SSSGitTemplateCN" src="https://github.com/user-attachments/assets/a9a57645-0fa9-4b04-bfda-a775df472d85" />
  <h1>SmartySloppyShot</h1>
  <p><b>一款通过氛围编程（Vibe Coding）打造的截图工具，可在同一窗口添加备注并发送到聊天应用。</b></p>
  <p><a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh.md">简体中文</a> · <a href="README.es.md">Español</a></p>
  <p>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/stargazers"><img src="https://img.shields.io/github/stars/JkWindWidos/SmartySloppyShot?style=flat-square&amp;color=eab308&amp;label=stars" alt="Stars" /></a>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/network/members"><img src="https://img.shields.io/github/forks/JkWindWidos/SmartySloppyShot?style=flat-square&amp;color=84cc16" alt="Forks" /></a>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/issues"><img src="https://img.shields.io/github/issues/JkWindWidos/SmartySloppyShot?style=flat-square&amp;color=0284c7" alt="Issues" /></a>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/pulls"><img src="https://img.shields.io/github/issues-pr/JkWindWidos/SmartySloppyShot?style=flat-square&amp;color=f97316" alt="Pull requests" /></a>
 <a href="https://github.com/JkWindWidos/SmartySloppyShot/blob/main/LICENSE"><img src="https://img.shields.io/github/license/JkWindWidos/SmartySloppyShot?style=flat-square&amp;color=97ca00&amp;label=license" alt="License" /></a>
  </p>
  <p>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/releases/latest"><img src="https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge" alt="Windows x64" /></a>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/releases/download/v0.1.1/SmartySloppyShot-0.1.1-x86_64-unknown-linux-gnu.tar.gz"><img src="https://img.shields.io/badge/Linux-TEST-EAB308?style=for-the-badge&amp;logo=linux&amp;logoColor=black" alt="Linux test" /></a>
    <img src="https://img.shields.io/badge/macOS-COMING_SOON-555555?style=for-the-badge&amp;logo=apple" alt="macOS — 尚未发布" />
  </p>
  <p>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/releases/latest"><img src="https://img.shields.io/github/v/release/JkWindWidos/SmartySloppyShot?style=flat-square&amp;color=f97316&amp;label=version" alt="Version" /></a>
    <a href="https://github.com/JkWindWidos/SmartySloppyShot/releases"><img src="https://img.shields.io/github/downloads/JkWindWidos/SmartySloppyShot/total?style=flat-square&amp;color=22c55e" alt="Downloads" /></a>
    </div>
    
> [!TIP]
> **选择所需的屏幕区域，添加问题或说明。SmartySloppyShot (SSS) 会将截图和文字附加到所选应用的消息中，方便快速展示错误、讨论界面、针对截图提问或以图搜图。**

## 📃 功能

| | |
| --- | --- |
| **💬 发送** | 支持 Codex、Claude、Gemini、Google AI、Telegram、Discord、Yandex 图片搜索和翻译工具。可用模式因服务而异。Telegram 支持自动发送或发送前预览。Discord 需要 Webhook（仍在完善中）。 |
| **📷 截图** | 矩形区域、任意形状区域、当前屏幕或所有显示器。 |
| **✏️ 标注** | 画笔、图形、文字、马赛克和裁剪。 |
| **⚡ 快速复制** | 选择区域后立即将截图复制到剪贴板。点击预览即可打开编辑器。 |
| **🔤 文本工具** | 截图文字识别、翻译和备注模板。 |
| **⚙️ 自定义** | 可固定常用工具和应用，并自定义工具本身。界面支持俄语、英语、西班牙语和简体中文。 |

## 💾 安装

**[下载 Windows x64 版本](https://github.com/JkWindWidos/SmartySloppyShot/releases/latest)** · [所有发行版本](https://github.com/JkWindWidos/SmartySloppyShot/releases)

1. 在 Assets 中选择 Windows x64 安装程序，运行并打开 SmartySloppyShot。
2. 按下 **Print Screen** 并选择区域。
3. 添加备注并选择应用。

| 快捷键 | 操作 |
| --- | --- |
| `Print Screen` | 屏幕截图（默认） |
| `Ctrl+C` | 复制截图 |
| `Ctrl+S` | 保存 PNG |

> [!WARNING]
> 安装程序包含卸载程序。可执行文件尚未进行数字签名，因此 Windows 和杀毒软件可能会显示警告。

## 🖥️ 支持平台

| 平台 | 状态 |
| --- | --- |
| Windows x64 | 安装版和便携版可在 [Releases](https://github.com/JkWindWidos/SmartySloppyShot/releases/latest) 中获取。 |
| Linux x64 | [下载 0.1.1 测试版](https://github.com/JkWindWidos/SmartySloppyShot/releases/download/v0.1.1/SmartySloppyShot-0.1.1-x86_64-unknown-linux-gnu.tar.gz)。 |
| macOS (Apple Silicon 和 Intel) | 移植工作已完成，`.app` 安装包尚未发布。 |

Linux 和 macOS 支持截图、裁剪、添加备注以及发送至 Codex、Claude、Gemini 和 Google AI 的网页版。发送前需要在独立的 Chromium 用户配置中登录所选服务。

## 😕 反馈

如果遇到问题，请注明操作系统、SSS 版本以及发生错误的操作步骤。

**[打开 Issues](https://github.com/JkWindWidos/SmartySloppyShot/issues)**

---

<div align="center">
  <sub>SmartySloppyShot · SSS</sub>
</div>
