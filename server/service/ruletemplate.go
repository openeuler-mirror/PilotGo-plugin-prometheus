/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Thu Oct 24 14:21:42 2024 +0800
 */
package service

import (
	"openeuler.org/PilotGo/prometheus-plugin/server/dao"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
)

const (
	CPU               = "cpu使用率"
	Memory            = "内存使用率"
	NetWorkReceive    = "网络流入"
	NetWorkTransmit   = "网络流出"
	FileSystemStorage = "磁盘容量"
	Delay             = "服务器宕机"
	DiskIO            = "磁盘IO"
	TCPNum            = "TCP连接数"
)

type AlertInfo struct {
	Expression  string // 告警规则表达式
	Description string
	Summary     string //告警描述
}

func alertTemplate(metricList string, threshold string, labelKey string) *AlertInfo {
	switch metricList {
	case CPU:
		return &AlertInfo{
			Expression:  "100 - (avg by (instance,group)(irate(node_cpu_seconds_total{mode='idle',group='" + labelKey + "'}[5m])) * 100) > " + threshold,
			Description: "CPU使用大于" + threshold + "%，当前使用率{{ $value }}%. ",
			Summary:     "CPU使用率过高,请尽快处理!",
		}

	case Memory:
		return &AlertInfo{
			Expression:  "(node_memory_MemFree_bytes{group='" + labelKey + "''}+node_memory_Cached_bytes{group='" + labelKey + "'}+node_memory_Buffers_bytes{group='" + labelKey + "'}) / node_memory_MemTotal_bytes{group='" + labelKey + "'} * 100 > " + threshold,
			Summary:     "内存使用率过高，请尽快处理!",
			Description: "内存使用率超过" + threshold + "%,当前使用率{{ $value }}%.",
		}
	case NetWorkReceive:
		return &AlertInfo{
			Expression:  "((sum(rate (node_network_receive_bytes_total{device!~'tap.*|veth.*|br.*|docker.*|virbr*|lo*',group='" + labelKey + "'}[5m])) by (instance,group,userName,departmentName)) / 100) > " + threshold,
			Summary:     "流入网络带宽过高，请尽快处理!",
			Description: "流入网络带宽持续高于" + threshold + "KB. RX带宽使用量{{$value}} KB.",
		}
	case NetWorkTransmit:
		return &AlertInfo{
			Expression:  "((sum(rate (node_network_transmit_bytes_total{device!~'tap.*|veth.*|br.*|docker.*|virbr*|lo*',group='" + labelKey + "'}[5m])) by (instance,group,userName,departmentName)) / 100) > " + threshold,
			Summary:     "流出网络带宽过高，请尽快处理!",
			Description: "流出网络带宽持续高于" + threshold + "KB. RX带宽使用量{{$value}} KB.",
		}
	case FileSystemStorage:
		return &AlertInfo{
			Expression:  "100-(node_filesystem_avail_bytes{mountpoint='/',group='" + labelKey + "'}/node_filesystem_size_bytes{mountpoint='/',group='" + labelKey + "'})*100 > " + threshold,
			Summary:     "磁盘分区使用率过高，请尽快处理",
			Description: "磁盘分区使用大于" + threshold + "%，当前使用率{{ $value }}%.",
		}
	case Delay:
		return &AlertInfo{
			Expression:  "up{group='" + labelKey + "'} == 0",
			Summary:     "服务器宕机，请尽快处理!",
			Description: "服务器宕机时间过长，当前状态{{ $value }}.",
		}
	case DiskIO:
		return &AlertInfo{
			Expression:  "avg(irate(node_disk_io_time_seconds_total{group='" + labelKey + "'}[1m])) by(instance,job,group,userName,departmentName)* 100 > " + threshold,
			Summary:     "流入磁盘IO使用率过高,请尽快处理!",
			Description: "流入磁盘IO大于" + threshold + "%,当前使用率{{ $value }}%.",
		}
	case TCPNum:
		return &AlertInfo{
			Expression:  "node_netstat_Tcp_CurrEstab {group='" + labelKey + "'}> " + threshold,
			Summary:     "TCP连接数过高!",
			Description: "TCP连接数大于" + threshold + ",当前连接数为{{ $value }}.",
		}
	default:
		return &AlertInfo{}
	}
}

