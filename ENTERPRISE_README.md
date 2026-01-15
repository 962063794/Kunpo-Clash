# 企业内网代理客户端 - 快速配置

> 基于 Clash Verge Rev 定制的企业版本，配置锁定，智能分流

## 快速开始

### 1. 修改配置文件

编辑 `src-tauri/resources/enterprise_config.yaml`，替换以下占位符：

```yaml
proxies:
  - name: "公司代理服务器"
    server: YOUR_SERVER_IP  # ← 替换为实际服务器地址
    port: 443              # ← 替换为实际端口
    uuid: YOUR_UUID        # ← 替换为实际UUID或密码

rules:
  # 添加公司IP段
  - IP-CIDR,192.168.0.0/16,公司代理服务器  # ← 替换为实际IP段
  
  # 添加公司域名
  - DOMAIN-SUFFIX,company.com,公司代理服务器  # ← 替换为实际域名
```

### 2. 构建应用

```bash
pnpm install
pnpm run prebuild
pnpm run build
```

输出文件位置：
- Windows: `src-tauri/target/release/bundle/msi/*.msi`
- macOS: `src-tauri/target/release/bundle/dmg/*.dmg`  
- Linux: `src-tauri/target/release/bundle/deb/*.deb`

### 3. 部署

将构建好的安装包分发给员工安装即可。

---

## 配置说明

### 代理协议配置示例

**V2Ray (VMess):**
```yaml
type: vmess
server: proxy.company.com
port: 443
uuid: your-uuid-here
alterId: 0
cipher: auto
tls: true
```

**Shadowsocks:**
```yaml
type: ss
server: proxy.company.com
port: 8388
cipher: chacha20-ietf-poly1305
password: your-password-here
```

**Trojan:**
```yaml
type: trojan
server: proxy.company.com
port: 443
password: your-password-here
sni: proxy.company.com
skip-cert-verify: false
```

### 分流规则说明

```yaml
rules:
  # 1. 公司资源走代理（优先级最高）
  - IP-CIDR,10.0.0.0/8,公司代理服务器
  - DOMAIN-SUFFIX,company.com,公司代理服务器
  
  # 2. 国内网站直连
  - GEOIP,CN,DIRECT
  
  # 3. 其他（海外）走代理
  - MATCH,公司代理服务器
```

---

## 企业模式说明

当前配置已启用企业锁定模式，用户将无法：
- ❌ 导入外部配置
- ❌ 修改代理设置
- ❌ 删除内置配置

如需禁用（测试用），修改 `src-tauri/src/config/enterprise.rs`：
```rust
pub const ENTERPRISE_MODE: bool = false;  // 改为 false
```

---

## 常见问题

**Q: 如何更新配置？**  
A: 修改配置文件后重新构建，分发新版本

**Q: 如何验证代理工作？**  
A: 访问 https://ipinfo.io 查看IP，或查看应用"连接"页面

**Q: 国内网站变慢？**  
A: 检查 GeoIP 规则是否生效，确保 `geoip.dat` 文件存在

---

## 详细文档

完整部署指南请查看：[DEPLOYMENT_GUIDE.md](./DEPLOYMENT_GUIDE.md)

---

## 技术栈

- **后端**: Rust + Tauri 2  
- **前端**: React 19 + TypeScript + Material-UI  
- **代理核心**: Clash Meta (mihomo)  

---

## 许可证

基于 GPL-3.0 许可证，企业内部使用需遵循开源协议。
