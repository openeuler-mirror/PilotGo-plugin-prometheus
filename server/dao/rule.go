/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Oct 23 20:21:56 2024 +0800
 */
package dao

import (
	"gitee.com/openeuler/PilotGo/sdk/logger"
	"gitee.com/openeuler/PilotGo/sdk/response"
	"gorm.io/gorm"
	"gorm.io/gorm/clause"
	"openeuler.org/PilotGo/prometheus-plugin/server/db"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
)

func SaveRuleList(item *model.Rule) error {
	return db.MySQL.Transaction(func(tx *gorm.DB) error {
		res := model.Rule{
			AlertName:      item.AlertName,
			CustomDesc:     item.CustomDesc,
			MonitorMetrics: item.MonitorMetrics,
			AlarmThreshold: item.AlarmThreshold,
			Forsearch:      item.Forsearch,
			Severity:       item.Severity,
			AlertLabel:     item.AlertLabel,
		}
		if err := tx.Create(&res).Error; err != nil {
			return err
		}

		for _, targetAddr := range item.AlertTargets {
			targetAddr.RuleId = res.ID
			if err := tx.Clauses(clause.OnConflict{
				DoNothing: true,
			}).Create(&targetAddr).Error; err != nil {
				return err
			}
		}
		return nil
	})
}

func QueryRulesPage(queryStr *response.PaginationQ) ([]*model.Rule, int64, error) {
	var alertItem []*model.Rule
	if err := db.MySQL.Limit(queryStr.PageSize).Offset((queryStr.Page - 1) * queryStr.PageSize).Order("id desc").Preload("AlertTargets").Find(&alertItem).Error; err != nil {
		return alertItem, 0, nil
	}
	// 确保 AlertTargets 是空数组而不是 null
	for idx := range alertItem {
		if alertItem[idx].AlertTargets == nil {
			alertItem[idx].AlertTargets = []model.RuleTarget{}
			logger.Info("%v", alertItem[idx].AlertTargets)
		}
	}

	var totalCount int64
	if err := db.MySQL.Model(&alertItem).Count(&totalCount).Error; err != nil {
		return alertItem, 0, err
	}
	return alertItem, totalCount, nil
}
func SearchRules(searchArgs string, queryStr *response.PaginationQ) ([]*model.Rule, int64, error) {
	var alertItem []*model.Rule
	if err := db.MySQL.Limit(queryStr.PageSize).Offset((queryStr.Page-1)*queryStr.PageSize).Order("id desc").Where("severity = ? ", searchArgs).Preload("AlertTargets").Find(&alertItem).Error; err != nil {
		return alertItem, 0, nil
	}
	// 确保 AlertTargets 是空数组而不是 null
	for idx := range alertItem {
		if alertItem[idx].AlertTargets == nil {
			alertItem[idx].AlertTargets = []model.RuleTarget{}
			logger.Info("%v", alertItem[idx].AlertTargets)
		}
	}

	var totalCount int64
	if err := db.MySQL.Where("severity = ?", searchArgs).Model(&alertItem).Count(&totalCount).Error; err != nil {
		return alertItem, 0, err
	}
	return alertItem, totalCount, nil
}
func DeleteRule(recordID string) error {
	err := db.MySQL.Where("id = ?", recordID).Delete(&model.Rule{}).Error
	return err
}

func UpdateRule(recordID int, alertItem *model.Rule) error {
	dbTx := db.MySQL.Begin()

	if err := dbTx.Model(&model.Rule{}).Where("id = ?", recordID).Select("alert_name", "custom_desc", "monitor_metrics", "alarm_threshold", "forsearch", "severity", "batches").Updates(alertItem).Error; err != nil {
		dbTx.Rollback()
		return err
	}

	if err := dbTx.Where("rule_id = ?", recordID).Delete(&model.RuleTarget{}).Error; err != nil {
		dbTx.Rollback()
		return err
	}

	for _, targetAddr := range alertItem.AlertTargets {
		targetAddr.RuleId = recordID
		if err := dbTx.Clauses(clause.OnConflict{
			DoNothing: true,
		}).Create(&targetAddr).Error; err != nil {
			dbTx.Rollback()
			return err
		}
	}

	return dbTx.Commit().Error
}

func QueryRules() ([]model.Rule, error) {
	var alertList []model.Rule
	err := db.MySQL.Order("id desc").Preload("AlertTargets").Find(&alertList).Error
	return alertList, err
}

func QueryRulesNotIncludedId(recordID string) ([]model.Rule, error) {
	var alertList []model.Rule
	err := db.MySQL.Order("id desc").Where("id <> ?", recordID).Preload("AlertTargets").Find(&alertList).Error
	return alertList, err
}
func GetRuleLevel() ([]string, error) {
	var levelList []string
	err := db.MySQL.Model(&model.Rule{}).Distinct("severity").Pluck("severity", &levelList).Error
	return levelList, err
}
