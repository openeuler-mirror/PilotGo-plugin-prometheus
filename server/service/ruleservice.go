/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Oct 23 20:21:56 2024 +0800
 */
package service

import (
	"errors"
	"strings"

	"gitee.com/openeuler/PilotGo/sdk/response"
	"github.com/google/uuid"
	"openeuler.org/PilotGo/prometheus-plugin/server/dao"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
	prometheus "openeuler.org/PilotGo/prometheus-plugin/server/service/prometheus"
)

func AddRule(alertItem *model.Rule) error {
	alertLabel := uuid.New().String()

	err := prometheus.TestingUpdateRule(testDataJoinToYaml(alertItem, alertLabel)) //验证新增配置是否有误
	if err != nil {
		return err
	}
	// 更新yaml文件
	yamlContent, err := addRuleDataJoinToYaml(alertItem, alertLabel)
	if err != nil {
		return err
	}
	err = prometheus.UpdateAlertYml(yamlContent)
	if err != nil {
		return err
	}

	err = dao.SaveRuleList(&model.Rule{
		AlertName:      alertItem.AlertName,
		CustomDesc:     alertItem.CustomDesc,
		MonitorMetrics: alertItem.MonitorMetrics,
		AlarmThreshold: alertItem.AlarmThreshold,
		Forsearch:      alertItem.Forsearch,
		Severity:       alertItem.Severity,
		AlertTargets:   alertItem.AlertTargets,
		AlertLabel:     alertLabel,
	})
	if err != nil {
		if strings.Contains(err.Error(), "重复键违反唯一约束") {
			return errors.New("请勿重复添加告警规则")
		} else {
			return err
		}
	}
	return nil
}

func DeleteRuleList(recordID string) error {
	yamlContent, err := deleteRuleDataJoinToYaml(recordID)
	if err != nil {
		return err
	}

	err = prometheus.UpdateAlertYml(yamlContent)
	if err != nil {
		return err
	}

	err = dao.DeleteRule(recordID)
	if err != nil {
		return err
	}
	return nil
}

func UpdateRule(item *model.Rule) error {
	err := prometheus.TestingUpdateRule(testDataJoinToYaml(item, item.AlertLabel)) //验证编辑的配置是否有误
	if err != nil {
		return err
	}
	// 更新yaml文件
	yamlContent, err := updateRuleDataJoinToYaml(item)
	if err != nil {
		return err
	}
	err = prometheus.UpdateAlertYml(yamlContent)
	if err != nil {
		return err
	}

	updateAlert := &model.Rule{
		AlertName:      item.AlertName,
		CustomDesc:     item.CustomDesc,
		MonitorMetrics: item.MonitorMetrics,
		AlarmThreshold: item.AlarmThreshold,
		Forsearch:      item.Forsearch,
		Severity:       item.Severity,
		AlertTargets:   item.AlertTargets,
	}

	if err := dao.UpdateRule(item.ID, updateAlert); err != nil {
		if strings.Contains(err.Error(), "重复键违反唯一约束") {
			return errors.New("请确认该规则是否存在或已做修改")
		} else {
			return err
		}
	}
	return nil
}
func SearchRules(searchArgs string, queryStr *response.PaginationQ) ([]*model.Rule, int, error) {
	var ruleList []*model.Rule
	var totalCount int64
	var err error

	if len(searchArgs) != 0 {
		ruleList, totalCount, err = dao.SearchRules(searchArgs, queryStr)
		if err != nil {
			return []*model.Rule{}, 0, err
		}
	} else {
		ruleList, totalCount, err = dao.QueryRulesPage(queryStr)
		if err != nil {
			return []*model.Rule{}, 0, err
		}
	}
	return ruleList, int(totalCount), nil
}
func GetRuleLevel() []string {
	var levelList = []string{"紧急", "严重", "中等严重", "警告"}
	queryResult, err := dao.GetRuleLevel()
	if err != nil {
		return levelList
	}
	return removeDuplicates(levelList, queryResult)
}
func removeDuplicates(item, b []string) []string {
	seen := make(map[string]bool)
	queryResult := []string{}

	for _, str := range item {
		if !seen[str] {
			seen[str] = true
			queryResult = append(queryResult, str)
		}
	}

	for _, str := range b {
		if !seen[str] {
			seen[str] = true
			queryResult = append(queryResult, str)
		}
	}

	return queryResult
}
