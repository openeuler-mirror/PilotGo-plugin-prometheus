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

#[test]
fn test_router_and_utils() {
    assert_eq!(find_route_by_name("rule").unwrap().path, "/rule");
    assert_eq!(build_base_route(true, Some("/sub"), "/"), "/sub");
    assert_eq!(build_base_route(false, None, "/base/"), "/base/");
    let router = create_router("/base/");
    assert!(router.resolve("/alert").is_some());
    assert_eq!(picker_options().len(), 4);
    assert_eq!(format_date(1704067200, "YYYY-MM-DD HH:ii:ss"), "2024-01-01 08:00:00");
    assert_eq!(handle_byte("1073741824", 2, "GB"), "1.00");
}

#[test]
fn test_filter_prom_and_line_data() {
    let resp = serde_json::json!({
        "status": "success",
        "data": {"status": "success", "data": {"result": [{"metric": {}, "value": [1, "2"]}]}}
    });
    let filtered = filter_prom(&resp);
    assert!(filtered.is_object());
    assert!(filter_prom(&serde_json::json!({"status": "error"})).as_array().unwrap().is_empty());
    let values = vec![serde_json::json!([1704067200, "12.5"])];
    let points = handle_line_data(&values, "value_series");
    assert_eq!(points.len(), 1);
    assert_eq!(points[0].value[1], "12.50");
    assert_eq!(localize_device_name("dm-0"), "/");
    assert_eq!(localize_device_name("sda1"), "硬盘sda1");
    assert_eq!(tooltip_width(5), 360);
}

#[test]
fn test_value_helpers() {
    let result = serde_json::json!({"value": [1704067200, "55"]});
    assert_eq!(set_value_type("value_series", 1, &result), "55.0");
    assert_eq!(set_value_type("num_series", 2, &serde_json::json!({"value": [1, "2500"]})), "2.50");
    let (val, fmt) = set_gauge_type("percent_series", 2, "%", &result);
    assert_eq!(val, "55.00");
    assert_eq!(fmt, "{value}%");
    let _ = ChartQuery::default();
}

#[test]
fn test_components_and_views() {
    let mut auto = AutoComplete::new("请输入关键字");
    auto.set_all_data(vec![SearchItem::new("严重"), SearchItem::new("警告")]);
    assert_eq!(auto.query_search("严").len(), 1);
    assert_eq!(auto.query_search("").len(), 2);

    let mut table = PmTable::default();
    assert_eq!(table.page.page_size, 20);
    table.apply_all_data(
        vec![
            serde_json::json!({"id": 1, "ip": "10.0.0.1"}),
            serde_json::json!({"id": 2, "ip": "10.0.0.2"}),
        ],
        2,
    );
    assert_eq!(table.query_search("10.0.0.1").len(), 1);

    assert!(check_threshold("50").is_ok());
    assert!(check_threshold("120").is_err());
    assert!(check_duration("15").is_ok());
    assert!(check_duration("abc").is_err());

    let mut form = WebConfigRule::form_default();
    let unit = handle_alert_level(&mut form, "服务器宕机");
    assert_eq!(unit, "0");
    assert_eq!(form.threshold_text(), "0");
}
