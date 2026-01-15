/// 企业配置模块
/// 用于管理内置的企业配置文件和锁定功能
use anyhow::Result;
use serde_yaml_ng::Mapping;

/// 企业模式标志
/// 设置为 true 时启用配置锁定功能
pub const ENTERPRISE_MODE: bool = true;

/// 内置的企业配置模板
/// 编译时嵌入配置文件
const ENTERPRISE_CONFIG: &str = include_str!("../../resources/enterprise_config.yaml");

/// 获取内置的企业配置
pub fn get_enterprise_config() -> Result<Mapping> {
    let config: Mapping = serde_yaml_ng::from_str(ENTERPRISE_CONFIG)?;
    Ok(config)
}

/// 检查是否启用企业模式
pub const fn is_enterprise_mode() -> bool {
    ENTERPRISE_MODE
}

/// 检查配置项是否被锁定
/// 在企业模式下，以下功能被锁定：
/// - 导入配置文件
/// - 新建配置文件
/// - 编辑配置文件
/// - 删除配置文件
/// - 订阅管理
/// - 手动添加节点
pub const fn is_config_locked() -> bool {
    ENTERPRISE_MODE
}

/// 允许的操作类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllowedOperation {
    /// 查看配置
    View,
    /// 切换配置模式（规则/全局）
    SwitchMode,
    /// 启用/禁用系统代理
    ToggleProxy,
    /// 查看日志
    ViewLogs,
    /// 查看连接
    ViewConnections,
}

/// 检查操作是否被允许
pub const fn is_operation_allowed(op: AllowedOperation) -> bool {
    match op {
        AllowedOperation::View
        | AllowedOperation::SwitchMode
        | AllowedOperation::ToggleProxy
        | AllowedOperation::ViewLogs
        | AllowedOperation::ViewConnections => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enterprise_config_valid() {
        let config = get_enterprise_config();
        assert!(config.is_ok());
        
        let config = config.unwrap();
        assert!(config.contains_key("proxies"));
        assert!(config.contains_key("proxy-groups"));
        assert!(config.contains_key("rules"));
    }

    #[test]
    fn test_enterprise_mode_enabled() {
        assert!(is_enterprise_mode());
        assert!(is_config_locked());
    }

    #[test]
    fn test_allowed_operations() {
        assert!(is_operation_allowed(AllowedOperation::View));
        assert!(is_operation_allowed(AllowedOperation::SwitchMode));
        assert!(is_operation_allowed(AllowedOperation::ToggleProxy));
    }
}
