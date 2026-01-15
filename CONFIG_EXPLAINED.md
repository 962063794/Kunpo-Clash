# 🔧 企业配置文件 - 配置说明

## ⚠️ 重要提示

本文件用于帮助理解配置文件结构，**请不要直接修改此文件**。  
实际配置文件位置：`src-tauri/resources/enterprise_config.yaml`

---

## 📋 配置文件结构

### 1. 代理节点配置 (proxies)

定义代理服务器的连接信息。

#### 示例 1: V2Ray (VMess) 配置

```yaml
proxies:
  - name: "公司代理服务器"      # 节点名称（可自定义）
    type: vmess                  # 协议类型：vmess, vless, ss, trojan, http等
    server: proxy.company.com    # 服务器地址（IP或域名）
    port: 443                    # 端口号
    uuid: 550e8400-e29b-41d4-a716-446655440000  # V2Ray UUID
    alterId: 0                   # 额外ID（推荐0）
    cipher: auto                 # 加密方式
    tls: true                    # 是否启用TLS
    skip-cert-verify: false      # 是否跳过证书验证（生产环境建议false）
    servername: proxy.company.com  # TLS服务器名称（SNI）
```

**如何生成UUID？**
- Linux/macOS: `uuidgen`
- Windows PowerShell: `[guid]::NewGuid()`
- 在线工具: https://www.uuidgenerator.net/

#### 示例 2: Shadowsocks 配置

```yaml
proxies:
  - name: "公司代理服务器"
    type: ss
    server: 1.2.3.4
    port: 8388
    cipher: chacha20-ietf-poly1305  # 加密方式
    password: "your-strong-password"
```

**常用加密方式：**
- `chacha20-ietf-poly1305` (推荐)
- `aes-256-gcm`
- `aes-128-gcm`

#### 示例 3: Trojan 配置

```yaml
proxies:
  - name: "公司代理服务器"
    type: trojan
    server: proxy.company.com
    port: 443
    password: "your-password"
    sni: proxy.company.com
    skip-cert-verify: false
```

---

### 2. 代理组配置 (proxy-groups)

定义代理策略和分组。

```yaml
proxy-groups:
  # 规则模式：根据规则智能分流
  - name: "规则模式"
    type: select         # 类型：select（手动选择）、fallback（故障转移）、url-test（延迟测试）
    proxies:
      - "公司代理服务器"
      - DIRECT          # DIRECT = 直连，不走代理
    
  # 全局模式：所有流量走代理
  - name: "全局模式"
    type: select
    proxies:
      - "公司代理服务器"
```

**代理组类型说明：**
- `select`: 手动选择节点
- `fallback`: 自动故障转移（一个挂了切换到下一个）
- `url-test`: 自动选择延迟最低的节点
- `load-balance`: 负载均衡

#### 高级示例：故障转移配置

```yaml
proxy-groups:
  - name: "自动切换"
    type: fallback
    proxies:
      - "主代理服务器"
      - "备用代理服务器"
    url: 'http://www.gstatic.com/generate_204'
    interval: 300        # 检测间隔（秒）
```

---

### 3. 分流规则配置 (rules)

定义哪些流量走代理，哪些直连。

```yaml
rules:
  # ===== 1. 公司内网资源（优先级最高） =====
  # IP段规则
  - IP-CIDR,192.168.0.0/16,公司代理服务器    # 匹配192.168.x.x的IP
  - IP-CIDR,10.0.0.0/8,公司代理服务器        # 匹配10.x.x.x的IP
  - IP-CIDR,172.16.0.0/12,公司代理服务器     # 匹配172.16.x.x - 172.31.x.x
  
  # 域名规则
  - DOMAIN-SUFFIX,company.com,公司代理服务器  # 匹配*.company.com
  - DOMAIN,git.company.com,公司代理服务器     # 精确匹配
  - DOMAIN-KEYWORD,internal,公司代理服务器    # 包含关键字的域名
  
  # ===== 2. 局域网直连 =====
  - IP-CIDR,127.0.0.0/8,DIRECT               # 本地回环
  - IP-CIDR,169.254.0.0/16,DIRECT            # 链路本地
  
  # ===== 3. 国内常用服务直连 =====
  - DOMAIN-SUFFIX,qq.com,DIRECT              # 腾讯
  - DOMAIN-SUFFIX,alipay.com,DIRECT          # 支付宝
  - DOMAIN-SUFFIX,taobao.com,DIRECT          # 淘宝
  - DOMAIN-SUFFIX,baidu.com,DIRECT           # 百度
  
  # ===== 4. 国内IP直连（GeoIP规则） =====
  - GEOIP,CN,DIRECT                          # 中国IP直连
  
  # ===== 5. 默认规则（海外） =====
  - MATCH,公司代理服务器                      # 其他所有流量
```

