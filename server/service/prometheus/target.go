/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Thu Oct 24 16:35:13 2024 +0800
 */
package initprometheus

import (
	"openeuler.org/PilotGo/prometheus-plugin/server/dao"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
)

func PrometheusTargetsUpdate() ([]model.PrometheusObject, error) {
	var objects []model.PrometheusObject

	dbtarget, err := dao.GetPrometheusTarget()
	if err != nil {
		return objects, err
	}
	objects = append(objects, model.PrometheusObject{Targets: dbtarget})

	ruleList, err := dao.QueryRules()
	if err != nil {
		return objects, err
	}
	for _, ruleInfo := range ruleList {
		var queryResult []string
		for _, targetAddr := range ruleInfo.AlertTargets {
			queryResult = append(queryResult, targetAddr.IP+":9100")
		}
		ob := model.PrometheusObject{
			Targets: queryResult,
			Labels: struct {
				Group string "json:\"group\""
			}{
				Group: ruleInfo.AlertLabel,
			},
		}
		objects = append(objects, ob)
	}

	return objects, nil
}
