/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Oct 23 20:21:56 2024 +0800
 */
package httphandler

import (
	"gitee.com/openeuler/PilotGo/sdk/response"
	"github.com/gin-gonic/gin"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
	"openeuler.org/PilotGo/prometheus-plugin/server/service"
)

func AddRuleHandler(curr *gin.Context) {
	var alertItem model.Rule
	if err := curr.Bind(&alertItem); err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}

	if len(alertItem.AlertTargets) == 0 {
		response.Fail(curr, nil, "请选择监控机器")
		return
	}
	err := service.AddRule(&alertItem)
	if err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}
	response.Success(curr, nil, "添加告警配置成功")
}

func DeleteRuleList(curr *gin.Context) {
	recordID := curr.Query("id")
	err := service.DeleteRuleList(recordID)
	if err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}
	response.Success(curr, nil, "删除成功")
}

func UpdateRule(curr *gin.Context) {

	var item model.Rule
	if err := curr.Bind(&item); err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}

	if len(item.AlertTargets) == 0 {
		response.Fail(curr, nil, "请选择监控机器")
		return
	}
	if err := service.UpdateRule(&item); err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}
	response.Success(curr, nil, "已更新告警配置")
}
func QueryRules(curr *gin.Context) {

	queryStr := &response.PaginationQ{}
	err := curr.ShouldBindQuery(queryStr)
	if err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}

	searchArgs := curr.Query("search")
	respData, totalCount, err := service.SearchRules(searchArgs, queryStr)
	if err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}
	response.DataPagination(curr, respData, totalCount, queryStr)
}
func GetMonitorMetricsAndAlertLevel(curr *gin.Context) {
	respData := &struct {
		Metrics    []string `json:"metrics"`
		RuleLevel  []string `json:"ruleLevel"`
		AlertState []string `json:"alertState"`
		AlertLevel []string `json:"alertLevel"`
	}{
		Metrics:    []string{"cpu使用率", "内存使用率", "网络流入", "网络流出", "磁盘容量", "服务器宕机", "TCP连接数"},
		RuleLevel:  service.GetRuleLevel(),
		AlertState: []string{"活跃", "待处理", "已处理"},
		AlertLevel: service.GetAlertLevel(),
	}
	response.Success(curr, respData, "获取到监控指标和告警级别")
}
