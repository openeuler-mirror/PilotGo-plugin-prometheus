/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Oct 30 11:03:36 2024 +0800
 */
package utils

import (
	"fmt"
	"reflect"

	"gitee.com/openeuler/PilotGo/sdk/response"
)

// 结构体分页查询方法
func DataPaging(ptr *response.PaginationQ, itemList interface{}, totalCount int) (interface{}, error) {
	respData := []interface{}{}
	if reflect.TypeOf(itemList).Kind() == reflect.Slice {
		str := reflect.ValueOf(itemList)
		for idx := 0; idx < str.Len(); idx++ {
			ele := str.Index(idx)
			respData = append(respData, ele.Interface())
		}
	}
	if ptr.PageSize < 1 {
		ptr.PageSize = 10
	}
	if ptr.Page < 1 {
		ptr.Page = 1
	}
	if totalCount == 0 {
		ptr.TotalSize = 0
	}
	num := ptr.PageSize * (ptr.Page - 1)
	if num > totalCount {
		return nil, fmt.Errorf("页码超出")
	}
	if ptr.PageSize*ptr.Page > totalCount {
		return respData[num:], nil
	} else {
		if ptr.PageSize*ptr.Page < num {
			return nil, fmt.Errorf("读取错误")
		}
		if ptr.PageSize*ptr.Page == 0 {
			return respData, nil
		} else {
			return respData[num : ptr.Page*ptr.PageSize], nil
		}
	}
}
