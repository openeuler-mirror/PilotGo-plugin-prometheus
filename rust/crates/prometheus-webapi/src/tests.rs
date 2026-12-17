//! prometheus-webapi 单元测试。

use prometheus_model::web_chart::ChartQuery;
use prometheus_model::web_rule::WebConfigRule;

use crate::api::prometheus::{all_api_urls, get_prom_rules, update_config_rule};
use crate::api::request::AxiosInstance;
use crate::components::myautocomplete::{AutoComplete, SearchItem};
use crate::components::mycharts_line::{handle_line_data, localize_device_name, tooltip_width};
use crate::components::mycharts_value::{set_gauge_type, set_value_type};
use crate::components::pmtable::PmTable;
use crate::router::index::{build_base_route, create_router, find_route_by_name};
use crate::store::charts::LayoutStore;
use crate::store::mac::MacStore;
use crate::utils::chart_data::{filter_prom, handle_byte};
use crate::utils::date_format::format_date;
use crate::utils::date_picker::picker_options;
use crate::views::rule_form_handlers::handle_alert_level;
use crate::views::rule_form_validate::{check_duration, check_threshold};

#[test]
fn test_api_endpoints() {
    assert_eq!(all_api_urls().len(), 12);
    let req = get_prom_rules();
    assert_eq!(req.url, "/plugin/prometheus/api/targets");
    let update = update_config_rule(serde_json::json!({}));
    assert!(update.url.contains("ruleUpdate"));
    let axios = AxiosInstance::create();
    assert_eq!(axios.defaults.timeout, 5000);
    assert_eq!(
        axios.response_interceptor(&serde_json::json!({"code": "401"})),
        Some("/home".to_string())
    );
}

#[test]
fn test_stores() {
    let mac = MacStore::new();
    mac.set_mac_ip("10.0.0.1:9100");
    assert_eq!(mac.new_ip(), "10.0.0.1");
    let layout = LayoutStore::new();
    assert_eq!(layout.layout_option().len(), 16);
    assert!(layout.find_panel("0").is_some());
    assert!(layout.visible_count() == 16);
}