**规则类型说明：**

| 规则类型 | 格式 | 示例 | 说明 |
|---------|------|------|------|
| DOMAIN | `DOMAIN,域名,策略` | `DOMAIN,google.com,PROXY` | 精确匹配域名 |
| DOMAIN-SUFFIX | `DOMAIN-SUFFIX,后缀,策略` | `DOMAIN-SUFFIX,google.com,PROXY` | 匹配*.google.com |
| DOMAIN-KEYWORD | `DOMAIN-KEYWORD,关键字,策略` | `DOMAIN-KEYWORD,google,PROXY` | 域名包含关键字 |
| IP-CIDR | `IP-CIDR,IP段,策略` | `IP-CIDR,192.168.0.0/16,DIRECT` | 匹配IP段 |
| GEOIP | `GEOIP,国家代码,策略` | `GEOIP,CN,DIRECT` | 匹配国家IP |
| MATCH | `MATCH,策略` | `MATCH,PROXY` | 匹配所有（默认规则） |

**规则优先级：** 从上到下匹配，第一个匹配的规则生效。

---

### 4. DNS 配置 (dns)

```yaml
dns:
  enable: true
  listen: :53
  enhanced-mode: fake-ip        # 模式：fake-ip（推荐）或 redir-host
  fake-ip-range: 198.18.0.1/16  # Fake IP 地址池
  
  # 默认DNS（用于解析DNS服务器域名）
  default-nameserver:
    - 223.5.5.5                 # 阿里DNS
    - 119.29.29.29              # 腾讯DNS
  
  # 主DNS服务器
  nameserver:
    - https://doh.pub/dns-query           # 阿里DoH
    - https://dns.alidns.com/dns-query    # 阿里DoH备用
    - 223.5.5.5                           # 阿里UDP
  
  # 代理服务器使用的DNS
  proxy-server-nameserver:
    - https://doh.pub/dns-query
  
  # 回退DNS（国外）
  fallback:
    - https://1.1.1.1/dns-query           # Cloudflare
    - https://8.8.8.8/dns-query           # Google
  
  # 回退过滤器（何时使用回退DNS）
  fallback-filter:
    geoip: true
    geoip-code: CN                        # 非中国IP使用回退DNS
```

**DNS模式说明：**
- `fake-ip`: 为域名返回虚拟IP，性能更好（推荐）
- `redir-host`: 返回真实IP，兼容性更好

---

## 🎯 实际应用场景

### 场景 1：访问公司GitLab

```
用户访问 git.company.com
    ↓
匹配规则：DOMAIN-SUFFIX,company.com,公司代理服务器
    ↓
流量通过代理服务器
    ↓
代理服务器访问公司内网GitLab
```

### 场景 2：访问淘宝

```
用户访问 taobao.com
    ↓
匹配规则：DOMAIN-SUFFIX,taobao.com,DIRECT
    ↓
直接连接（不走代理）
```

### 场景 3：访问Google

```
用户访问 google.com
    ↓
未匹配到直连规则
    ↓
匹配规则：MATCH,公司代理服务器
    ↓
流量通过代理服务器
```

---

## 📝 配置检查清单

在部署前，请确认：

- [ ] 代理服务器地址和端口正确
- [ ] UUID/密码正确
- [ ] 公司IP段完整
- [ ] 公司域名列表完整
- [ ] TLS证书有效（如使用域名）
- [ ] 防火墙规则允许代理端口
- [ ] 代理服务器能访问公司内网
- [ ] GeoIP数据库文件存在

---

## 🔍 调试技巧

### 1. 测试代理连接

```bash
# 测试端口是否开放
telnet proxy.company.com 443

# 测试HTTP代理
curl -x http://127.0.0.1:7890 https://google.com

# 测试SOCKS5代理
curl -x socks5://127.0.0.1:7891 https://google.com
```

### 2. 查看日志

应用日志位置：
- Windows: `%APPDATA%\...\logs\`
- macOS: `~/Library/Logs/...\`
- Linux: `~/.local/share/...\logs\`

### 3. 验证分流规则

访问以下网站测试：
- 国内直连：https://www.baidu.com（应显示本地IP）
- 海外代理：https://ipinfo.io（应显示代理服务器IP）
- 公司内网：http://git.company.com（应能访问）

---

## 📚 参考资料

- [Clash 配置文档](https://github.com/Dreamacro/clash/wiki/configuration)
- [Clash Meta 文档](https://wiki.metacubex.one/)
- [V2Ray 配置指南](https://www.v2ray.com/chapter_02/01_overview.html)
- [Shadowsocks 文档](https://shadowsocks.org/)

---

**最后更新**: 2026-01-14  
**文档版本**: v1.0.0