func testDataJoinToYaml(alertItem *model.Rule, labelKey string) *model.AlertRuleYaml {
	tmpl := alertTemplate(alertItem.MonitorMetrics, alertItem.AlarmThreshold, labelKey)
	testRule := &model.AlertRule{
		AlertName:  alertItem.AlertName,
		Expression: tmpl.Expression,
		Forsearch:  alertItem.Forsearch + "s",
		Labels: struct {
			Severity string "yaml:\"severity\" json:\"severity\""
			Metric   string "yaml:\"metric\" json:\"metric\""
		}{
			Severity: alertItem.Severity,
			Metric:   alertItem.MonitorMetrics,
		},
		Annotations: struct {
			Description string "yaml:\"description\" json:\"description\""
			Summary     string "yaml:\"summary\" json:\"summary\""
		}{
			Summary:     tmpl.Summary,
			Description: tmpl.Description,
		},
	}
	testAlerts := &model.AlertRules{
		RuleName:   "test",
		AlertRules: []model.AlertRule{*testRule},
	}
	testYml := &model.AlertRuleYaml{
		Groups: []model.AlertRules{*testAlerts},
	}
	return testYml
}

func addRuleDataJoinToYaml(alertItem *model.Rule, labelKey string) (*model.AlertRuleYaml, error) {
	rules, err := dao.QueryRules()
	if err != nil {
		return &model.AlertRuleYaml{}, err
	}
	var ruleList []model.AlertRule
	for _, ruleInfo := range rules {
		tmpl := alertTemplate(ruleInfo.MonitorMetrics, ruleInfo.AlarmThreshold, ruleInfo.AlertLabel)
		ruleItem := &model.AlertRule{
			AlertName:  ruleInfo.AlertName,
			Expression: tmpl.Expression,
			Forsearch:  ruleInfo.Forsearch + "s",
			Labels: struct {
				Severity string "yaml:\"severity\" json:\"severity\""
				Metric   string "yaml:\"metric\" json:\"metric\""
			}{
				Severity: ruleInfo.Severity,
				Metric:   ruleInfo.MonitorMetrics,
			},
			Annotations: struct {
				Description string "yaml:\"description\" json:\"description\""
				Summary     string "yaml:\"summary\" json:\"summary\""
			}{
				Summary:     tmpl.Summary,
				Description: tmpl.Description,
			},
		}
		ruleList = append(ruleList, *ruleItem)
	}

	// 添加的规则
	tmpl := alertTemplate(alertItem.MonitorMetrics, alertItem.AlarmThreshold, labelKey)
	ruleItem := &model.AlertRule{
		AlertName:  alertItem.AlertName,
		Expression: tmpl.Expression,
		Forsearch:  alertItem.Forsearch + "s",
		Labels: struct {
			Severity string "yaml:\"severity\" json:\"severity\""
			Metric   string "yaml:\"metric\" json:\"metric\""
		}{
			Severity: alertItem.Severity,
			Metric:   alertItem.MonitorMetrics,
		},
		Annotations: struct {
			Description string "yaml:\"description\" json:\"description\""
			Summary     string "yaml:\"summary\" json:\"summary\""
		}{
			Summary:     tmpl.Summary,
			Description: tmpl.Description,
		},
	}
	ruleList = append(ruleList, *ruleItem)

	alertList := &model.AlertRules{
		RuleName:   "监控规则",
		AlertRules: ruleList,
	}
	yamlText := &model.AlertRuleYaml{
		Groups: []model.AlertRules{*alertList},
	}
	return yamlText, nil
}

