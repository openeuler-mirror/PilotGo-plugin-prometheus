/*
 * Copyright (c) KylinSoft  Co., Ltd. 2024.All rights reserved.
 * PilotGo-plugin-prometheus licensed under the Mulan Permissive Software License, Version 2. 
 * See LICENSE file for more details.
 * Author: zhanghan2021 <zhanghan@kylinos.cn>
 * Date: Wed Oct 23 16:52:16 2024 +0800
 */
package initprometheus

import (
	"errors"
	"strconv"
	"strings"

	"gitee.com/openeuler/PilotGo/sdk/logger"
	"openeuler.org/PilotGo/prometheus-plugin/server/utils"
)

const (
	PrometheusYmlInit = "scripts/init_prometheus_yml.sh"
	PrometheusYml     = "/etc/prometheus/prometheus.yml"
)

func Init(httpListenAddr string) error {
	checkPrometheusVersion := `/usr/bin/prometheus --version | grep -oP '(2+\.\d+)\.\d+' | awk -F '.' '{print $2}'`
	_, stdoutBuf, _, _ := utils.RunCommand(checkPrometheusVersion)
	version, _ := strconv.Atoi(strings.Trim(stdoutBuf, "\n"))
	if version <= 28 {
		return errors.New(`please install prometheus greater than 2.28`)
	}

	ok, err := checkPrometheusYmlConsistency(httpListenAddr)
	if ok && err == nil {
		err = initPrometheusYml(httpListenAddr)
		if err != nil {
			return err
		}
	}
	return nil
}

func initPrometheusYml(httpListenAddr string) error {
	if err := backup(); err != nil {
		return err
	}

	if err := initYml(httpListenAddr); err != nil {
		return err
	}

	logger.Debug("prometheus init success")
	return nil
}

func backup() error {
	cmdLine := "cp " + PrometheusYml + " " + PrometheusYml + ".bak"
	exitStatus, _, stderrBuf, err := utils.RunCommand(cmdLine)
	if exitStatus == 0 && stderrBuf == "" && err == nil {
		return nil
	}
	return err
}

func initYml(httaddr string) error {
	cmdLine := "sh " + PrometheusYmlInit + " " + httaddr + " " + PrometheusYml
	exitStatus, _, stderrBuf, err := utils.RunCommand(cmdLine)
	if exitStatus == 0 && stderrBuf == "" && err == nil {
		return nil
	}
	return errors.New(stderrBuf)
}
