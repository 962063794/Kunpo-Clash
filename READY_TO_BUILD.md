# 🎉 企业配置已就绪！

## ✅ 当前状态

已成功将 `RenzheCloud_Clash.yaml` 设置为企业内置配置！

**配置文件位置**: `src-tauri/resources/enterprise_config.yaml`

---

## 📊 当前配置特性

### 代理节点 ✅
- **多个地区节点**：台湾、新加坡、香港、日本、韩国、美国、英国等
- **协议类型**：Shadowsocks (SS)
- **自动选择**：支持 url-test 自动测速选择最快节点

### 分流规则 ✅
已包含以下智能分流：

| 类型 | 示例 | 策略 |
|------|------|------|
| AI 服务 | ChatGPT, Claude | 走代理 |
| YouTube | youtube.com | 走代理 |
| 邮件 | Gmail SMTP/IMAP | 走代理 |
| 广告拦截 | 各类广告域名 | 屏蔽 |
| 国内服务 | GeoIP CN | 直连 |
| 其他 | 未匹配规则 | 走代理 |

### 代理组 ✅
- `🚀 节点选择` - 主策略组
- `🌐 访问官网` - RenzheCloud 官网
- `🤖 AI` - AI 服务专用
- `📹 Youtube油管` - YouTube 专用
- `🇭🇰 香港节点` - 香港地区
- `🇨🇳 台湾节点` - 台湾地区
- `🇯🇵 日本节点` - 日本地区
- `🇸🇬 新加坡节点` - 新加坡地区
- 等等...

---

## 🔧 如何添加公司内网规则

当您需要访问公司内网资源时，编辑配置文件添加规则：

### 步骤 1：编辑配置文件

**文件位置**: `src-tauri/resources/enterprise_config.yaml`

### 步骤 2：在 rules 部分最前面添加

```yaml
rules:
  # ===== 🏢 公司内网规则（添加在最前面，优先级最高） =====
  # 公司IP段
  - IP-CIDR,10.0.0.0/8,🚀 节点选择         # 公司内网IP段1
  - IP-CIDR,192.168.0.0/16,🚀 节点选择    # 公司内网IP段2
  - IP-CIDR,172.16.0.0/12,🚀 节点选择     # 公司内网IP段3
  
  # 公司域名
  - DOMAIN-SUFFIX,company.com,🚀 节点选择          # 公司主域名
  - DOMAIN-SUFFIX,git.company.com,🚀 节点选择     # 公司 GitLab
  - DOMAIN-SUFFIX,jira.company.com,🚀 节点选择    # 公司 Jira
  - DOMAIN-SUFFIX,wiki.company.com,🚀 节点选择    # 公司 Wiki
  
  # ===== 以下是原有规则，保持不变 =====
  - DOMAIN,renzhe.cloud,🌐 访问官网
  # ... 其他规则 ...
```

### 示例说明

假设您的公司：
- 内网IP段: `10.100.0.0/16`
- GitLab 地址: `gitlab.yourcompany.com`
- 内部 Wiki: `wiki.yourcompany.com`

则添加：

```yaml
rules:
  # 公司规则
  - IP-CIDR,10.100.0.0/16,🚀 节点选择
  - DOMAIN-SUFFIX,yourcompany.com,🚀 节点选择
  - DOMAIN,gitlab.yourcompany.com,🚀 节点选择
  - DOMAIN,wiki.yourcompany.com,🚀 节点选择
  
  # 原有规则...
  - DOMAIN,renzhe.cloud,🌐 访问官网
  # ...
```

---

## ⚙️ 立即构建

您现在可以直接构建应用了！

```bash
# 安装依赖（首次需要）
pnpm install

# 预构建（下载 Clash 内核等）
pnpm run prebuild

# 构建应用
pnpm run build
```

**输出位置**:
- Windows: `src-tauri\target\release\bundle\msi\*.msi`
- macOS: `src-tauri/target/release/bundle/dmg/*.dmg`
- Linux: `src-tauri/target/release/bundle/deb/*.deb`

