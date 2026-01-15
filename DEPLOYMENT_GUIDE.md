# 企业内网代理客户端 - 部署与配置指南

## 目录

1. [概述](#概述)
2. [准备工作](#准备工作)
3. [配置步骤](#配置步骤)
4. [构建与打包](#构建与打包)
5. [部署与分发](#部署与分发)
6. [使用说明](#使用说明)
7. [常见问题](#常见问题)

---

## 概述

本项目基于 Clash Verge Rev 定制，专为公司内网使用。主要特性：

- ✅ **配置锁定**：禁止员工修改代理配置、导入外部订阅
- ✅ **智能分流**：国内网站直连，公司内网资源和海外资源走代理
- ✅ **内置配置**：代理服务器和规则预先配置，员工无需手动设置
- ✅ **简化界面**：隐藏不需要的功能入口，只保留必要操作

---

## 准备工作

### 1. 代理服务器部署

在公司海外云服务器上部署代理服务。推荐方案：

#### 方案 A：V2Ray/Xray (推荐)

```bash
# 使用一键安装脚本
bash <(curl -L https://raw.githubusercontent.com/v2fly/fhs-install-v2ray/master/install-release.sh)

# 配置示例 (/usr/local/etc/v2ray/config.json)
{
  "inbounds": [{
    "port": 443,
    "protocol": "vmess",
    "settings": {
      "clients": [{
        "id": "YOUR-UUID-HERE",  # 使用 uuidgen 生成
        "alterId": 0
      }]
    },
    "streamSettings": {
      "network": "tcp",
      "security": "tls",
      "tlsSettings": {
        "certificates": [{
          "certificateFile": "/path/to/cert.pem",
          "keyFile": "/path/to/key.pem"
        }]
      }
    }
  }],
  "outbounds": [{
    "protocol": "freedom"
  }]
}

# 启动服务
systemctl start v2ray
systemctl enable v2ray
```

#### 方案 B：Shadowsocks

```bash
# 安装
apt update && apt install shadowsocks-libev -y

# 配置文件 (/etc/shadowsocks-libev/config.json)
{
  "server": "0.0.0.0",
  "server_port": 8388,
  "password": "YOUR_STRONG_PASSWORD",
  "method": "chacha20-ietf-poly1305",
  "timeout": 300
}

# 启动
systemctl start shadowsocks-libev
systemctl enable shadowsocks-libev
```

### 2. 收集必要信息

完成代理服务器部署后，记录以下信息：

| 项目 | 示例 | 说明 |
|------|------|------|
| 服务器地址 | `proxy.company.com` 或 `1.2.3.4` | 海外云服务器IP或域名 |
| 端口 | `443` | 代理服务端口 |
| 协议类型 | `vmess` / `ss` | 代理协议 |
| UUID/密码 | `xxxxx-xxxx-xxx-xxx` | 身份验证信息 |
| 公司IP段 | `192.168.0.0/16`, `10.0.0.0/8` | 公司内网IP范围 |
| 公司域名 | `git.company.com`, `*.internal.company.com` | 公司内部域名 |

---

## 配置步骤

### 步骤 1：修改企业配置文件

编辑 `src-tauri/resources/enterprise_config.yaml`：

```yaml
# 1. 修改代理节点配置
proxies:
  - name: "公司代理服务器"
    type: vmess  # 根据实际情况修改：vmess, vless, ss, trojan
    server: YOUR_SERVER_IP  # 替换：proxy.company.com 或 1.2.3.4
    port: 443  # 替换为实际端口
    uuid: YOUR_UUID  # 替换为实际UUID（V2Ray）或密码（SS）
    alterId: 0
    cipher: auto
    tls: true
    skip-cert-verify: false  # 生产环境建议 false
    # servername: proxy.company.com  # 使用域名时取消注释

# 2. 添加公司IP段
rules:
  # 公司内网IP段 - 走代理
  - IP-CIDR,192.168.0.0/16,公司代理服务器  # 替换为实际IP段
  - IP-CIDR,10.0.0.0/8,公司代理服务器
  - IP-CIDR,172.16.0.0/12,公司代理服务器
  
  # 公司域名 - 走代理
  - DOMAIN-SUFFIX,company.com,公司代理服务器  # 替换为实际域名
  - DOMAIN-SUFFIX,git.company.com,公司代理服务器
  - DOMAIN-SUFFIX,jira.company.com,公司代理服务器
  # 继续添加其他公司域名...
```

#### Shadowsocks 配置示例：

```yaml
proxies:
  - name: "公司代理服务器"
    type: ss
    server: proxy.company.com
    port: 8388
    cipher: chacha20-ietf-poly1305
    password: YOUR_PASSWORD
```

### 步骤 2：调整企业模式开关（可选）

如果需要临时禁用企业模式（用于测试），编辑 `src-tauri/src/config/enterprise.rs`：

```rust
/// 设置为 false 可以禁用企业锁定模式
pub const ENTERPRISE_MODE: bool = true;  // 改为 false 禁用
```

### 步骤 3：品牌定制（可选）

#### 3.1 修改应用名称

编辑 `src-tauri/tauri.conf.json`：

```json
{
  "productName": "公司网络助手",  // 修改为您的应用名称
  "identifier": "com.yourcompany.network-client",  // 修改为您的包标识符
  "bundle": {
    "publisher": "您的公司名称",
    "copyright": "© 2026 您的公司 版权所有"
  }
}
```

#### 3.2 替换应用图标

准备以下尺寸的图标文件（PNG 格式）：

```
src-tauri/icons/
├── 32x32.png
├── 128x128.png
├── 128x128@2x.png
├── icon.icns     (macOS)
└── icon.ico      (Windows)
```

可以使用在线工具生成：https://www.icoconverter.com/

#### 3.3 修改关于页面信息

编辑 `src/pages/settings.tsx`，查找 "关于" 部分并修改公司信息。

---

## 构建与打包

### 前置要求

- **Node.js**: 18.x 或更高版本
- **pnpm**: 8.x 或更高版本
- **Rust**: 1.70 或更高版本
- **Tauri CLI**: 自动通过 pnpm 安装

#### Windows 额外要求：
- Visual Studio 2019/2022 (C++ 开发工具)
- WebView2 Runtime

#### macOS 额外要求：
- Xcode Command Line Tools

#### Linux 额外要求：
```bash
# Ubuntu/Debian
sudo apt install libwebkit2gtk-4.0-dev \
  build-essential \
  curl \
  wget \
  libssl-dev \
  libgtk-3-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

### 构建步骤

```bash
# 1. 克隆项目（如果是新环境）
cd d:\Project\clash-verge-rev

# 2. 安装依赖
pnpm install

# 3. 预构建（下载 Clash 内核等资源）
pnpm run prebuild

# 4. 构建生产版本
pnpm run build

# 输出位置：
# Windows: src-tauri/target/release/bundle/msi/*.msi
# macOS: src-tauri/target/release/bundle/dmg/*.dmg
# Linux: src-tauri/target/release/bundle/deb/*.deb
```

### 快速构建（开发测试用）

```bash
# 使用 fast-release 配置，构建速度更快但未优化
pnpm run build:fast
```

---

## 部署与分发

### 方式 1：手动分发

1. 将构建好的安装包复制到共享文件夹或内部下载服务器
2. 员工手动下载并安装

### 方式 2：企业软件管理系统

如果公司使用 SCCM、Jamf、Puppet 等软件管理系统：

```powershell
# Windows 静默安装示例
msiexec /i "CompanyProxy_1.0.0_x64.msi" /quiet /norestart

# macOS 安装示例
sudo installer -pkg "CompanyProxy_1.0.0_x64.pkg" -target /
```

### 方式 3：自动更新（可选）

如需启用自动更新功能：

1. 搭建更新服务器（托管 update.json 文件）
2. 修改 `src-tauri/tauri.conf.json` 中的 `updater.endpoints`
3. 生成并配置签名密钥

---

## 使用说明

### 员工端操作指南

1. **安装应用**
   - Windows: 双击 `.msi` 文件安装
   - macOS: 打开 `.dmg` 文件，拖拽到应用程序文件夹
   - Linux: `sudo dpkg -i *.deb`

2. **首次启动**
   - 应用会自动加载内置的企业配置
   - 无需任何额外设置

3. **日常使用**
   - **启动代理**：点击"系统代理"按钮开启
   - **切换模式**：
     - 规则模式：国内直连，公司内网+海外走代理（推荐）
     - 全局模式：所有流量走代理（特殊情况使用）
   - **查看连接**：在"连接"页面查看当前活跃连接
   - **查看日志**：在"日志"页面排查问题

4. **限制说明**（企业模式）
   - ❌ 无法导入外部配置文件
   - ❌ 无法修改代理服务器信息
   - ❌ 无法手动添加节点
   - ✅ 可以切换规则/全局模式
   - ✅ 可以开启/关闭系统代理

---

## 常见问题

### Q1: 如何验证代理是否工作？

**方法 1：访问测试网站**
- 访问 https://ipinfo.io 查看IP是否为代理服务器IP
- 访问 https://www.google.com 验证海外访问

**方法 2：查看连接页面**
- 打开应用的"连接"页面
- 查看是否有活跃连接通过代理

### Q2: 无法访问公司内网资源

**检查清单：**
1. 确认已将公司IP段添加到配置文件的 `rules` 部分
2. 检查代理服务器是否能访问公司内网（网络路由配置）
3. 查看日志页面是否有错误提示

### Q3: 国内网站访问变慢

**原因：**配置文件中的 GeoIP 规则可能未生效

**解决：**
1. 确认 `geoip.dat` 和 `geosite.dat` 文件存在
2. 重新构建并安装应用
3. 如问题持续，手动添加常用国内域名到 `DIRECT` 规则

### Q4: 如何更新配置文件？

**企业模式下的配置更新：**

1. 修改源代码中的 `enterprise_config.yaml`
2. 重新构建应用
3. 分发新版本给员工

**临时更新方法（管理员）：**
```bash
# 配置文件位置
Windows: C:\Users\<用户名>\AppData\Roaming\io.github.clash-verge-rev.clash-verge-rev\profiles\enterprise.yaml
macOS: ~/Library/Application Support/io.github.clash-verge-rev.clash-verge-rev/profiles/enterprise.yaml
Linux: ~/.config/io.github.clash-verge-rev.clash-verge-rev/profiles/enterprise.yaml
```

### Q5: 如何禁用企业模式（测试用）？

编辑 `src-tauri/src/config/enterprise.rs`：

```rust
pub const ENTERPRISE_MODE: bool = false;  // 设为 false
```

然后重新构建应用。

### Q6: 代理服务器挂了怎么办？

**短期方案：**
- 切换到"直连模式"（如有）
- 员工暂时关闭系统代理

**长期方案：**
- 配置多个代理节点作为备份
- 使用负载均衡或故障转移

```yaml
proxy-groups:
  - name: "公司代理服务器"
    type: fallback  # 故障转移
    proxies:
      - "主代理服务器"
      - "备用代理服务器"
    url: 'http://www.gstatic.com/generate_204'
    interval: 300
```

---

## 技术支持

### 日志收集

如需排查问题，收集以下日志：

**Windows:**
```
C:\Users\<用户名>\AppData\Roaming\io.github.clash-verge-rev.clash-verge-rev\logs\
```

**macOS:**
```
~/Library/Logs/io.github.clash-verge-rev.clash-verge-rev/
```

**Linux:**
```
~/.local/share/io.github.clash-verge-rev.clash-verge-rev/logs/
```

### 联系方式

- IT 支持邮箱：it-support@company.com（替换为实际邮箱）
- 内部文档：http://wiki.company.com/network-guide（替换为实际地址）

---

## 附录

### A. 配置文件完整示例

参考 `src-tauri/resources/enterprise_config.yaml`

### B. 代理协议对照表

| 协议 | 安全性 | 速度 | 适用场景 |
|------|--------|------|----------|
| VMess | 高 | 中 | 通用，推荐 |
| VLESS | 高 | 高 | 高性能需求 |
| Shadowsocks | 中 | 高 | 简单场景 |
| Trojan | 高 | 高 | 高安全需求 |

### C. 端口建议

- `443`: HTTPS 端口，不易被封锁（推荐）
- `80`: HTTP 端口
- `8080`, `8388`: 常用代理端口

---

**文档版本**: v1.0.0  
**最后更新**: 2026-01-14  
**维护者**: IT 部门
