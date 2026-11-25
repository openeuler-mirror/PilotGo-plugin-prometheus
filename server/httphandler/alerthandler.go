/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Oct 30 11:36:36 2024 +0800
 */
package httphandler

import (
	"encoding/json"

	"gitee.com/openeuler/PilotGo/sdk/logger"
	"gitee.com/openeuler/PilotGo/sdk/response"
	"github.com/gin-gonic/gin"
	"openeuler.org/PilotGo/prometheus-plugin/server/dao"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
	"openeuler.org/PilotGo/prometheus-plugin/server/service"
	"openeuler.org/PilotGo/prometheus-plugin/server/utils"
)

func QuerySearchAlerts(curr *gin.Context) {
	queryStr := &response.PaginationQ{}
	err := curr.ShouldBindQuery(queryStr)
	if err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}

	nameFilter := curr.Query("alertName")
	ipFilter := curr.Query("ip")
	levelFilter := curr.Query("level")
	stateFilter := curr.Query("handleState")
	alertStatus := curr.Query("state")
	startRange := curr.Query("alertStart")
	endRange := curr.Query("alertEnd")
	searchArgs := curr.Query("search")

	var as model.AlertTime
	if len(startRange) != 0 {
		err = json.Unmarshal([]byte(startRange), &as)
		if err != nil {
			response.Fail(curr, nil, err.Error())
			return
		}
	}

	var ae model.AlertTime
	if len(endRange) != 0 {
		err = json.Unmarshal([]byte(endRange), &ae)
		if err != nil {
			response.Fail(curr, nil, err.Error())
			return
		}
	}

	Ifpage := curr.Query("paged")
	switch Ifpage {
	case "false":
		if searchArgs == "true" {
			respData, totalCount, err := service.SearchAlerts(nameFilter, ipFilter, levelFilter, stateFilter, alertStatus, as, ae)
			if err != nil {
				response.Fail(curr, nil, err.Error())
				return
			}
			response.DataPagination(curr, respData, totalCount, queryStr)
		} else {
			respData, totalCount, err := dao.QueryAlerts()
			if err != nil {
				response.Fail(curr, nil, err.Error())
				return
			}
			response.DataPagination(curr, respData, totalCount, queryStr)
		}

	default:
		if searchArgs == "true" {
			respData, totalCount, err := service.SearchAlerts(nameFilter, ipFilter, levelFilter, stateFilter, alertStatus, as, ae)
			if err != nil {
				response.Fail(curr, nil, err.Error())
				return
			}
			lists, err := utils.DataPaging(queryStr, respData, totalCount)
			if err != nil {
				response.Fail(curr, nil, err.Error())
				return
			}
			response.DataPagination(curr, lists, totalCount, queryStr)
		} else {
			respData, totalCount, err := dao.QueryAlerts()
			if err != nil {
				response.Fail(curr, nil, err.Error())
				return
			}
			lists, err := utils.DataPaging(queryStr, respData, totalCount)
			if err != nil {
				response.Fail(curr, nil, err.Error())
				return
			}
			response.DataPagination(curr, lists, totalCount, queryStr)
		}
	}
}
func UpdateHandleState(curr *gin.Context) {
	ids := &struct {
		Ids         []int  `json:"ids"`
		HandleState string `json:"state"`
	}{}
	if err := curr.Bind(&ids); err != nil {
		response.Fail(curr, nil, err.Error())
		return
	}

	for _, recordID := range ids.Ids {
		if err := service.UpdateHandleState(recordID, ids.HandleState); err != nil {
			logger.Error("id=%v 更新处理状态失败：%v", recordID, err.Error())
		}
	}

	response.Success(curr, nil, "已更新处理状态")
}