---

## 🚀 开始使用

### 员工端使用说明

1. **安装应用**
   - 双击安装包完成安装

2. **启动应用**
   - 应用会自动加载 RenzheCloud 配置
   - 无需任何额外设置

3. **开启代理**
   - 点击"系统代理"按钮
   - 选择代理模式（推荐"规则模式"）

4. **验证工作**
   - 访问 https://www.baidu.com（国内网站 - 应直连）
   - 访问 https://ipinfo.io（海外网站 - 应走代理）
   - 访问 https://chatgpt.com（AI 服务 - 应走代理）

---

## 📋 企业模式限制

✅ **可以做的**:
- 开启/关闭系统代理
- 切换代理模式（规则/全局）
- 切换节点（在配置的节点组内）
- 查看连接和日志

❌ **不能做的**:
- 导入外部配置
- 修改节点信息
- 删除配置
- 添加新节点

---

## 🎯 典型使用场景

### 场景 1：日常工作
- **策略**: 规则模式
- **效果**: 
  - 国内网站正常直连（速度快）
  - 国外网站自动走代理
  - AI 工具可用（ChatGPT、Claude）

### 场景 2：访问公司内网
- **前提**: 添加了公司内网规则
- **效果**: 
  - 访问公司 GitLab/Jira/Wiki 走代理
  - 代理服务器转发到公司内网

### 场景 3：全局代理（临时）
- **策略**: 切换到"全局模式"
- **效果**: 所有流量走代理（除国内直连规则）

---

## 🔍 测试检查清单

构建完成后，建议测试：

- [ ] 应用能正常启动
- [ ] 配置自动加载（显示 RenzheCloud 节点）
- [ ] 系统代理可开启/关闭
- [ ] 规则模式和全局模式可切换
- [ ] 导入配置按钮被禁用 ✓
- [ ] 访问百度（国内）- 显示本地IP
- [ ] 访问 Google（海外）- 显示代理IP
- [ ] 访问 ChatGPT - 能正常访问
- [ ] 查看连接页面 - 有活跃连接

---

## 📚 相关文档

- [完整部署指南](./DEPLOYMENT_GUIDE.md)
- [配置文件详解](./CONFIG_EXPLAINED.md)
- [实施总结](./IMPLEMENTATION_SUMMARY.md)
- [快速参考](./QUICK_REFERENCE.md)

---

## 🆘 常见问题

### Q: 为什么选择 RenzheCloud 配置？

A: 这个配置：
- ✅ 包含多个稳定的 Shadowsocks 节点
- ✅ 已有完善的分流规则
- ✅ 支持国内直连（GeoIP）
- ✅ 无需额外部署代理服务器

### Q: 代理节点稳定吗？

A: RenzheCloud 是一个商业机场服务，节点稳定性取决于：
- 订阅是否有效
- 服务商的运维质量
- 建议定期检查订阅状态

### Q: 如何更新节点列表？

A: 企业模式下配置已锁定，更新节点需要：
1. 获取最新的 RenzheCloud 配置文件
2. 替换 `src-tauri/resources/enterprise_config.yaml`
3. 重新构建应用
4. 分发新版本给员工

### Q: 可以使用自己的代理服务器吗？

A: 可以！编辑配置文件，将 `proxies` 部分替换为您自己的节点信息。

### Q: 配置太大了（54000+ 行）？

A: 这个配置包含大量规则和节点，如需精简：
1. 删除不需要的地区节点
2. 删除不需要的域名规则
3. 保留必要的 GeoIP 规则

---

## 📞 技术支持

- 查看日志：应用数据目录 `/logs/`
- 配置文件：`src-tauri/resources/enterprise_config.yaml`
- 问题排查：参考 [DEPLOYMENT_GUIDE.md](./DEPLOYMENT_GUIDE.md) 的故障排查章节

---

**配置更新**: 2026-01-14  
**状态**: ✅ 就绪，可直接构建使用  
**下一步**: 运行 `pnpm run build` 开始构建
