/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Fri Oct 20 11:41:45 2023 +0800
 */
package dao

import (
	"errors"

	"openeuler.org/PilotGo/prometheus-plugin/server/db"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
)

func GetPrometheusTarget() ([]string, error) {
	var ips []model.PrometheusTarget
	err := db.MySQL.Raw("SELECT * FROM prometheus_target ORDER BY id DESC").Scan(&ips).Error
	if err != nil {
		return []string{}, err
	}

	if len(ips) == 0 {
		return []string{}, errors.New("ip targets is null")
	}
	var targetList []string
	for _, ipFilter := range ips {
		targetAddr := ipFilter.TargetIP + ":" + ipFilter.Port
		targetList = append(targetList, targetAddr)
	}
	return targetList, nil
}

func QueryPrometheusTargets() ([]model.PrometheusTarget, error) {
	var targetList []model.PrometheusTarget
	err := db.MySQL.Raw("SELECT * FROM prometheus_target ORDER BY id DESC").Scan(&targetList).Error
	if err != nil {
		return targetList, err
	}
	return targetList, nil
}

func AddPrometheusTarget(pointVal *model.PrometheusTarget) error {
	tmp := model.PrometheusTarget{
		UUID:     pointVal.UUID,
		TargetIP: pointVal.TargetIP,
		Port:     pointVal.Port,
	}
	err := db.MySQL.Save(&tmp).Error
	if err != nil {
		return err
	}
	return nil
}

func DeletePrometheusTarget(pointVal *model.PrometheusTarget) error {
	var tmp model.PrometheusTarget
	err := db.MySQL.Where("uuid = ?", pointVal.UUID).Unscoped().Delete(tmp).Error
	if err != nil {
		return err
	}
	return nil
}

func IsExistTargetUUID(uuidStr string) (bool, error) {
	var res model.PrometheusTarget
	err := db.MySQL.Where("uuid = ?", uuidStr).Find(&res).Error
	if err != nil {
		return false, errors.New("查询数据库失败：" + err.Error())
	}
	return res.ID != 0, nil
}
