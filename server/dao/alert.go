/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Tue Oct 29 17:50:51 2024 +0800
 */
package dao

import (
	"gitee.com/openeuler/PilotGo/sdk/logger"
	"gorm.io/gorm"
	"openeuler.org/PilotGo/prometheus-plugin/server/db"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
	"openeuler.org/PilotGo/prometheus-plugin/server/utils"
)

func SaveAlertList(item *model.Alert) error {
	err := db.MySQL.Create(&item).Error
	return err
}
func QueryCompleteAlerts() ([]model.Alert, error) {
	var alertList []model.Alert
	err := db.MySQL.Where("alert_end_time = ''").Find(&alertList).Error
	return alertList, err
}
func UpdateAlert(nameFilter, groupID, ipFilter string, alertItem *model.Alert) error {
	var item model.Alert
	var latestID uint
	db.MySQL.Model(&item).Where("alert_name = ? AND group_id = ? AND ip = ?", nameFilter, groupID, ipFilter).Order("id desc").Limit(1).Pluck("id", &latestID)
	err := db.MySQL.Model(&item).Where("id = ? AND alert_name = ? AND group_id = ? AND ip = ?", latestID, nameFilter, groupID, ipFilter).Updates(alertItem).Error
	return err
}

func QueryAlerts() ([]model.Alert, int, error) {
	var alertItem []model.Alert
	if err := db.MySQL.Order("id desc").Find(&alertItem).Error; err != nil {
		return nil, 0, nil
	}

	var totalCount int64
	if err := db.MySQL.Model(&alertItem).Count(&totalCount).Error; err != nil {
		return nil, 0, err
	}
	return alertItem, int(totalCount), nil
}

func SearchAlertsFiring(nameFilter, ipFilter, levelFilter, stateFilter string, startRange, endRange model.AlertTime) ([]model.Alert, int64, error) {
	var alertItem []model.Alert
	dbQuery := db.MySQL.Order("id desc").Where("alert_end_time = ''")
	dbQuery, err := queryFromDB(dbQuery, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}
	if err := dbQuery.Find(&alertItem).Error; err != nil {
		return nil, 0, nil
	}

	var totalCount int64
	dbInst := db.MySQL.Where("alert_end_time = ''")
	dbInst, err = queryFromDB(dbInst, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}
	if err := dbInst.Model(&alertItem).Count(&totalCount).Error; err != nil {
		return nil, 0, err
	}
	return alertItem, totalCount, nil
}

func SearchAlertsWaitProcess(nameFilter, ipFilter, levelFilter, stateFilter string, startRange, endRange model.AlertTime) ([]model.Alert, int64, error) {
	var alertItem []model.Alert

	dbQuery := db.MySQL.Order("id desc").Where("alert_end_time != '' AND handle_state = '已确认'")
	dbQuery, err := queryFromDB(dbQuery, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}

	subQuery := db.MySQL.Where("alert_end_time != '' AND handle_state = '待确认'")
	if len(nameFilter) > 0 {
		subQuery = subQuery.Where("alert_name LIKE ? ", "%"+nameFilter+"%")
	}
	if len(ipFilter) > 0 {
		subQuery = subQuery.Where("ip LIKE ? ", "%"+ipFilter+"%")
	}
	if len(levelFilter) > 0 {
		subQuery = subQuery.Where("alert_level = ? ", levelFilter)
	}
	if len(stateFilter) > 0 {
		subQuery = subQuery.Where("handle_state = ? ", stateFilter)
	}

	if len(startRange.Start) != 0 && len(startRange.End) != 0 {
		startTime, err := utils.UnixTimeToShanghai(startRange.Start)
		if err != nil {
			return nil, 0, err
		}
		endTime, err := utils.UnixTimeToShanghai(startRange.End)
		if err != nil {
			return nil, 0, err
		}
		subQuery = subQuery.Where("to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') >= ? AND to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') <= ?", startTime, endTime)
	}
	if len(endRange.Start) != 0 && len(endRange.End) != 0 {
		startTime, err := utils.UnixTimeToShanghai(endRange.Start)
		if err != nil {
			return nil, 0, err
		}
		endTime, err := utils.UnixTimeToShanghai(endRange.End)
		if err != nil {
			return nil, 0, err
		}
		subQuery = subQuery.Where("to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') >= ? AND to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') <= ?", startTime, endTime)
	}
	dbQuery = dbQuery.Or(subQuery)
	if err := dbQuery.Find(&alertItem).Error; err != nil {
		return nil, 0, nil
	}

	var totalCount int64
	dbInst := db.MySQL.Where("alert_end_time != '' AND handle_state = '已确认'")
	dbInst, err = queryFromDB(dbInst, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}

	sub := db.MySQL.Where("alert_end_time != '' AND handle_state = '待确认'")
	if len(nameFilter) > 0 {
		sub = sub.Where("alert_name LIKE ? ", "%"+nameFilter+"%")
	}
	if len(ipFilter) > 0 {
		sub = sub.Where("ip LIKE ? ", "%"+ipFilter+"%")
	}
	if len(levelFilter) > 0 {
		sub = sub.Where("alert_level = ? ", levelFilter)
	}
	if len(stateFilter) > 0 {
		sub = sub.Where("handle_state = ? ", stateFilter)
	}
	if len(startRange.Start) != 0 && len(startRange.End) != 0 {
		startTime, err := utils.UnixTimeToShanghai(startRange.Start)
		if err != nil {
			return nil, 0, err
		}
		endTime, err := utils.UnixTimeToShanghai(startRange.End)
		if err != nil {
			return nil, 0, err
		}
		sub = sub.Where("to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') >= ? AND to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') <= ?", startTime, endTime)
	}
	if len(endRange.Start) != 0 && len(endRange.End) != 0 {
		startTime, err := utils.UnixTimeToShanghai(endRange.Start)
		if err != nil {
			return nil, 0, err
		}
		endTime, err := utils.UnixTimeToShanghai(endRange.End)
		if err != nil {
			return nil, 0, err
		}
		sub = sub.Where("to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') >= ? AND to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') <= ?", startTime, endTime)
	}
	dbInst = dbInst.Or(sub)
	if err := dbInst.Model(&alertItem).Count(&totalCount).Error; err != nil {
		return nil, 0, err
	}

	return alertItem, totalCount, nil
}

