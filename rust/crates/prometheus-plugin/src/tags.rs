//! 机器列表 tag 标签回调。
//!
//! 对应 `server/plugin/client.go` 的 `GetTags`：
//! 已安装 node_exporter（存在 target uuid）的机器显示绿色“监控”标签，
//! 否则显示错误标签。

use prometheus_common::{Tag, TagType};
use prometheus_dao::target_mutate::is_exist_target_uuid;

use crate::client::client;

/// 为每个 uuid 生成标签（原 `GetTags` 中 `tag_cb`）。
pub fn collect_tags_by_uuids(uuids: &[String]) -> Vec<Tag> {
    let mut tag_list = Vec::new();
    for uuid_str in uuids {
        let ok = is_exist_target_uuid(uuid_str).unwrap_or(false);
        if ok {
            tag_list.push(Tag {
                uuid: uuid_str.clone(),
                tag_type: TagType::Ok,
                data: "监控".to_string(),
            });
        } else {
            tag_list.push(Tag {
                uuid: uuid_str.clone(),
                tag_type: TagType::Error,
                data: String::new(),
            });
        }
    }
    tag_list
}

/// 向全局客户端注册 tag 回调（原 `plugin.GetTags`）。
pub fn get_tags() {
    if let Some(c) = client() {
        c.on_get_tags(Box::new(collect_tags_by_uuids));
        tracing::info!("prometheus plugin tags callback registered");
    } else {
        tracing::warn!("plugin client not set, skip GetTags registration");
    }
}

/// 显式触发 tag 收集（供测试或 API 调用）。
pub fn query_tags(uuids: Vec<String>) -> Vec<Tag> {
    match client() {
        Some(c) => c.collect_tags(uuids),
        None => collect_tags_by_uuids(&uuids),
    }
}
