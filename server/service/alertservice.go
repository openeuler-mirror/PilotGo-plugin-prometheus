/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2.
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Tue Oct 29 16:42:12 2024 +0800
 */
package service

import (
	"encoding/json"
	"fmt"
	"io/ioutil"
	"net/http"
	"reflect"
	"strings"
	"time"

	"gitee.com/openeuler/PilotGo/sdk/logger"
	"openeuler.org/PilotGo/prometheus-plugin/server/config"
	"openeuler.org/PilotGo/prometheus-plugin/server/dao"
	"openeuler.org/PilotGo/prometheus-plugin/server/model"
	prometheus "openeuler.org/PilotGo/prometheus-plugin/server/service/prometheus"
)

const (
	/*
	*告警各状态：活跃、待处理、已处理
	 */
	Firing      = "活跃"
	WaitProcess = "待处理"
	Completed   = "已处理"
)

func SearchAlerts(nameFilter, ipFilter, levelFilter, stateFilter, alertStatus string, startRange, endRange model.AlertTime) ([]model.Alert, int, error) {
	switch alertStatus {
	case Firing:
		alertList, totalCount, err := dao.SearchAlertsFiring(nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
		if err != nil {
			return []model.Alert{}, 0, err
		}
		return alertList, int(totalCount), nil
	case WaitProcess:
		alertList, totalCount, err := dao.SearchAlertsWaitProcess(nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
		if err != nil {
			return []model.Alert{}, 0, err
		}
		return alertList, int(totalCount), nil
	case Completed:
		alertList, totalCount, err := dao.SearchAlertsCompleted(nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
		if err != nil {
			return []model.Alert{}, 0, err
		}

		return alertList, int(totalCount), nil
	default:
		alertList, totalCount, err := dao.SearchAlerts(nameFilter, ipFilter, levelFilter, stateFilter, startRange, endRange)
		if err != nil {
			return []model.Alert{}, 0, err
		}

		return alertList, int(totalCount), nil
	}
}

func UpdateHandleState(recordID int, handleStatus string) error {
	if handleStatus == "已确认" {
		err := dao.UpdateHandleState(recordID, &model.Alert{
			ConfirmTime: time.Now().Format("2006-01-02 15:04:05"),
			HandleState: handleStatus,
		})
		return err
	}
	if handleStatus == "已完成" {
		err := dao.UpdateHandleState(recordID, &model.Alert{
			CompleteTime: time.Now().Format("2006-01-02 15:04:05"),
			HandleState:  handleStatus,
		})
		return err
	}
	return nil
}

func GetAlertLevel() []string {
	var levelList = []string{}
	queryResult, err := dao.GetAlertLevel()
	if err != nil {
		return levelList
	}
	return queryResult
}

func PullAlert() error {
	var prevAlerts []model.AlertResponse

	alertDao, err := dao.QueryCompleteAlerts()
	if err != nil {
		return err
	}

	prevAlerts, err = pullAlert()
	if err != nil {
		return err
	}
	if err = processAlerts(alertDao, prevAlerts); err != nil {
		return err
	}

	go func() {
		tickTimer := time.NewTicker(30 * time.Second)
		defer tickTimer.Stop()

		for range tickTimer.C {
			if prometheus.SetDelayTicker {
				prometheus.SetDelayTicker = false
				continue
			}
			alertList, err := pullAlert()
			if err != nil {
				logger.Error("Error pull alerts from prometheus: %v", err)
				continue
			}
			processAlerts(prevAlerts, alertList)
			prevAlerts = alertList
		}
	}()
	return nil
}
func pullAlert() ([]model.AlertResponse, error) {
	remoteAddr := "http://" + config.Config().PrometheusServer.Addr + "/api/v1/alerts"

	httpRequest, err := http.NewRequest("GET", remoteAddr, nil)
	if err != nil {
		return nil, err
	}

	httpClient := &http.Client{Transport: &http.Transport{}}

	httpResp, err := httpClient.Do(httpRequest)
	if err != nil {
		return nil, err
	}
	defer httpResp.Body.Close()

	respBody, err := ioutil.ReadAll(httpResp.Body)
	if err != nil {
		return nil, err
	}
	defer httpClient.CloseIdleConnections()

	var alertList model.AlertsResponse
	err = json.Unmarshal(respBody, &alertList)
	if err != nil {
		return nil, err
	}
	if alertList.Status != "success" {
		return nil, err
	}
	var respData []model.AlertResponse
	for _, alertItem := range alertList.Data.Alerts {
		if alertItem.State == "firing" {
			respData = append(respData, alertItem)
		}
	}
	return respData, nil
}

func processAlerts(oldVal interface{}, new []model.AlertResponse) error {

	arrType := reflect.TypeOf(oldVal)
	if arrType.Kind() != reflect.Slice {
		return fmt.Errorf("Unknown")
	}
	elemType := arrType.Elem()

	var oldAlertMap map[string]interface{}
	if elemType == reflect.TypeOf(model.AlertResponse{}) {
		oldAlertMap = make(map[string]interface{})
		for _, item := range oldVal.([]model.AlertResponse) {
			oldAlertMap[getAlertKey(item)] = item
		}
	} else if elemType == reflect.TypeOf(model.Alert{}) {
		oldAlertMap = make(map[string]interface{})
		for _, obj := range oldVal.([]model.Alert) {
			oldAlertMap[getDBAlertKey(obj)] = obj
		}
	}

	newMap := make(map[string]model.AlertResponse)
	for _, item := range new {
		newMap[getAlertKey(item)] = item
	}

	for itemKey := range oldAlertMap {
		if _, ok := newMap[itemKey]; ok {
			delete(newMap, itemKey)
		} else {
			if elemType == reflect.TypeOf(model.Alert{}) {
				prevAlert := oldAlertMap[itemKey].(model.Alert)
				err := dao.UpdateAlert(prevAlert.AlertName, prevAlert.GroupId, prevAlert.IP, &model.Alert{
					AlertEndTime: time.Now().Format("2006-01-02 15:04:05"),
				})
				if err != nil {
					logger.Error("Error update alert end time for alertname=%s,group=%s,ip=%s :%v", prevAlert.AlertName, prevAlert.GroupId, prevAlert.IP, err.Error())
				}
			} else if elemType == reflect.TypeOf(model.AlertResponse{}) {
				prevAlert := oldAlertMap[itemKey].(model.AlertResponse)
				err := dao.UpdateAlert(prevAlert.Labels.AlertName, prevAlert.Labels.Group, strings.Split(prevAlert.Labels.Instance, ":")[0], &model.Alert{
					AlertEndTime: time.Now().Format("2006-01-02 15:04:05"),
				})
				if err != nil {
					logger.Error("Error update alert end time for alertname=%s,group=%s,ip=%s :%v", prevAlert.Labels.AlertName, prevAlert.Labels.Group, strings.Split(prevAlert.Labels.Instance, ":")[0], err.Error())
				}
			}
		}
	}
	for _, num := range newMap {
		timeRange, err := utcTimeToAsia(num.ActiveAt)
		if err != nil {
			return err
		}
		err = dao.SaveAlertList(&model.Alert{
			AlertName:   num.Labels.AlertName,
			GroupId:     num.Labels.Group,
			IP:          strings.Split(num.Labels.Instance, ":")[0],
			AlertLevel:  num.Labels.Severity,
			Summary:     num.Annotations.Summary,
			Metric:      num.Labels.Metric,
			Description: num.Annotations.Description,
			AlertTime:   timeRange,
		})
		if err != nil {
			logger.Error("保存失败：%v", err)
		}
	}
	return nil
}

func getDBAlertKey(alertItem model.Alert) string {
	return fmt.Sprintf("%s--%s--%s", alertItem.AlertName, alertItem.GroupId, alertItem.IP)
}
func getAlertKey(alertItem model.AlertResponse) string {
	return fmt.Sprintf("%s--%s--%s", alertItem.Labels.AlertName, alertItem.Labels.Group, strings.Split(alertItem.Labels.Instance, ":")[0])
}
func utcTimeToAsia(utcTimeText string) (string, error) {
	utcStamp, err := time.Parse(time.RFC3339Nano, utcTimeText)
	if err != nil {
		return "", err
	}

	location, err := time.LoadLocation("Asia/Shanghai")
	if err != nil {
		fmt.Println("加载时区出错:", err)
		return "", err
	}

	shTime := utcStamp.In(location)
	return shTime.Format("2006-01-02 15:04:05"), nil
}