func SearchAlertsCompleted(nameFilter, ipFilter, levelFilter, stateFilter string, startRange, endRange model.AlertTime) ([]model.Alert, int64, error) {
	var alertItem []model.Alert
	dbQuery := db.MySQL.Order("id desc").Where("handle_state = '已完成'")
	dbQuery, err := queryFromDB(dbQuery, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}
	if err := dbQuery.Find(&alertItem).Error; err != nil {
		return nil, 0, nil
	}

	var totalCount int64
	dbInst := db.MySQL.Where("handle_state = '已完成'")
	dbInst, err = queryFromDB(dbInst, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}
	if err := dbInst.Model(&alertItem).Count(&totalCount).Error; err != nil {
		return nil, 0, err
	}
	return alertItem, totalCount, nil
}

func SearchAlerts(nameFilter, ipFilter, levelFilter, stateFilter string, startRange, endRange model.AlertTime) ([]model.Alert, int64, error) {
	var alertItem []model.Alert
	dbQuery := db.MySQL.Order("id desc")
	dbQuery, err := queryFromDB(dbQuery, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}
	if err := dbQuery.Find(&alertItem).Error; err != nil {
		return nil, 0, nil
	}

	var totalCount int64
	dbInst := db.MySQL
	dbInst, err = queryFromDB(dbInst, nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
	if err != nil {
		logger.Error("时间戳转换失败：%v", err)
	}
	if err := dbInst.Model(&alertItem).Count(&totalCount).Error; err != nil {
		return nil, 0, err
	}
	return alertItem, totalCount, nil
}

func UpdateHandleState(recordID int, alertItem *model.Alert) error {
	var item model.Alert
	err := db.MySQL.Model(&item).Where("id = ?", recordID).Updates(alertItem).Error
	return err
}

func GetAlertLevel() ([]string, error) {
	var levelList []string
	err := db.MySQL.Model(&model.Alert{}).Distinct("alert_level").Pluck("alert_level", &levelList).Error
	return levelList, err
}

func queryFromDB(db *gorm.DB, nameFilter, ipFilter, levelFilter, stateFilter string, startRange, endRange model.AlertTime) (*gorm.DB, error) {
	if len(nameFilter) > 0 {
		db = db.Where("alert_name LIKE ? ", "%"+nameFilter+"%")
	}
	if len(ipFilter) > 0 {
		db = db.Where("ip LIKE ? ", "%"+ipFilter+"%")
	}
	if len(levelFilter) > 0 {
		db = db.Where("alert_level = ? ", levelFilter)
	}
	if len(stateFilter) > 0 {
		db = db.Where("handle_state = ? ", stateFilter)
	}
	if len(startRange.Start) != 0 && len(startRange.End) != 0 {
		startTime, err := utils.UnixTimeToShanghai(startRange.Start)
		if err != nil {
			return db, err
		}
		endTime, err := utils.UnixTimeToShanghai(startRange.End)
		if err != nil {
			return db, err
		}
		db = db.Where("to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') >= ? AND to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') <= ?", startTime, endTime)
	}
	if len(endRange.Start) != 0 && len(endRange.End) != 0 {
		startTime, err := utils.UnixTimeToShanghai(endRange.Start)
		if err != nil {
			return db, err
		}
		endTime, err := utils.UnixTimeToShanghai(endRange.End)
		if err != nil {
			return db, err
		}
		db = db.Where("to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') >= ? AND to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') <= ?", startTime, endTime)
	}
	return db, nil
}