func deleteRuleDataJoinToYaml(recordID string) (*model.AlertRuleYaml, error) {
	rules, err := dao.QueryRulesNotIncludedId(recordID)
	if err != nil {
		return &model.AlertRuleYaml{}, err
	}
	var ruleList []model.AlertRule
	for _, ruleInfo := range rules {
		tmpl := alertTemplate(ruleInfo.MonitorMetrics, ruleInfo.AlarmThreshold, ruleInfo.AlertLabel)
		ruleItem := &model.AlertRule{
			AlertName:  ruleInfo.AlertName,
			Expression: tmpl.Expression,
			Forsearch:  ruleInfo.Forsearch + "s",
			Labels: struct {
				Severity string "yaml:\"severity\" json:\"severity\""
				Metric   string "yaml:\"metric\" json:\"metric\""
			}{
				Severity: ruleInfo.Severity,
				Metric:   ruleInfo.MonitorMetrics,
			},
			Annotations: struct {
				Description string "yaml:\"description\" json:\"description\""
				Summary     string "yaml:\"summary\" json:\"summary\""
			}{
				Summary:     tmpl.Summary,
				Description: tmpl.Description,
			},
		}
		ruleList = append(ruleList, *ruleItem)
	}
	alertList := &model.AlertRules{
		RuleName:   "监控规则",
		AlertRules: ruleList,
	}
	yamlText := &model.AlertRuleYaml{
		Groups: []model.AlertRules{*alertList},
	}
	return yamlText, nil
}
func updateRuleDataJoinToYaml(alertItem *model.Rule) (*model.AlertRuleYaml, error) {
	rules, err := dao.QueryRules()
	if err != nil {
		return &model.AlertRuleYaml{}, err
	}
	var alertRules []model.AlertRule
	for _, ruleInfo := range rules {
		if ruleInfo.ID != alertItem.ID {
			tmpl := alertTemplate(ruleInfo.MonitorMetrics, ruleInfo.AlarmThreshold, ruleInfo.AlertLabel)
			alertRule := &model.AlertRule{
				AlertName:  ruleInfo.AlertName,
				Expression: tmpl.Expression,
				Forsearch:  ruleInfo.Forsearch + "s",
				Labels: struct {
					Severity string "yaml:\"severity\" json:\"severity\""
					Metric   string "yaml:\"metric\" json:\"metric\""
				}{
					Severity: ruleInfo.Severity,
					Metric:   ruleInfo.MonitorMetrics,
				},
				Annotations: struct {
					Description string "yaml:\"description\" json:\"description\""
					Summary     string "yaml:\"summary\" json:\"summary\""
				}{
					Summary:     tmpl.Summary,
					Description: tmpl.Description,
				},
			}
			alertRules = append(alertRules, *alertRule)
		} else {
			tmpl := alertTemplate(alertItem.MonitorMetrics, alertItem.AlarmThreshold, alertItem.AlertLabel)
			alertRule := &model.AlertRule{
				AlertName:  alertItem.AlertName,
				Expression: tmpl.Expression,
				Forsearch:  alertItem.Forsearch + "s",
				Labels: struct {
					Severity string "yaml:\"severity\" json:\"severity\""
					Metric   string "yaml:\"metric\" json:\"metric\""
				}{
					Severity: alertItem.Severity,
					Metric:   alertItem.MonitorMetrics,
				},
				Annotations: struct {
					Description string "yaml:\"description\" json:\"description\""
					Summary     string "yaml:\"summary\" json:\"summary\""
				}{
					Summary:     tmpl.Summary,
					Description: tmpl.Description,
				},
			}
			alertRules = append(alertRules, *alertRule)
		}
	}
	alerts := &model.AlertRules{
		RuleName:   "监控规则",
		AlertRules: alertRules,
	}
	Yml := &model.AlertRuleYaml{
		Groups: []model.AlertRules{*alerts},
	}
	return Yml, nil
}
