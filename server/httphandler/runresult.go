/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Fri Oct 20 11:41:45 2023 +0800
 */
package httphandler

import (
	"gitee.com/openeuler/PilotGo/sdk/common"
	"gitee.com/openeuler/PilotGo/sdk/logger"
	"gitee.com/openeuler/PilotGo/sdk/response"
	"github.com/gin-gonic/gin"
	"openeuler.org/PilotGo/prometheus-plugin/server/plugin"
	"openeuler.org/PilotGo/prometheus-plugin/server/service"
)

// 运行远程命令安装、卸载exporter
func RunCommand(curr *gin.Context) {
	dbInst := &struct {
		MachineUUIDs []string `json:"uuids"`
	}{}
	if err := curr.ShouldBind(dbInst); err != nil {
		logger.Debug("绑定批次参数失败：%s", err)
		response.Fail(curr, nil, "parameter error")
		return
	}

	var commandStr string
	commandKind := curr.Query("type")
	if commandKind == service.CommandInstall_Type {
		commandStr = service.CommandInstall_Cmd
	} else if commandKind == service.CommandRemove_Type {
		commandStr = service.CommandRemove_Cmd
	} else {
		response.Fail(curr, nil, "请重新检查命令参数type")
		return
	}

	run_result := func(result []*common.CmdResult) {
		for _, res := range result {
			if err := service.ProcessResult(res, commandKind); err != nil {
				logger.Error("处理结果失败：%v", err.Error())
			}
		}
	}
	dd := &common.Batch{
		MachineUUIDs: dbInst.MachineUUIDs,
	}
	err := plugin.Client.RunCommandAsync(dd, commandStr, run_result)
	if err != nil {
		logger.Error("远程调用失败：%v", err.Error())
		response.Fail(curr, nil, err.Error())
		return
	}
	response.Success(curr, nil, "指令下发完成")
}
