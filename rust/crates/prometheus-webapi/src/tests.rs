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
