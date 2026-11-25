/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Oct 30 11:06:53 2024 +0800
 */
package utils

import (
	"strconv"
	"time"
)

func UnixTimeToShanghai(unix string) (time.Time, error) {
	unixInt, err := strconv.ParseInt(unix, 10, 64)
	if err != nil {
		return time.Time{}, err
	}

	unixSeconds := unixInt / 1000
	unixNanos := (unixInt % 1000) * int64(time.Millisecond)

	location, err := time.LoadLocation("Asia/Shanghai")
	if err != nil {
		return time.Time{}, err
	}

	utcStamp := time.Unix(unixSeconds, unixNanos)
	cstTime := utcStamp.In(location)
	return cstTime, nil
}

func ShanghaiTimeToUnixMillis(dateText string) int64 {
	tmp, _ := time.Parse("2006-01-02", dateText)

	utcStamp := time.Date(tmp.Year(), tmp.Month(), tmp.Day(), 0, 0, 0, 0, tmp.Location()).UTC()

	unixSeconds := utcStamp.Unix()
	unixNanos := int64(utcStamp.Nanosecond())

	unixMilli := unixSeconds*1000 + unixNanos/int64(time.Millisecond)

	return unixMilli
}
