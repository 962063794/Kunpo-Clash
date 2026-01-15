# 🚀 企业内网代理 - 快速参考卡片

> **5分钟完成配置和构建**

---

## 📝 第一步：修改配置文件

**文件位置**: `src-tauri/resources/enterprise_config.yaml`

### 必须修改的3个地方：

#### 1. 代理服务器信息（第7-15行）
```yaml
proxies:
  - name: "公司代理服务器"
    server: YOUR_SERVER_IP  # ← 改这里：proxy.company.com
    port: 443               # ← 改这里：实际端口
    uuid: YOUR_UUID         # ← 改这里：实际UUID或密码
```

#### 2. 公司IP段（第35-37行）
```yaml
rules:
  - IP-CIDR,192.168.0.0/16,公司代理服务器  # ← 改这里
  - IP-CIDR,10.0.0.0/8,公司代理服务器      # ← 改这里
```

#### 3. 公司域名（第40-42行）
```yaml
  - DOMAIN-SUFFIX,company.com,公司代理服务器     # ← 改这里
  - DOMAIN-SUFFIX,git.company.com,公司代理服务器  # ← 改这里
```

---

## ⚙️ 第二步：构建应用

```bash
pnpm install
pnpm run prebuild
pnpm run build
```

**输出**:
- Windows: `src-tauri\target\release\bundle\msi\*.msi`
- macOS: `src-tauri/target/release/bundle/dmg/*.dmg`
- Linux: `src-tauri/target/release/bundle/deb/*.deb`

---

## 📦 第三步：分发安装包

将生成的安装包分发给员工，双击安装即可使用。

---

## ✅ 快速测试

安装后访问以下网站验证：

| 网站 | 预期结果 |
|------|----------|
| https://www.baidu.com | 显示本地IP（直连） |
| https://ipinfo.io | 显示代理服务器IP（走代理） |
| 公司内网地址 | 能正常访问（走代理） |

---

## 🔧 常用配置示例

### V2Ray (VMess)
```yaml
type: vmess
server: proxy.company.com
port: 443
uuid: 550e8400-e29b-41d4-a716-446655440000
alterId: 0
cipher: auto
tls: true
```

### Shadowsocks
```yaml
type: ss
server: 1.2.3.4
port: 8388
cipher: chacha20-ietf-poly1305
password: your-password
```

### Trojan
```yaml
type: trojan
server: proxy.company.com
port: 443
password: your-password
sni: proxy.company.com
```

---

## 🎯 企业模式说明

✅ **员工可以**:
- 开启/关闭系统代理
- 切换规则模式/全局模式
- 查看连接和日志

❌ **员工不能**:
- 导入外部配置
- 修改代理设置
- 删除内置配置

---

## 📚 详细文档

- **完整部署指南**: [DEPLOYMENT_GUIDE.md](./DEPLOYMENT_GUIDE.md)
- **配置详解**: [CONFIG_EXPLAINED.md](./CONFIG_EXPLAINED.md)
- **实施总结**: [IMPLEMENTATION_SUMMARY.md](./IMPLEMENTATION_SUMMARY.md)

---

## 🛠 常见问题

**Q: 如何生成UUID？**
```bash
# Linux/macOS
uuidgen

# Windows PowerShell
[guid]::NewGuid()
```

**Q: 如何禁用企业模式（测试用）？**

编辑 `src-tauri/src/config/enterprise.rs` 第6行：
```rust
pub const ENTERPRISE_MODE: bool = false;  // 改为 false
```

**Q: 如何修改应用名称？**

编辑 `src-tauri/tauri.conf.json` 第29行：
```json
"productName": "您的应用名称"
```

---

## 📞 支持

- 📖 查看完整文档
- 📧 联系 IT 支持（修改为实际邮箱）
- 🌐 内部文档（修改为实际地址）

---

**更新日期**: 2026-01-14 | **版本**: v1.0.0
