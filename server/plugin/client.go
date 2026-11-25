/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2.
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Jul 26 16:42:38 2023 +0800
 */
package plugin

import (
	"gitee.com/openeuler/PilotGo/sdk/common"
	"gitee.com/openeuler/PilotGo/sdk/plugin/client"
	"openeuler.org/PilotGo/prometheus-plugin/server/dao"
)

var Client *client.Client

func GetTags() {
	tag_cb := func(uuids []string) []common.Tag {
		var tagList []common.Tag
		for _, uuidStr := range uuids {
			ok, _ := dao.IsExistTargetUUID(uuidStr)
			if ok {
				tag := common.Tag{
					UUID: uuidStr,
					Type: common.TypeOk,
					Data: "监控",
				}
				tagList = append(tagList, tag)
			} else {
				tag := common.Tag{
					UUID: uuidStr,
					Type: common.TypeError,
					Data: "",
				}
				tagList = append(tagList, tag)
			}
		}
		return tagList
	}
	Client.OnGetTags(tag_cb)
}
